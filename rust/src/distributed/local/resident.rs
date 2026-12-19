//! Independent populations with spatial ownership between output frames.
//! State labels and MT19937 are replicated so every rank consumes the exact
//! serial sequence. Only the owner keeps and transforms a particle's pose.
use super::{
    put, read_member, seal, take, write_particle, Exchange, Model, Particle, Partition, Result,
    Simulation,
};
use crate::{
    checksum,
    math::{Rng, WORDS},
};
use std::{ops::Range, path::Path};

mod groups;
mod population;
use groups::{Groups, Routes};

struct Resident<'a> {
    model: &'a Model,
    domain: Partition,
    rank: usize,
    step: u64,
    rng: Rng,
    // Per type, flattened in particle and site order. Stateless types need no entries.
    labels: Vec<Vec<usize>>,
    owned: Vec<Particle>,
    groups: Groups,
    pool: Option<population::Pool>,
}

fn checked(data: &[u8]) -> Result<&[u8]> {
    let (body, hash) = data
        .split_last_chunk::<8>()
        .ok_or("short resident packet")?;
    if checksum(body) != u64::from_le_bytes(*hash) {
        return Err("bad resident checksum".into());
    }
    Ok(body)
}

// A reversible binary site with one outgoing rule per state always
// consumes exactly one uniform per particle. Divide that serial range
// by ID independently of pose ownership. Only the chosen IDs are shared.
fn binary_switch(m: &Model) -> bool {
    let [t] = m.templates.as_slice() else {
        return false;
    };
    let rules = &m.rules.changes;
    t.sites.len() == 1
        && t.sites[0].states.len() == 2
        && rules.len() == 2
        && (0..2).all(|s| {
            rules
                .iter()
                .any(|c| c.from.state == Some(s) && c.to == 1 - s)
        })
}

fn block(n: usize, rank: usize, size: usize) -> Range<usize> {
    let width = n / size;
    let extra = n % size;
    let start = rank * width + rank.min(extra);
    start..start + width + usize::from(rank < extra)
}

fn switch_packet(
    m: &Model,
    states: &[usize],
    rng: &mut Rng,
    step: u64,
    rank: usize,
    size: usize,
) -> Vec<u8> {
    let ids = block(states.len(), rank, size);
    let mut packet = b"NRSW\x01".to_vec();
    for value in [
        m.fingerprint,
        step,
        rank as u64,
        ids.start as u64,
        ids.end as u64,
    ] {
        put(&mut packet, value);
    }
    rng.skip_uniforms(ids.start);
    for id in ids.clone() {
        let mut local = [states[id]];
        if m.change_state(0, &mut local, rng) {
            put(&mut packet, id as u64);
        }
    }
    rng.skip_uniforms(states.len() - ids.end);
    seal(&mut packet);
    packet
}

fn distributed_switch(
    m: &Model,
    states: &mut [usize],
    rng: &mut Rng,
    step: u64,
    team: &mut dyn Exchange,
) -> Result<Vec<bool>> {
    let size = team.size();
    let local = switch_packet(m, states, rng, step, team.rank(), size);
    let packets = team.gather(&local)?;
    if packets.len() != size {
        return Err("missing state decisions".into());
    }
    let mut skip = vec![false; states.len()];
    for (rank, packet) in packets.iter().enumerate() {
        let ids = block(states.len(), rank, size);
        let mut rows = checked(packet)?
            .strip_prefix(b"NRSW\x01")
            .ok_or("bad decision packet")?;
        for expected in [
            m.fingerprint,
            step,
            rank as u64,
            ids.start as u64,
            ids.end as u64,
        ] {
            if take(&mut rows)? != expected {
                return Err("misrouted state decisions".into());
            }
        }
        let mut next = ids.start;
        while !rows.is_empty() {
            let i = usize::try_from(take(&mut rows)?).map_err(|_| "decision ID overflow")?;
            if i < next || i >= ids.end {
                return Err("unordered state decisions".into());
            }
            skip[i] = true;
            next = i + 1;
        }
    }
    for (label, &changed) in states.iter_mut().zip(&skip) {
        if changed {
            *label ^= 1;
        }
    }
    Ok(skip)
}

fn initial_data(s: &Simulation<'_>) -> Result<Vec<u8>> {
    if !population::variable(s.model) && s.next_id != s.population() as u64 {
        return Err(
            "--resident-motion requires fixed numbers of independent particles or fixed links"
                .into(),
        );
    }
    let mut data = b"NRST\x03".to_vec();
    for x in [s.model.fingerprint, s.iteration, s.rng.next as u64] {
        put(&mut data, x);
    }
    for x in s.rng.words {
        put(&mut data, u64::from(x));
    }
    if population::variable(s.model) {
        population::encode(s, &mut data)?;
    } else {
        let mut i = 0;
        for (kind, t) in s.model.templates.iter().enumerate() {
            let stateful = t.sites.iter().any(|site| !site.states.is_empty());
            for _ in 0..t.copies {
                let p = s.particles.get(i).ok_or("missing resident particle")?;
                if p.kind != kind || p.id.0 != i as u64 || p.states.len() != t.sites.len() {
                    return Err("resident motion requires original template and ID order".into());
                }
                if stateful {
                    for &state in &p.states {
                        put(&mut data, state as u64);
                    }
                }
                i += 1;
            }
        }
        if i != s.population() {
            return Err("resident population mismatch".into());
        }
        groups::encode(s, &mut data)?;
    }
    seal(&mut data);
    Ok(data)
}

impl<'a> Resident<'a> {
    fn start(
        model: &'a Model,
        step: u64,
        domain: Partition,
        rank: usize,
        data: &[u8],
    ) -> Result<Self> {
        let mut rows = checked(data)?
            .strip_prefix(b"NRST\x03")
            .ok_or("invalid resident start")?;
        if take(&mut rows)? != model.fingerprint || take(&mut rows)? != step {
            return Err("wrong resident model or step".into());
        }
        let mut rng = Rng::new(1);
        rng.next = usize::try_from(take(&mut rows)?).map_err(|_| "invalid RNG cursor")?;
        if rng.next > WORDS {
            return Err("invalid resident RNG cursor".into());
        }
        for x in &mut rng.words {
            *x = u32::try_from(take(&mut rows)?).map_err(|_| "invalid RNG word")?;
        }
        let mut labels = Vec::new();
        let (groups, pool) = if population::variable(model) {
            (
                Groups::default(),
                Some(population::Pool::decode(model, &mut rows)?),
            )
        } else {
            for t in &model.templates {
                let mut states = Vec::new();
                if t.sites.iter().any(|site| !site.states.is_empty()) {
                    for _ in 0..t.copies {
                        for site in &t.sites {
                            let state = take(&mut rows)?;
                            if state >= site.states.len().max(1) as u64 {
                                return Err("bad resident state".into());
                            }
                            states.push(state as usize);
                        }
                    }
                }
                labels.push(states);
            }
            (Groups::decode(model, &mut rows)?, None)
        };
        if !rows.is_empty() {
            return Err("trailing resident state".into());
        }
        Ok(Self {
            model,
            domain,
            rank,
            step,
            rng,
            labels,
            owned: Vec::new(),
            groups,
            pool,
        })
    }

    fn owner(&self, p: &Particle) -> Result<usize> {
        self.domain.at(p.center[0], self.model.size[0])
    }

    fn header(&self, phase: u8, from: usize, to: usize) -> Vec<u8> {
        let mut packet = b"NRSD\x01".to_vec();
        packet.push(phase);
        for v in [
            self.model.fingerprint,
            self.step,
            self.domain.ranks as u64,
            from as u64,
            to as u64,
        ] {
            put(&mut packet, v);
        }
        packet
    }

    // During initialization all input originates at rank zero. A migration
    // sends only changed owners. Frame collection has a single destination.
    fn exchange(
        &self,
        team: &mut dyn Exchange,
        phase: u8,
        input: &[Particle],
    ) -> Result<Vec<Particle>> {
        let mut outgoing: Vec<_> = (0..self.domain.ranks)
            .map(|r| self.header(phase, self.rank, r))
            .collect();
        let mut routes = Routes::default();
        for p in input {
            let owner = routes.owner(self, p)?;
            let to = if phase == FRAME { 0 } else { owner };
            write_particle(&mut outgoing[to], p);
        }
        routes.finish()?;
        for task in &mut outgoing {
            seal(task);
        }
        let incoming = team.route(outgoing)?;
        if incoming.len() != self.domain.ranks {
            return Err("missing resident sender".into());
        }
        let mut result = Vec::new();
        for (from, packet) in incoming.iter().enumerate() {
            let head = self.header(phase, from, self.rank);
            let mut rows = checked(packet)?
                .strip_prefix(head.as_slice())
                .ok_or("wrong resident route or step")?;
            let mut routes = Routes::default();
            let mut previous = None;
            while !rows.is_empty() {
                let p = read_member(self.model, &mut rows)?;
                let owner = routes.owner(self, &p)?;
                if previous.is_some_and(|id| id >= p.id)
                    || (phase == INIT && from != 0)
                    || (phase == MOVE && from == self.rank)
                    || (phase == FRAME && (self.rank != 0 || owner != from))
                    || (phase != FRAME && owner != self.rank)
                {
                    return Err("unordered or misrouted resident particle".into());
                }
                p.validate_independent_plane(self.model)?;
                if !p.inside(self.model.size)
                    || self
                        .model
                        .sphere_radius()
                        .is_some_and(|r| !crate::sphere::inside(&p, r))
                {
                    return Err("resident motion outside container".into());
                }
                previous = Some(p.id);
                result.push(p);
            }
            routes.finish()?;
        }
        Ok(result)
    }

    fn advance_fixed(&mut self, team: &mut dyn Exchange) -> Result<()> {
        let m = self.model;
        let mut skip = Vec::new();
        if team.size() > 1
            && self.labels.len() == 1
            && self.labels[0].len() >= 4096
            && binary_switch(m)
        {
            skip = distributed_switch(m, &mut self.labels[0], &mut self.rng, self.step, team)?;
        } else if !m.rules.changes.is_empty() {
            for (kind, t) in m.templates.iter().enumerate() {
                if self.labels[kind].is_empty() {
                    skip.resize(skip.len() + t.copies, false);
                } else {
                    for states in self.labels[kind].chunks_exact_mut(t.sites.len()) {
                        skip.push(m.change_state(kind, states, &mut self.rng));
                    }
                }
            }
        }
        let mut slot = 0;
        let mut motions = crate::simulation::Motions::new(m, self.owned.len());
        let mut local = self.owned.iter_mut().enumerate().peekable();
        for (kind, t) in m.templates.iter().enumerate() {
            for _ in 0..t.copies {
                let id = slot;
                slot += 1;
                let p = local.next_if(|(_, p)| p.id.0 == id as u64);
                if p.as_ref().is_some_and(|(_, p)| p.kind != kind) {
                    return Err("wrong resident template".into());
                }
                if self.groups.linked(id) || !skip.is_empty() && skip[id] {
                    continue;
                }
                if let Some((i, p)) = p {
                    motions.push(
                        i,
                        p,
                        crate::simulation::sample_motion(t, m.dt, &mut self.rng),
                    )?;
                } else {
                    self.rng.skip_motion(t.d, t.dr);
                }
            }
        }
        if local.next().is_some() {
            return Err("invalid resident ID".into());
        }
        motions.finish(&mut self.owned)?;
        self.groups.advance(m, &mut self.owned, &mut self.rng)?;
        Ok(())
    }
    fn advance(&mut self, team: &mut dyn Exchange) -> Result<()> {
        if let Some(pool) = &mut self.pool {
            pool.advance(
                self.model,
                &mut self.owned,
                &mut self.rng,
                self.domain,
                self.rank,
            )?;
        } else {
            self.advance_fixed(team)?;
        }
        self.step += 1;
        let mut leaving = Vec::new();
        let mut staying = Vec::new();
        let mut routes = Routes::default();
        for p in std::mem::take(&mut self.owned) {
            if routes.owner(self, &p)? == self.rank {
                staying.push(p);
            } else {
                leaving.push(p);
            }
        }
        routes.finish()?;
        let arriving = self.exchange(team, MOVE, &leaving)?;
        if !arriving.is_empty() {
            staying.extend(arriving);
            sort_unique(&mut staying)?;
        }
        self.owned = staying;
        Ok(())
    }

    fn frame(&self, team: &mut dyn Exchange) -> Result<Vec<Particle>> {
        let mut particles = self.exchange(team, FRAME, &self.owned)?;
        if self.rank == 0 {
            sort_unique(&mut particles)?;
            if let Some(pool) = &self.pool {
                return pool.frame(particles);
            }
            let mut slot = 0;
            for (kind, t) in self.model.templates.iter().enumerate() {
                let width = t.sites.len();
                for i in 0..t.copies {
                    let p = particles
                        .get_mut(slot)
                        .ok_or("missing resident frame particle")?;
                    if p.id.0 != slot as u64 || p.kind != kind {
                        return Err("wrong resident frame ID or type".into());
                    }
                    if self.labels[kind].is_empty() {
                        p.states.resize(width, 0);
                    } else {
                        p.states
                            .extend_from_slice(&self.labels[kind][i * width..(i + 1) * width]);
                    }
                    slot += 1;
                }
            }
            if slot != particles.len() {
                return Err("extra resident frame particle".into());
            }
        }
        Ok(particles)
    }
}

const INIT: u8 = 0;
const MOVE: u8 = 1;
const FRAME: u8 = 2;

fn sort_unique(particles: &mut [Particle]) -> Result<()> {
    particles.sort_unstable_by_key(|p| p.id);
    if particles.windows(2).any(|p| p[0].id == p[1].id) {
        return Err("duplicate resident particle".into());
    }
    Ok(())
}

// A step with no scheduled output needs only the local coordinates. State
// changes emit no bond events. Include every output cadence in run_segment_by.
fn due(m: &Model, i: u64, end: u64, export: bool) -> bool {
    i == end
        || [
            Some(m.time_write),
            Some(m.traj_write),
            Some(m.restart_write),
            m.checkpoint,
            m.pdb_write,
            m.bonded_write,
            m.transition_write,
        ]
        .into_iter()
        .flatten()
        .any(|p| i.is_multiple_of(p))
        || (export || m.rng_write) && i.is_multiple_of(m.checkpoint.unwrap_or((m.n / 10).max(1)))
}

pub(super) fn run(
    m: &Model,
    initial: Option<Simulation<'_>>,
    steps: Range<u64>,
    dir: &Path,
    team: &mut dyn Exchange,
    export: bool,
    rank_output: bool,
) -> Result<usize> {
    let domain = Partition::new(team.size(), team.size())?;
    let rank = team.rank();
    let boot = initial
        .as_ref()
        .map(initial_data)
        .transpose()?
        .unwrap_or_default();
    let mut state = {
        let reports = team.gather(&boot)?;
        if reports.len() != domain.ranks || reports[1..].iter().any(|v| !v.is_empty()) {
            return Err("unexpected resident start sender".into());
        }
        Resident::start(m, steps.start, domain, rank, &reports[0])?
    };
    drop(boot);
    let end = steps.end;
    if let Some(mut s) = initial {
        s.run_segment_by(
            end,
            dir,
            export,
            rank_output.then_some(domain.ranks),
            |writer| {
                let first = writer.iteration == steps.start;
                if first {
                    if state.pool.is_some() {
                        sort_unique(&mut writer.particles)?;
                    }
                    state.owned = state.exchange(team, INIT, &writer.particles)?;
                }
                // Drop the output frame before the next motion round.
                writer.particles = Vec::new();
                writer.bond_changes.clear();
                state.advance(team)?;
                writer.iteration = state.step;
                if due(m, state.step, end, export) {
                    writer.particles = state.frame(team)?;
                    writer.rng = state.rng.clone();
                    if let Some(pool) = &state.pool {
                        writer.next_id = pool.next_id;
                        writer.removal_order.clone_from(&pool.order);
                    }
                }
                Ok(())
            },
        )?;
        Ok(s.population())
    } else {
        if !steps.is_empty() {
            state.owned = state.exchange(team, INIT, &[])?;
        }
        for _ in steps {
            state.advance(team)?;
            if due(m, state.step, end, export) {
                state.frame(team)?;
            }
        }
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Decisions(Vec<Vec<u8>>);
    impl Exchange for Decisions {
        fn rank(&self) -> usize {
            0
        }
        fn size(&self) -> usize {
            self.0.len()
        }
        fn gather(&mut self, local: &[u8]) -> Result<Vec<Vec<u8>>> {
            assert_eq!(self.0[0], local);
            Ok(self.0.clone())
        }
    }

    #[test]
    fn partitioned_decisions_keep_serial_labels_and_rng() {
        let mut m =
            Model::load("../sample_inputs/VALIDATE_SUITE/unimolecular_reverse/uni_reverse.inp")
                .unwrap();
        assert!(binary_switch(&m));
        // Exercise both outcomes without requiring a rare stochastic hit.
        m.rules.changes[0].probability = 0.37;
        m.rules.changes[1].probability = 0.61;
        let original: Vec<_> = (0..5003).map(|i| i % 2).collect();
        let mut serial = Rng::new(42);
        let mut expected = original.clone();
        let changed: Vec<_> = expected
            .iter_mut()
            .map(|state| m.change_state(0, std::slice::from_mut(state), &mut serial))
            .collect();
        for size in [2, 3, 8] {
            let mut team = Decisions(
                (0..size)
                    .map(|rank| {
                        let mut rng = Rng::new(42);
                        let msg = switch_packet(&m, &original, &mut rng, 3, rank, size);
                        assert_eq!(rng.next, serial.next);
                        assert_eq!(rng.words, serial.words);
                        msg
                    })
                    .collect(),
            );
            let mut states = original.clone();
            let mut rng = Rng::new(42);
            assert_eq!(
                distributed_switch(&m, &mut states, &mut rng, 3, &mut team).unwrap(),
                changed
            );
            assert_eq!(states, expected);
            team.0[1].pop();
            let mut states = original.clone();
            assert!(distributed_switch(&m, &mut states, &mut Rng::new(42), 3, &mut team).is_err());
            assert_eq!(states, original);
        }
        m.rules.changes.pop();
        assert!(!binary_switch(&m));
    }
    struct Replay {
        rank: usize,
        expected: Vec<Vec<u8>>,
        incoming: Vec<Vec<u8>>,
    }
    impl Exchange for Replay {
        fn rank(&self) -> usize {
            self.rank
        }
        fn size(&self) -> usize {
            self.expected.len()
        }
        fn gather(&mut self, _: &[u8]) -> Result<Vec<Vec<u8>>> {
            panic!("unexpected global gather")
        }
        fn route(&mut self, out: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>> {
            assert_eq!(self.expected, out);
            Ok(std::mem::take(&mut self.incoming))
        }
    }

    fn serial_owner(r: &Resident<'_>, s: &Simulation<'_>, p: &Particle) -> usize {
        let leader = s
            .complexes
            .members(p.id)
            .map_or(p, |members| &s.particles[members[0]]);
        r.owner(leader).unwrap()
    }

    // Construct the entire routing matrix independently, using the serial
    // reference immediately before and after each move.
    fn replay(r: &Resident<'_>, phase: u8, old: &Simulation<'_>, next: &Simulation<'_>) -> Replay {
        let mut expected = Vec::new();
        let mut incoming = Vec::new();
        for rank in 0..r.domain.ranks {
            expected.push(r.header(phase, r.rank, rank));
            incoming.push(r.header(phase, rank, r.rank));
        }
        for (a, b) in old.particles.iter().zip(&next.particles) {
            let from = if phase == INIT {
                0
            } else {
                serial_owner(r, old, a)
            };
            let to = if phase == FRAME {
                0
            } else {
                serial_owner(r, next, b)
            };
            if phase == MOVE && from == to {
                continue;
            }
            if from == r.rank {
                write_particle(&mut expected[to], b);
            }
            if to == r.rank {
                write_particle(&mut incoming[from], b);
            }
        }
        for packet in expected.iter_mut().chain(&mut incoming) {
            seal(packet);
        }
        Replay {
            rank: r.rank,
            expected,
            incoming,
        }
    }

    #[test]
    fn residents_send_only_migrants_and_reassemble_serial_frames() {
        let model = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        verify_routes(&model, None);
        verify_routes(&model, Some("pairs"));
        verify_routes(&model, Some("ring"));
        let parallel = model.with_workers(std::sync::Arc::new(crate::workers::Reverse(4)));
        verify_routes(&parallel, None);
        verify_routes(&parallel, Some("pairs"));
    }

    fn verify_routes(model: &Model, links: Option<&str>) {
        let mut original =
            Simulation::with_coordinates(model, 123, "tests/fixtures/rigid/crossing.txt").unwrap();
        if let Some(name) = links {
            original
                .load_links(format!("tests/fixtures/rigid/{name}.links"))
                .unwrap();
        }
        let domain = Partition::new(8, 8).unwrap();
        let boot = initial_data(&original).unwrap();
        let mut crossed = false;
        for rank in 0..domain.ranks {
            let mut serial = original.clone();
            let mut r = Resident::start(model, 0, domain, rank, &boot).unwrap();
            let mut init = replay(&r, INIT, &serial, &serial);
            r.owned = r
                .exchange(
                    &mut init,
                    INIT,
                    if rank == 0 { &serial.particles } else { &[] },
                )
                .unwrap();
            for _ in 0..30 {
                let old = serial.clone();
                serial.step().unwrap();
                r.step += 1;
                let mut route = replay(&r, MOVE, &old, &serial);
                r.step -= 1;
                crossed |= old.particles.iter().zip(&serial.particles).any(|(a, b)| {
                    serial_owner(&r, &old, a).abs_diff(serial_owner(&r, &serial, b)) > 1
                });
                r.advance(&mut route).unwrap();
                assert_eq!(r.rng.next, serial.rng.next);
                assert_eq!(r.rng.words, serial.rng.words);
                assert_eq!(
                    r.owned.len(),
                    serial
                        .particles
                        .iter()
                        .filter(|p| serial_owner(&r, &serial, p) == rank)
                        .count()
                );
                let mut collect = replay(&r, FRAME, &serial, &serial);
                let poses = r.frame(&mut collect).unwrap();
                if rank == 0 {
                    let mut merged = serial.clone();
                    merged.particles = poses;
                    assert_eq!(merged.snapshot(), serial.snapshot());
                } else {
                    assert!(poses.is_empty());
                }
            }
        }
        assert!(crossed);
    }

    #[test]
    fn linked_packets_must_contain_whole_groups_in_order() {
        let m = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let mut s = Simulation::new(&m, 123).unwrap();
        s.load_links("tests/fixtures/rigid/pairs.links").unwrap();
        let boot = initial_data(&s).unwrap();
        let domain = Partition::new(4, 4).unwrap();
        let r = Resident::start(&m, 0, domain, 0, &boot).unwrap();
        let mut partial = Routes::default();
        partial.owner(&r, &s.particles[2]).unwrap();
        assert!(partial.finish().is_err());
        assert!(Routes::default().owner(&r, &s.particles[4]).is_err());
        let mut invalid = boot[..boot.len() - 8].to_vec();
        let n = invalid.len();
        invalid[n - 8..].copy_from_slice(&f64::NAN.to_le_bytes());
        seal(&mut invalid);
        assert!(Resident::start(&m, 0, domain, 0, &invalid).is_err());
        let mut invalid = boot[..boot.len() - 8].to_vec();
        invalid[n - 56..n - 48].copy_from_slice(&2u64.to_le_bytes());
        seal(&mut invalid);
        assert!(Resident::start(&m, 0, domain, 0, &invalid).is_err());
    }

    #[test]
    fn invalid_start_and_corrupt_or_incomplete_frames_are_rejected() {
        let model = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let mut s = Simulation::new(&model, 123).unwrap();
        let d = Partition::new(4, 4).unwrap();
        let mut boot = initial_data(&s).unwrap();
        let r = Resident::start(&model, 0, d, 0, &boot).unwrap();
        assert!(Resident::start(&model, 1, d, 0, &boot).is_err());
        boot.pop();
        assert!(Resident::start(&model, 0, d, 0, &boot).is_err());
        let mut r = r;
        r.owned = s
            .particles
            .iter()
            .filter(|p| r.owner(p).unwrap() == 0)
            .cloned()
            .collect();
        let owner = r.owner(&s.particles[0]).unwrap();
        for damage in 0..5 {
            let mut collect = replay(&r, FRAME, &s, &s);
            let msg = &mut collect.incoming[owner];
            match damage {
                0 => {
                    msg.pop();
                }
                1 => {
                    *msg = r.header(FRAME, owner, 0);
                    seal(msg);
                }
                2 => {
                    *msg = r.header(MOVE, owner, 0);
                    seal(msg);
                }
                3 => {
                    msg.truncate(msg.len() - 8);
                    write_particle(msg, &s.particles[0]);
                    seal(msg);
                }
                _ => {
                    let other = (owner + 1) % 4;
                    let misplaced = &mut collect.incoming[other];
                    *misplaced = r.header(FRAME, other, 0);
                    write_particle(misplaced, &s.particles[0]);
                    seal(misplaced);
                }
            }
            assert!(r.frame(&mut collect).is_err());
        }
        s.particles.swap(0, 1);
        assert!(initial_data(&s).is_err());
    }

    #[test]
    fn collect_only_at_scheduled_output_or_end() {
        let mut model = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        model.traj_write = 7;
        model.bonded_write = Some(11);
        model.checkpoint = Some(13);
        for i in 1..=15 {
            assert_eq!(
                due(&model, i, 15, false),
                [5, 7, 10, 11, 13, 14, 15].contains(&i)
            );
        }
        model.checkpoint = None;
        assert!(!due(&model, 6, 15, false));
        assert!(due(&model, 6, 15, true));
    }
}
