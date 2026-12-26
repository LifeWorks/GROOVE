//! Reproduce serial slot reuse without keeping remote coordinates.
use super::{put, take, Model, Particle, Partition, Result, Rng, Simulation};
use crate::{
    simulation::population::{Observations, Update},
    ParticleId,
};
use std::collections::{HashMap, HashSet};

struct Slot {
    id: ParticleId,
    kind: usize,
    states: Vec<usize>,
}

pub(super) struct Pool {
    slots: Vec<Slot>,
    owners: Option<HashMap<ParticleId, usize>>,
    pub next_id: u64,
    pub order: Vec<usize>,
    pub frame_order: Vec<usize>,
}

pub(super) fn variable(m: &Model) -> bool {
    !m.rules.sources.is_empty() || !m.rules.removal.is_empty() || m.rules.parents.active()
}

// Every replica selects the same parent in slot order. Only its current
// owner has the center required by the placement and boundary retries.
fn parent_center(
    id: ParticleId,
    owned: &[Particle],
    step: u64,
    team: &mut dyn super::Exchange,
) -> Result<[f64; 3]> {
    let mut msg = b"NRPC\x01".to_vec();
    put(&mut msg, step);
    put(&mut msg, id.0);
    let header = msg.len();
    if let Ok(i) = owned.binary_search_by_key(&id, |p| p.id) {
        for x in owned[i].center {
            put(&mut msg, x.to_bits());
        }
    }
    super::seal(&mut msg);
    let reports = team.gather(&msg)?;
    if reports.len() != team.size() {
        return Err("missing parent center response".into());
    }
    let mut origin = None;
    for report in reports {
        let mut body = super::checked(&report)?
            .strip_prefix(&msg[..header])
            .ok_or("ranks disagree on selected parent")?;
        if body.is_empty() {
            continue;
        }
        let mut center = [0.; 3];
        for x in &mut center {
            *x = f64::from_bits(take(&mut body)?);
        }
        if !body.is_empty() || origin.replace(center).is_some() {
            return Err("expected one parent center".into());
        }
    }
    origin.ok_or_else(|| "missing parent owner".into())
}

pub(super) fn encode(s: &Simulation<'_>, data: &mut Vec<u8>) -> Result<()> {
    if s.complexes.len() != 0 {
        return Err("resident population changes require unlinked particles".into());
    }
    put(data, s.next_id);
    put(data, s.population() as u64);
    for p in &s.particles {
        put(data, p.id.0);
        put(data, p.kind as u64);
        for &x in &p.states {
            put(data, x as u64);
        }
    }
    put(data, s.removal_order.len() as u64);
    for &slot in &s.removal_order {
        put(data, slot as u64);
    }
    Ok(())
}

fn index(rows: &mut &[u8]) -> Result<usize> {
    usize::try_from(take(rows)?).map_err(|_| "invalid resident pool index".into())
}

impl Pool {
    pub(super) fn decode(m: &Model, rows: &mut &[u8]) -> Result<Self> {
        let next_id = take(rows)?;
        let n = index(rows)?;
        let mut seen = HashSet::new();
        let mut slots = Vec::new();
        for _ in 0..n {
            let id = ParticleId(take(rows)?);
            if id.0 >= next_id || !seen.insert(id) {
                return Err("invalid resident pool ID".into());
            }
            let kind = index(rows)?;
            let template = m.templates.get(kind).ok_or("bad resident pool type")?;
            let mut states = Vec::new();
            for site in &template.sites {
                let x = index(rows)?;
                if x >= site.states.len().max(1) {
                    return Err("bad resident pool label".into());
                }
                states.push(x);
            }
            slots.push(Slot { id, kind, states });
        }
        let len = index(rows)?;
        if len != 0 && len != n {
            return Err("wrong resident removal pool size".into());
        }
        let mut order = Vec::new();
        let mut present = vec![false; len];
        for _ in 0..len {
            let slot = index(rows)?;
            if slot >= len || present[slot] {
                return Err("bad resident removal pool permutation".into());
            }
            present[slot] = true;
            order.push(slot);
        }
        if !order.is_empty() && order.is_sorted() {
            return Err("redundant resident removal pool permutation".into());
        }
        Ok(Self {
            owners: None,
            frame_order: Vec::new(),
            slots,
            next_id,
            order,
        })
    }

    // Slot compaction may exchange two IDs. Rebuild ownership after commit
    // and let normal migration transfer survivors to the next slot block.
    pub(super) fn partition(&mut self, ranks: usize) {
        let mut owners = HashMap::with_capacity(self.slots.len());
        for r in 0..ranks {
            for slot in &self.slots[super::block(self.slots.len(), r, ranks)] {
                owners.insert(slot.id, r);
            }
        }
        self.owners = Some(owners);
    }
    pub(super) fn owner(&self, id: ParticleId) -> Option<Result<usize>> {
        self.owners.as_ref().map(|o| {
            o.get(&id)
                .copied()
                .ok_or_else(|| "missing slot owner".into())
        })
    }

    fn sample(
        &mut self,
        m: &Model,
        rng: &mut Rng,
        center: impl FnMut(&Slot) -> Result<[f64; 3]>,
    ) -> Result<Update> {
        let mut update = Update::sample(
            m,
            &mut self.slots,
            self.next_id,
            &self.order,
            rng,
            |slot, pat| {
                slot.kind == pat.kind && pat.state.is_none_or(|s| s == slot.states[pat.site])
            },
            center,
        )?;
        // Keep identical sorted labels on all replicas, including changes
        // that will be sampled on the surviving slots after the edit pass.
        for (_, label, _, _) in m.rules.state_observations() {
            update.observations.entry(label.to_owned()).or_default();
        }
        Ok(update)
    }

    // One worker samples the exact serial edit order, including any failed
    // placement attempts. Other ranks need the final cursor and the poses,
    // but never repeat the rejection loops or removal sampling.
    fn shared_edits(
        &mut self,
        m: &Model,
        rng: &mut Rng,
        step: u64,
        team: &mut dyn super::Exchange,
    ) -> Result<Update> {
        let root = 1 + (step % (team.size() - 1) as u64) as usize;
        let mut header = b"NRED\x01".to_vec();
        for x in [
            m.fingerprint,
            step,
            self.next_id,
            self.slots.len() as u64,
            root as u64,
        ] {
            put(&mut header, x);
        }
        let mut msg = Vec::new();
        if team.rank() == root {
            let mut stream = rng.clone();
            let update = self.sample(m, &mut stream, |_| Err("missing parent exchange".into()))?;
            msg = header.clone();
            put(&mut msg, stream.next as u64);
            for word in stream.words {
                msg.extend_from_slice(&word.to_le_bytes());
            }
            put(&mut msg, update.vacant.len() as u64);
            for slot in update.vacant {
                put(&mut msg, slot as u64);
            }
            put(&mut msg, update.births.len() as u64);
            for p in update.births {
                super::write_particle(&mut msg, &p);
                for x in p.states {
                    put(&mut msg, x as u64);
                }
            }
            for &delta in update.observations.values() {
                put(&mut msg, delta as u64);
            }
            super::seal(&mut msg);
        }
        let update = team.broadcast_from(root, msg)?;
        self.read_edits(m, rng, &header, &update)
    }

    fn read_edits(
        &mut self,
        m: &Model,
        rng: &mut Rng,
        header: &[u8],
        msg: &[u8],
    ) -> Result<Update> {
        let mut rows = super::checked(msg)?
            .strip_prefix(header)
            .ok_or("wrong population step")?;
        let mut stream = rng.clone();
        stream.next = usize::try_from(take(&mut rows)?).map_err(|_| "bad population cursor")?;
        let (state, tail) = rows
            .split_at_checked(super::WORDS * 4)
            .ok_or("short population RNG")?;
        if stream.next > super::WORDS || state.iter().all(|&b| b == 0) {
            return Err("bad population RNG".into());
        }
        for (word, bytes) in stream.words.iter_mut().zip(state.as_chunks::<4>().0) {
            *word = u32::from_le_bytes(*bytes);
        }
        rows = tail;
        let mut skip = vec![false; self.slots.len()];
        let mut vacant = Vec::new();
        for _ in 0..take(&mut rows)? {
            let i = index(&mut rows)?;
            let flag = skip.get_mut(i).ok_or("unknown removal slot")?;
            if *flag {
                return Err("duplicate removal slot".into());
            }
            *flag = true;
            vacant.push(i);
        }
        let mut births = Vec::new();
        let n = take(&mut rows)?;
        self.next_id
            .checked_add(n)
            .ok_or("population ID exhaustion")?;
        for i in 0..n {
            let mut p = super::read_member(m, &mut rows)?;
            if p.id.0 != self.next_id + i
                || !m.rules.sources.iter().any(|(pat, _)| pat.kind == p.kind)
            {
                return Err("invalid newborn identity".into());
            }
            for site in &m.templates[p.kind].sites {
                let state = index(&mut rows)?;
                if state >= site.states.len().max(1) {
                    return Err("invalid newborn state".into());
                }
                p.states.push(state);
            }
            births.push(p);
        }
        let mut observations = m.initial_switches();
        for delta in observations.values_mut() {
            *delta = take(&mut rows)? as i64;
            if *delta < -(vacant.len() as i64) || *delta > births.len() as i64 {
                return Err("invalid population observable change".into());
            }
        }
        if !rows.is_empty() {
            return Err("trailing population data".into());
        }
        self.slots
            .try_reserve(births.len().saturating_sub(vacant.len()))
            .map_err(|e| e.to_string())?;
        *rng = stream;
        Ok(Update {
            observations,
            skip,
            vacant,
            births,
        })
    }

    pub(super) fn advance(
        &mut self,
        m: &Model,
        owned: &mut Vec<Particle>,
        rng: &mut Rng,
        domain: Partition,
        rank: usize,
        mut block_team: Option<(u64, &mut dyn super::Exchange)>,
    ) -> Result<Observations> {
        let mut update = if self.owners.is_some() && !m.rules.parents.active() {
            let (step, team) = block_team.as_mut().ok_or("missing edit exchange")?;
            self.shared_edits(m, rng, *step, *team)?
        } else {
            self.sample(m, rng, |slot| {
                let (step, team) = block_team.as_mut().ok_or("missing parent exchange")?;
                parent_center(slot.id, owned, *step, *team)
            })?
        };
        for (slot, skip) in self.slots.iter_mut().zip(&mut update.skip) {
            if !*skip {
                *skip =
                    m.counted_change(slot.kind, &mut slot.states, rng, &mut update.observations)?;
            }
        }
        let mut draws = if self.owners.is_some() {
            let (step, team) = block_team.ok_or("missing slot exchange")?;
            let mut need = vec![0];
            for r in 0..domain.ranks {
                let mut count = 0;
                for i in super::block(self.slots.len(), r, domain.ranks) {
                    if !update.skip[i] {
                        let t = &m.templates[self.slots[i].kind];
                        count += super::blocks::axes(t.d, t.dr);
                    }
                }
                need.push(need[r] + count);
            }
            Some(super::blocks::normals(rng, step, &need, team)?.into_iter())
        } else {
            None
        };
        let mut found = 0;
        let mut motions = crate::simulation::Motions::new(m, owned.len());
        for (slot, &skip) in self.slots.iter().zip(&update.skip) {
            let t = &m.templates[slot.kind];
            if let Ok(i) = owned.binary_search_by_key(&slot.id, |p| p.id) {
                if owned[i].kind != slot.kind {
                    return Err("resident pool type mismatch".into());
                }
                found += 1;
                if !skip {
                    motions.push(
                        i,
                        &mut owned[i],
                        match &mut draws {
                            Some(d) => super::blocks::motion(t.d, t.dr, m.dt, d),
                            None => crate::simulation::sample_motion(t, m.dt, rng),
                        },
                    )?;
                }
            } else if !skip && draws.is_none() {
                rng.skip_motion(t.d, t.dr);
            }
        }
        if found != owned.len() || draws.is_some_and(|mut v| v.next().is_some()) {
            return Err("unknown resident pool member".into());
        }
        motions.finish(owned)?;
        if !update.vacant.is_empty() {
            let dead: HashSet<_> = update.vacant.iter().map(|&i| self.slots[i].id).collect();
            owned.retain(|p| !dead.contains(&p.id));
        }
        // New IDs are monotonic, so owners remain in ID order even
        // when the independent removal pool reuses old storage slots.
        for p in &update.births {
            if domain.at(p.center[0], m.size[0])? == rank {
                let mut pose = p.clone();
                pose.states.clear();
                owned.push(pose);
            }
        }
        let observations = std::mem::take(&mut update.observations);
        self.frame_order = update.commit(
            &mut self.slots,
            &mut self.next_id,
            &mut self.order,
            |p| Slot {
                id: p.id,
                kind: p.kind,
                states: p.states,
            },
            |_, _| {},
        );
        if self.owners.is_some() {
            self.partition(domain.ranks);
        }
        Ok(observations)
    }

    pub(super) fn frame(&self, particles: Vec<Particle>) -> Result<Vec<Particle>> {
        let mut by_id: HashMap<_, _> = particles.into_iter().map(|p| (p.id, p)).collect();
        if by_id.len() != self.slots.len() {
            return Err("wrong resident pool population".into());
        }
        self.slots
            .iter()
            .map(|slot| {
                let mut p = by_id.remove(&slot.id).ok_or("missing resident particle")?;
                if p.kind != slot.kind {
                    return Err("resident frame type mismatch".into());
                }
                p.states.clone_from(&slot.states);
                Ok(p)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Simulation;

    fn load(name: &str) -> Model {
        Model::load_with_template_dir(
            format!("tests/fixtures/{name}.inp"),
            "../sample_inputs/VALIDATE_SUITE/create_destroy",
        )
        .unwrap()
    }

    #[test]
    fn independent_owners_restore_exact_slot_and_removal_order() {
        let d = Partition::new(8, 8).unwrap();
        let mut reordered = false;
        for name in [
            "independent/growth",
            "independent/reuse",
            "independent/zero",
            "free_sphere/source",
            "free_sphere/removal",
        ] {
            let m = load(name);
            let mut serial = Simulation::new(&m, 123).unwrap();
            while serial.iteration < m.last_iteration() {
                let mut bytes = Vec::new();
                encode(&serial, &mut bytes).unwrap();
                let before = serial.clone();
                serial.step().unwrap();
                let mut poses = Vec::new();
                let mut updated = None;
                for rank in 0..8 {
                    let mut pool = Pool::decode(&m, &mut bytes.as_slice()).unwrap();
                    let mut rng = before.rng.clone();
                    let mut owned: Vec<_> = before
                        .particles
                        .iter()
                        .filter(|p| d.at(p.center[0], m.size[0]).unwrap() == rank)
                        .cloned()
                        .collect();
                    owned.sort_unstable_by_key(|p| p.id);
                    pool.advance(&m, &mut owned, &mut rng, d, rank, None)
                        .unwrap();
                    assert_eq!(rng.next, serial.rng.next);
                    assert_eq!(rng.words, serial.rng.words);
                    assert_eq!(pool.next_id, serial.next_id);
                    assert_eq!(pool.order, serial.removal_order);
                    assert_eq!(pool.frame_order, serial.sites.point_slots.frame);
                    reordered |= !pool.order.is_empty();
                    poses.extend(owned);
                    updated = Some(pool);
                }
                let mut check = serial.clone();
                check.particles = updated.unwrap().frame(poses).unwrap();
                assert_eq!(check.snapshot(), serial.snapshot());
            }
        }
        assert!(reordered);
    }

    #[test]
    fn pool_records_reject_out_of_range_ids_and_bad_permutations() {
        let m = load("independent/reuse");
        let mut s = Simulation::new(&m, 123).unwrap();
        s.removal_order = (0..s.population()).rev().collect();
        let mut bytes = Vec::new();
        encode(&s, &mut bytes).unwrap();
        assert!(Pool::decode(&m, &mut bytes.as_slice()).is_ok());
        for (at, value) in [
            (0, 0),
            (16, s.next_id),
            (24, u64::MAX),
            (bytes.len() - 8, 1),
        ] {
            let mut damaged = bytes.clone();
            damaged[at..at + 8].copy_from_slice(&value.to_le_bytes());
            assert!(Pool::decode(&m, &mut damaged.as_slice()).is_err());
        }
        let pool = Pool::decode(&m, &mut bytes.as_slice()).unwrap();
        let mut partial = s.particles.clone();
        partial.pop();
        assert!(pool.frame(partial).is_err());
    }
}
