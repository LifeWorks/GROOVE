//! For independent particles, assign consecutive IDs to each rank.
//! Polar rejection makes the number of accepted pairs per block variable.
//! Exchange only normals straddling ID boundaries and the final MT state.
use super::{
    checked, put, seal, switch_start, take, Exchange, Partition, Resident, Result, Rng, WORDS,
};
use std::ops::Range;

fn overlap(source: Range<usize>, target: Range<usize>) -> Range<usize> {
    let lo = target.start.clamp(source.start, source.end);
    let hi = target.end.clamp(source.start, source.end);
    lo - source.start..hi - source.start
}

pub(super) fn normals(
    rng: &mut Rng,
    step: u64,
    need: &[usize],
    team: &mut dyn Exchange,
) -> Result<Vec<f64>> {
    let (rank, size) = (team.rank(), team.size());
    let total = need[size];
    if total == 0 {
        return Ok(Vec::new());
    }
    // Aim just below 4/pi pairs per sample. The last rank completes a
    // short draw. If we overshoot, reconstruct the exact final MT cursor.
    let pairs = total * 5 / (4 * size);
    let mut local = switch_start(rng, pairs * 2 * size, usize::MAX, step, team)?;
    let start = local.clone();
    let mut accepted = Vec::with_capacity(pairs);
    for i in 1..=pairs {
        if let Some(pair) = local.polar_candidate() {
            accepted.push((Rng::normal(pair), 2 * i));
        }
    }
    let mut info = b"NRBC\x01".to_vec();
    for x in [step, rank as u64, total as u64, accepted.len() as u64] {
        put(&mut info, x);
    }
    seal(&mut info);
    let packets = team.gather(&info)?;
    if packets.len() != size {
        return Err("missing block counts".into());
    }
    let mut have = vec![0usize];
    for (from, msg) in packets.iter().enumerate() {
        let mut rows = checked(msg)?
            .strip_prefix(b"NRBC\x01")
            .ok_or("invalid block counts")?;
        for x in [step, from as u64, total as u64] {
            if take(&mut rows)? != x {
                return Err("misrouted block counts".into());
            }
        }
        let n = take(&mut rows)?;
        if n > pairs as u64 || !rows.is_empty() || (from == rank && n != accepted.len() as u64) {
            return Err("invalid accepted count".into());
        }
        have.push(have[from] + n as usize);
    }
    let end = have[1..]
        .iter()
        .position(|&n| n >= total)
        .unwrap_or(size - 1);
    if rank == end {
        let k = total - have[rank];
        if accepted.len() > k || (accepted.len() == k && accepted[k - 1].1 != 2 * pairs) {
            local = start;
            local.skip_uniforms(accepted[k - 1].1);
        }
        while accepted.len() < k {
            if let Some(pair) = local.polar_candidate() {
                accepted.push((Rng::normal(pair), 0));
            }
        }
    }
    have[size] = have[size].max(total);
    let shared =
        |from: usize, to: usize| overlap(have[from]..have[from + 1], need[to]..need[to + 1]);
    let mut outgoing = Vec::with_capacity(size);
    for to in 0..size {
        let mut msg = b"NRBN\x01".to_vec();
        for x in [step, rank as u64, to as u64, total as u64] {
            put(&mut msg, x);
        }
        if rank == end {
            put(&mut msg, local.next as u64);
            for word in local.words {
                msg.extend_from_slice(&word.to_le_bytes());
            }
        }
        if to != rank {
            for &(n, _) in &accepted[shared(rank, to)] {
                put(&mut msg, n.to_bits());
            }
        }
        seal(&mut msg);
        outgoing.push(msg);
    }
    let incoming = team.route(outgoing)?;
    if incoming.len() != size {
        return Err("missing normal blocks".into());
    }
    let mut result = Vec::with_capacity(need[rank + 1] - need[rank]);
    for (from, msg) in incoming.iter().enumerate() {
        let mut rows = checked(msg)?
            .strip_prefix(b"NRBN\x01")
            .ok_or("invalid normal block")?;
        for x in [step, from as u64, rank as u64, total as u64] {
            if take(&mut rows)? != x {
                return Err("misrouted normal block".into());
            }
        }
        if from == end {
            let cursor = take(&mut rows)?;
            let (state, tail) = rows.split_at_checked(WORDS * 4).ok_or("short block RNG")?;
            if !(1..=WORDS as u64).contains(&cursor) || state.iter().all(|&x| x == 0) {
                return Err("invalid block RNG".into());
            }
            rng.next = cursor as usize;
            for (word, b) in rng.words.iter_mut().zip(state.as_chunks::<4>().0) {
                *word = u32::from_le_bytes(*b);
            }
            rows = tail;
        }
        let range = shared(from, rank);
        if from == rank {
            result.extend(accepted[range].iter().map(|p| p.0));
        } else {
            for _ in range {
                let n = f64::from_bits(take(&mut rows)?);
                if !n.is_finite() {
                    return Err("invalid normal".into());
                }
                result.push(n);
            }
        }
        if !rows.is_empty() {
            return Err("extra block data".into());
        }
    }
    if result.len() != need[rank + 1] - need[rank] {
        return Err("incomplete motion block".into());
    }
    Ok(result)
}

pub(super) fn axes(d: [f64; 3], dr: [f64; 3]) -> usize {
    d.into_iter().chain(dr).filter(|&v| v != 0.).count()
}

pub(super) fn motion(
    d: [f64; 3],
    dr: [f64; 3],
    dt: f64,
    draws: &mut impl Iterator<Item = f64>,
) -> ([f64; 3], [f64; 3]) {
    let mut scale = |v| Rng::scale_normals(v, dt, || draws.next().expect("checked block size"));
    (scale(d), scale(dr))
}

impl Resident<'_> {
    pub(super) fn block_motion(
        &mut self,
        ids: Partition,
        skip: &[bool],
        team: &mut dyn Exchange,
    ) -> Result<()> {
        let started = self.profile.mark();
        let m = self.model;
        // The serial stream visits free particles in template order, then
        // rigid bodies in order of the first ID. Never split a rigid body.
        let mut need = vec![0];
        for r in 0..team.size() {
            let range = ids.owned(r).ok_or("missing ID block")?;
            let mut start = 0;
            let mut count = 0;
            for t in &m.templates {
                let end = start + t.copies;
                let chunk = range.start.max(start)..range.end.min(end);
                let active = if skip.is_empty() && self.groups.is_empty() {
                    chunk.len()
                } else {
                    chunk
                        .filter(|&i| !self.groups.linked(i) && (skip.is_empty() || !skip[i]))
                        .count()
                };
                count += active * axes(t.d, t.dr);
                start = end;
            }
            need.push(need[r] + count);
        }
        let mut next = normals(&mut self.rng, self.step, &need, team)?.into_iter();
        let mut motions = crate::simulation::Motions::new(m, self.owned.len());
        for (i, p) in self.owned.iter_mut().enumerate() {
            let id = p.id.0 as usize;
            if self.groups.linked(id) || !skip.is_empty() && skip[id] {
                continue;
            }
            let t = &m.templates[p.kind];
            motions.push(i, p, motion(t.d, t.dr, m.dt, &mut next))?;
        }
        motions.finish(&mut self.owned)?;
        if next.next().is_some() {
            return Err("incomplete block motion".into());
        }
        if !self.groups.is_empty() {
            need.fill(0);
            for (id, d, dr) in self.groups.motions() {
                need[ids.owner(id).ok_or("invalid rigid block")? + 1] += axes(d, dr);
            }
            for i in 1..need.len() {
                need[i] += need[i - 1];
            }
            let mut draws = normals(&mut self.rng, self.step, &need, team)?.into_iter();
            self.groups.apply(m, &mut self.owned, |d, dr, local| {
                local.then(|| motion(d, dr, m.dt, &mut draws))
            })?;
            if draws.next().is_some() {
                return Err("incomplete rigid block".into());
            }
        }
        if let Some(t) = started {
            self.profile.motion += t.elapsed();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Emulate the blocking collectives with a channel per destination.
    struct Team {
        rank: usize,
        tx: Vec<std::sync::mpsc::Sender<Vec<u8>>>,
        rx: Vec<std::sync::mpsc::Receiver<Vec<u8>>>,
    }
    impl Exchange for Team {
        fn rank(&self) -> usize {
            self.rank
        }
        fn size(&self) -> usize {
            self.tx.len()
        }
        fn route(&mut self, out: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>> {
            assert_eq!(out.len(), self.size());
            // A motion prefix must come from the designated worker, even
            // on steps where the writer has the only live particles.
            if let Some(msg) = out.first().filter(|m| m.starts_with(b"NRSP")) {
                let step = u64::from_le_bytes(msg[5..13].try_into().unwrap());
                assert_eq!(self.rank, 1 + step as usize % (self.size() - 1));
            }
            for (to, m) in self.tx.iter().zip(out) {
                to.send(m).unwrap();
            }
            Ok(self
                .rx
                .iter()
                .map(|rx| rx.recv_timeout(std::time::Duration::from_secs(10)).unwrap())
                .collect())
        }
        fn gather(&mut self, local: &[u8]) -> Result<Vec<Vec<u8>>> {
            self.route(vec![local.to_vec(); self.size()])
        }
    }

    fn make_teams(size: usize) -> Vec<Team> {
        let mut teams: Vec<_> = (0..size)
            .map(|rank| Team {
                rank,
                tx: vec![],
                rx: vec![],
            })
            .collect();
        for src in 0..size {
            for dest in 0..size {
                let (tx, rx) = std::sync::mpsc::channel();
                teams[src].tx.push(tx);
                teams[dest].rx.push(rx);
            }
        }
        teams
    }

    #[test]
    fn resident_blocks_replay_compacted_slots_and_whole_rigid_groups() {
        use super::super::{initial_data, Model, Simulation, INIT};
        let rigid = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let mut s =
            Simulation::with_coordinates(&rigid, 123, "tests/fixtures/rigid/crossing.txt").unwrap();
        compare(&s, 10);
        s.load_links("tests/fixtures/rigid/ring.links").unwrap();
        compare(&s, 10);
        for file in ["reuse", "zero", "growth"] {
            let m = Model::load_with_template_dir(
                format!("tests/fixtures/independent/{file}.inp"),
                "../sample_inputs/VALIDATE_SUITE/create_destroy",
            )
            .unwrap();
            let mut s = Simulation::new(&m, 123).unwrap();
            s.step().unwrap();
            compare(&s, m.last_iteration() - 1);
        }
        fn compare(initial: &Simulation<'_>, steps: u64) {
            let size = 8;
            let domain = Partition::new(size, size).unwrap();
            let mut boot = initial_data(initial).unwrap();
            boot.truncate(boot.len() - 8);
            boot[21..29].copy_from_slice(&1u64.to_le_bytes());
            seal(&mut boot);
            std::thread::scope(|scope| {
                for mut team in make_teams(size) {
                    let mut serial = initial.clone();
                    let mut r =
                        Resident::start(serial.model, serial.iteration, domain, team.rank, &boot)
                            .unwrap();
                    scope.spawn(move || {
                        let mut input = serial.particles.clone();
                        input.sort_by_key(|p| p.id);
                        if team.rank != 0 {
                            input.clear();
                        }
                        r.owned = r.exchange(&mut team, INIT, &input).unwrap();
                        for _ in 0..steps {
                            serial.step().unwrap();
                            r.advance(&mut team).unwrap();
                            assert_eq!(r.rng.words, serial.rng.words);
                            assert_eq!(r.rng.next, serial.rng.next);
                            let poses = r.frame(&mut team).unwrap();
                            if team.rank == 0 {
                                let mut actual = serial.clone();
                                actual.particles = poses;
                                if let Some(pool) = &r.pool {
                                    actual.next_id = pool.next_id;
                                    actual.removal_order.clone_from(&pool.order);
                                }
                                assert!(actual.snapshot() == serial.snapshot());
                            }
                        }
                    });
                }
            });
        }
    }

    #[test]
    fn normal_blocks_match_serial_across_empty_ranks_and_refills() {
        let size = 4;
        std::thread::scope(|scope| {
            for mut team in make_teams(size) {
                let rank = team.rank;
                scope.spawn(move || {
                    for (step, need) in [
                        [0, 0, 0, 0, 0],
                        [0, 1, 1, 1, 1],
                        [0, 0, 10, 17, 17],
                        [0, 91, 250, 1023, 10007],
                    ]
                    .iter()
                    .enumerate()
                    {
                        let mut rng = Rng::new(22);
                        rng.skip_uniforms(623);
                        let mut serial = rng.clone();
                        let reference: Vec<_> = (0..need[size])
                            .map(|_| serial.displacement([0.5, 0., 0.], 1.)[0])
                            .collect();
                        let values = normals(&mut rng, step as u64, need, &mut team).unwrap();
                        assert_eq!(values, reference[need[rank]..need[rank + 1]]);
                        assert_eq!(rng.next, serial.next);
                        assert_eq!(rng.words, serial.words);
                    }
                });
            }
        });
    }
    #[test]
    fn disjoint_and_empty_normal_ranges() {
        for r in [0..3, 3..3, 3..7, 7..12, 15..17] {
            let got: Vec<_> = (3..10).collect::<Vec<_>>()[overlap(3..10, r.clone())].to_vec();
            assert_eq!(got, r.filter(|i| (3..10).contains(i)).collect::<Vec<_>>());
        }
    }
}
