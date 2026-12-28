//! Deterministic distributed motion and contact searches.
//!
//! In the default mode each rank retains the model, slot order, random stream and population.
//! Independent motion uses owned transforms. Interacting systems distribute
//! the main contact search and replay events and motion on every rank. The transport
//! owns error coordination and must stop other ranks if any rank fails.

mod contacts;
mod local;
pub mod metrics;
pub mod space;
use crate::{checksum, simulation::Particle, Result, Simulation};
pub(crate) use contacts::Slab;
pub(crate) use local::WorkerOptions;
use std::{ops::Range, path::Path};

/// Transport costs for a group of completed neighbor and convergence calls.
/// Durations are rank-local nanoseconds. Waiting includes MPI progress.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ExchangeProfile {
    pub alltoall_calls: u64,
    pub allgather_calls: u64,
    pub idle_routes: u64,
    pub pack_ns: u128,
    pub post_ns: u128,
    pub wait_ns: u128,
    pub unpack_ns: u128,
}

/// Ordered variable-length exchange on a fixed group of ranks.
pub trait Exchange {
    /// Zero-based rank in the group.
    fn rank(&self) -> usize;
    /// Number of ranks including the caller.
    fn size(&self) -> usize;
    /// All ranks must enter the same profiling interval before exchanging.
    fn begin_exchange_profile(&mut self) -> Result<()> {
        Err("this transport does not support --profile-exchange".into())
    }
    /// End the interval and return just its local counters.
    fn finish_exchange_profile(&mut self) -> Result<ExchangeProfile> {
        Err("this transport does not support --profile-exchange".into())
    }
    /// Return one byte buffer per rank, in increasing rank order.
    fn gather(&mut self, local: &[u8]) -> Result<Vec<Vec<u8>>>;
    /// Broadcast a variable-size update without requiring every rank to
    /// materialize a list of empty senders. Non-producers supply no data.
    fn broadcast_from(&mut self, root: usize, packet: Vec<u8>) -> Result<Vec<u8>> {
        if root >= self.size() || (self.rank() != root && !packet.is_empty()) {
            return Err("invalid broadcast producer".into());
        }
        let mut messages = self.gather(&packet)?;
        if messages.len() != self.size()
            || messages
                .iter()
                .enumerate()
                .any(|(r, p)| r != root && !p.is_empty())
        {
            return Err("unexpected broadcast sender".into());
        }
        Ok(messages.swap_remove(root))
    }
    /// Rank zero supplies one task per rank. Workers supply an empty vector.
    /// Transports may specialize this star pattern with a scatter collective.
    fn scatter_work(&mut self, tasks: Vec<Vec<u8>>) -> Result<Vec<u8>> {
        self.scatter_from(0, tasks)
    }
    /// All ranks agree on the producer before entering the collective.
    fn scatter_from(&mut self, root: usize, mut tasks: Vec<Vec<u8>>) -> Result<Vec<u8>> {
        if root >= self.size() || tasks.len() != if self.rank() == root { self.size() } else { 0 } {
            return Err("invalid work producer".into());
        }
        if self.rank() != root {
            tasks.resize_with(self.size(), Vec::new);
        }
        let mut incoming = self.route(tasks)?;
        if incoming.len() != self.size()
            || incoming
                .iter()
                .enumerate()
                .any(|(rank, v)| rank != root && !v.is_empty())
        {
            return Err("unexpected work sender".into());
        }
        Ok(incoming.swap_remove(root))
    }
    /// Collect replies in rank order at rank zero only.
    fn collect_work(&mut self, reply: Vec<u8>) -> Result<Vec<Vec<u8>>> {
        let mut replies = vec![vec![]; self.size()];
        replies[0] = reply;
        let results = self.route(replies)?;
        if results.len() != self.size()
            || (self.rank() != 0 && results.iter().any(|v| !v.is_empty()))
        {
            return Err("unexpected work reply".into());
        }
        Ok(if self.rank() == 0 {
            results
        } else {
            Vec::new()
        })
    }
    /// Exchange directed neighbor messages. Every rank participates once
    /// per round, including ranks with no sends or no neighbors. A peer
    /// may occur once in any order. Empty payloads mean no message.
    /// Returns nonempty payloads in increasing source order. Adjacency
    /// need not be symmetric. Local work stays on the caller.
    ///
    /// The default uses the transport's existing all-to-all routing. A
    /// backend can specialize this method without changing the order.
    /// An error ends the round and must be propagated to the transport.
    fn neighbors(&mut self, outgoing: Vec<(usize, Vec<u8>)>) -> Result<Vec<(usize, Vec<u8>)>> {
        let (rank, n) = (self.rank(), self.size());
        if rank >= n {
            return Err("invalid neighbor rank".into());
        }
        let mut sends = vec![None; n];
        for (peer, payload) in outgoing {
            if peer == rank || peer >= n || sends[peer].is_some() {
                return Err("invalid or repeated neighbor".into());
            }
            sends[peer] = Some(payload);
        }
        let messages = self.route(sends.into_iter().map(Option::unwrap_or_default).collect())?;
        if messages.len() != n || !messages[rank].is_empty() {
            return Err("inconsistent neighbor response".into());
        }
        Ok(messages
            .into_iter()
            .enumerate()
            .filter(|(_, bytes)| !bytes.is_empty())
            .collect())
    }

    /// Send one buffer per destination, returning one buffer per source.
    /// Required for local motion or routed contact work.
    fn route(&mut self, _outgoing: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>> {
        Err("transport has no per-rank routing".into())
    }
}

/// Partition along x. The first ranks receive one extra cell when needed.
#[derive(Clone, Copy, Debug)]
pub struct Partition {
    cells: usize,
    ranks: usize,
}

impl Partition {
    /// Require at least one cell per rank. Ranks may have zero particles.
    pub fn new(cells: usize, ranks: usize) -> Result<Self> {
        if ranks == 0 || ranks > cells || cells > u32::MAX as usize {
            return Err("invalid cell or rank count".into());
        }
        Ok(Self { cells, ranks })
    }
    fn start(self, rank: usize) -> usize {
        rank * (self.cells / self.ranks) + rank.min(self.cells % self.ranks)
    }
    /// Half-open interval of owned global cells, excluding halo cells.
    pub fn owned(self, rank: usize) -> Option<Range<usize>> {
        (rank < self.ranks).then(|| self.start(rank)..self.start(rank + 1))
    }
    /// Half-open interval with one extra cell at each interior boundary.
    pub fn visible(self, rank: usize) -> Option<Range<usize>> {
        let cells = self.owned(rank)?;
        Some(cells.start.saturating_sub(1)..cells.end.saturating_add(1).min(self.cells))
    }
    /// Local index including the left halo when present.
    pub fn local(self, rank: usize, cell: usize) -> Option<usize> {
        let cells = self.visible(rank)?;
        cells.contains(&cell).then(|| cell - cells.start)
    }
    /// The unique owner of a valid global cell.
    pub fn owner(self, cell: usize) -> Option<usize> {
        if cell >= self.cells {
            return None;
        }
        let base = self.cells / self.ranks;
        let extra = self.cells % self.ranks;
        let prefix = extra * base + extra;
        Some(if cell < prefix {
            cell / (base + 1)
        } else {
            extra + (cell - prefix) / base
        })
    }
    pub(crate) fn cell_at(self, x: f64, width: f64) -> Result<usize> {
        if !width.is_finite() || width <= 0.0 || !x.is_finite() || x.abs() > width * 0.5 {
            return Err("distributed particle outside x domain".into());
        }
        let cell = ((x / width + 0.5) * self.cells as f64) as usize;
        Ok(cell.min(self.cells - 1))
    }
    fn at(self, x: f64, width: f64) -> Result<usize> {
        self.owner(self.cell_at(x, width)?)
            .ok_or_else(|| "missing domain owner".into())
    }
}

// Little-endian fields, independent of the MPI implementation and host ABI.
// Bodies in each message follow serial slot order, including after compaction.
const VERSION: &[u8; 8] = b"NRSX\x01\0\0\0";

fn put(out: &mut Vec<u8>, x: u64) {
    out.extend_from_slice(&x.to_le_bytes());
}
fn take(input: &mut &[u8]) -> Result<u64> {
    let (word, tail) = input
        .split_first_chunk::<8>()
        .ok_or("truncated motion record")?;
    *input = tail;
    Ok(u64::from_le_bytes(*word))
}
fn header(s: &Simulation<'_>, ranks: usize, rank: usize, n: usize) -> Vec<u8> {
    packet_header(s.model.fingerprint, s.iteration, ranks, rank, n)
}
fn packet_header(fingerprint: u64, iteration: u64, ranks: usize, rank: usize, n: usize) -> Vec<u8> {
    let mut out = VERSION.to_vec();
    for v in [fingerprint, iteration, ranks as u64, rank as u64, n as u64] {
        put(&mut out, v);
    }
    out
}
fn write_particle(out: &mut Vec<u8>, p: &Particle) {
    for v in [p.id.0, p.kind as u64, p.offsets.len() as u64] {
        put(out, v);
    }
    for x in p.center.iter().chain(p.offsets.iter().flatten()) {
        put(out, x.to_bits());
    }
}
fn read_particle(input: &mut &[u8], p: &mut Particle) -> Result<()> {
    if take(input)? != p.id.0
        || take(input)? != p.kind as u64
        || take(input)? != p.offsets.len() as u64
    {
        return Err("wrong motion identity or site count".into());
    }
    for x in p.center.iter_mut().chain(p.offsets.iter_mut().flatten()) {
        *x = f64::from_bits(take(input)?);
        if !x.is_finite() {
            return Err("non-finite motion coordinate".into());
        }
    }
    Ok(())
}
fn seal(out: &mut Vec<u8>) {
    let hash = checksum(out);
    put(out, hash);
}

impl Simulation<'_> {
    fn merge_motion(&mut self, owners: &[Vec<usize>], packets: Vec<Vec<u8>>) -> Result<()> {
        if packets.len() != owners.len() {
            return Err("missing motion rank".into());
        }
        for (rank, (slots, bytes)) in owners.iter().zip(packets).enumerate() {
            let (body, digest) = bytes
                .split_last_chunk::<8>()
                .ok_or("missing motion checksum")?;
            if checksum(body) != u64::from_le_bytes(*digest) {
                return Err("bad motion checksum".into());
            }
            let expected = header(self, owners.len(), rank, slots.len());
            let mut input = body
                .strip_prefix(expected.as_slice())
                .ok_or("wrong motion header")?;
            for &slot in slots {
                let p = &mut self.particles[slot];
                read_particle(&mut input, p)?;
                p.validate_independent_plane(self.model)?;
                if !p.inside(self.model.size)
                    || self.model.implicit.is_none()
                        && self
                            .model
                            .sphere_radius()
                            .is_some_and(|r| !crate::sphere::inside(p, r))
                {
                    return Err("motion outside container".into());
                }
            }
            if !input.is_empty() {
                return Err("trailing motion data".into());
            }
        }
        Ok(())
    }

    pub(crate) fn motion_owners(
        &self,
        domain: Partition,
        skip: impl Fn(usize) -> bool,
    ) -> Result<Vec<Vec<usize>>> {
        let mut owners = vec![Vec::new(); domain.ranks];
        for (slot, p) in self.particles.iter().enumerate() {
            if !skip(slot) {
                // Components are in particle ID order, even when storage
                // slots change. Keep all members on the lowest ID's rank.
                let root = self.complexes.members(p.id).map_or(slot, |group| group[0]);
                owners[domain.at(self.particles[root].center[0], self.model.size[0])?].push(slot);
            }
        }
        Ok(owners)
    }

    fn local_motion(&self, slots: &[usize]) -> Vec<bool> {
        let mut local = vec![false; self.population()];
        for &slot in slots {
            local[slot] = true;
        }
        local
    }

    fn distribute_motion(
        &mut self,
        skip: &[bool],
        world: &mut dyn Exchange,
        domain: Partition,
    ) -> Result<()> {
        let owners = self.motion_owners(domain, |i| skip[i])?;
        let local = self.local_motion(&owners[world.rank()]);
        self.move_owned(skip, Some(&local))?;
        self.exchange_motion(world, &owners)
    }

    fn exchange_motion(&mut self, world: &mut dyn Exchange, owners: &[Vec<usize>]) -> Result<()> {
        let rank = world.rank();
        let mut out = header(self, owners.len(), rank, owners[rank].len());
        for &slot in &owners[rank] {
            write_particle(&mut out, &self.particles[slot]);
        }
        seal(&mut out);
        self.merge_motion(owners, world.gather(&out)?)
    }

    fn distributed_step(&mut self, world: &mut dyn Exchange, domain: Partition) -> Result<()> {
        let mut trial = self.clone();
        trial.bond_changes.clear();
        if let Some(rule) = &self.model.rules.pair {
            trial.step_pair(rule, |s, r, _| s.collect_contacts(r, false, world))?;
        } else if let Some(rule) = &self.model.assembly {
            trial.step_sites(rule, |s, r| s.collect_contacts(r, true, world))?;
        } else if let Some(rule) = &self.model.implicit {
            // Release affects subsequent gap tests. All ranks compute it,
            // but only the owner projects a capture or diffuses a body.
            let owners = self.motion_owners(domain, |_| false)?;
            let local = self.local_motion(&owners[world.rank()]);
            trial.advance_implicit(rule, |i| local[i])?;
            trial.exchange_motion(world, &owners)?;
            trial.iteration += 1;
            trial.validate_implicit(rule)?;
        } else {
            trial.step_independent(|s, skip| s.distribute_motion(skip, world, domain))?;
        }
        *self = trial;
        Ok(())
    }

    fn agree(&self, world: &mut dyn Exchange, end: u64) -> Result<()> {
        let mut message = VERSION.to_vec();
        put(&mut message, end);
        put(&mut message, checksum(self.snapshot().as_bytes()));
        let reports = world.gather(&message)?;
        if reports.len() != world.size() || reports.iter().any(|r| r != &message) {
            return Err("ranks disagree on simulation state or target".into());
        }
        Ok(())
    }

    /// Run the same model and seed or restart on every rank.
    /// Only rank zero opens the output directory. A transport error discards
    /// the uncommitted step. Callers must terminate the group on any error.
    pub fn run_distributed(
        &mut self,
        end: u64,
        dir: impl AsRef<Path>,
        world: &mut dyn Exchange,
    ) -> Result<()> {
        self.distributed_segment(end, dir.as_ref(), world, false, false)
    }

    pub(crate) fn distributed_segment(
        &mut self,
        end: u64,
        dir: &Path,
        world: &mut dyn Exchange,
        export: bool,
        rank_output: bool,
    ) -> Result<()> {
        if export {
            self.check_cpp_export()?;
        }
        if world.rank() >= world.size() || end < self.iteration || end > self.model.last_iteration()
        {
            return Err("invalid rank or target iteration".into());
        }
        let domain = Partition::new(world.size(), world.size())?;
        self.agree(world, end)?;
        if world.rank() == 0 {
            self.run_segment_by(end, dir, export, rank_output.then(|| world.size()), |s| {
                s.distributed_step(world, domain)
            })?;
        } else {
            while self.iteration < end {
                self.distributed_step(world, domain)?;
            }
        }
        self.agree(world, end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Model;

    #[test]
    fn cells_have_one_owner_and_clipped_halos() {
        assert!(Partition::new(2, 3).is_err());
        assert!(Partition::new(0, 0).is_err());
        let example = Partition::new(12, 5).unwrap();
        assert_eq!(example.owned(1), Some(3..6));
        assert_eq!(example.visible(1), Some(2..7));
        assert_eq!(example.local(1, 2), Some(0));
        assert_eq!(example.local(1, 7), None);
        assert_eq!(example.at(-6., 12.), Ok(0));
        assert_eq!(example.at(-3., 12.), Ok(1));
        assert_eq!(example.at(6., 12.), Ok(4));
        assert!(example.at(f64::NAN, 12.).is_err());
        assert!(example.at(-6.01, 12.).is_err());
        for cells in 1..30 {
            for ranks in 1..=cells {
                let p = Partition::new(cells, ranks).unwrap();
                let mut next = 0;
                for rank in 0..ranks {
                    let owned = p.owned(rank).unwrap();
                    assert_eq!(next, owned.start);
                    assert_eq!(
                        owned.len(),
                        cells / ranks + usize::from(rank < cells % ranks)
                    );
                    let visible = p.visible(rank).unwrap();
                    assert_eq!(
                        visible.len(),
                        owned.len() + usize::from(rank > 0) + usize::from(rank + 1 < ranks)
                    );
                    next = owned.end;
                    for cell in owned {
                        assert_eq!(p.owner(cell), Some(rank));
                    }
                }
                assert_eq!(next, cells);
                assert_eq!(p.owner(cells), None);
                assert_eq!(p.local(ranks, 0), None);
            }
        }
    }

    struct Recorded {
        rank: usize,
        packets: Vec<Vec<u8>>,
    }
    impl Exchange for Recorded {
        fn rank(&self) -> usize {
            self.rank
        }
        fn size(&self) -> usize {
            self.packets.len()
        }
        fn gather(&mut self, local: &[u8]) -> Result<Vec<Vec<u8>>> {
            assert_eq!(self.packets[self.rank], local);
            Ok(self.packets.clone())
        }
    }
    #[test]
    fn crossing_ranks_and_empty_parts_reproduce_serial_motion() {
        check_moves(false);
    }

    #[test]
    fn components_stay_together_across_partitions() {
        check_moves(true);
    }

    fn check_moves(linked: bool) {
        let model = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        for ranks in [1, 2, 4, 8] {
            let mut reference = Simulation::new(&model, 123).unwrap();
            if linked {
                reference
                    .load_links("tests/fixtures/rigid/pairs.links")
                    .unwrap();
                reference.particles[0].center = [-4., 0., 0.];
                reference.particles[1].center = [4., 0., 0.];
            }
            let domain = Partition::new(17, ranks).unwrap();
            let mut copies = vec![reference.clone(); ranks];
            let mut changes = 0;
            for _ in 0..30 {
                let old = reference.clone();
                reference.step().unwrap();
                let mut groups = vec![vec![]; ranks];
                for (i, (a, b)) in old.particles.iter().zip(&reference.particles).enumerate() {
                    let owner = |p: &Particle| domain.at(p.center[0], model.size[0]).unwrap();
                    let leader = match (linked, i) {
                        (true, 1) => 0,
                        (true, 4) => 2,
                        _ => i,
                    };
                    groups[owner(&old.particles[leader])].push(i);
                    changes += usize::from(owner(a) != owner(b));
                }
                let mut packets = vec![];
                for (rank, slots) in groups.iter().enumerate() {
                    let mut data = header(&old, ranks, rank, slots.len());
                    for &i in slots {
                        write_particle(&mut data, &reference.particles[i]);
                    }
                    seal(&mut data);
                    packets.push(data);
                }
                for (rank, copy) in copies.iter_mut().enumerate() {
                    let mut group = Recorded {
                        rank,
                        packets: packets.clone(),
                    };
                    copy.distributed_step(&mut group, domain).unwrap();
                    assert_eq!(copy.snapshot(), reference.snapshot());
                }
            }
            assert_eq!(changes == 0, ranks == 1);
        }
    }

    #[test]
    fn planar_and_spherical_surface_roles_follow_serial_decisions() {
        use std::fs;
        let dir =
            std::env::temp_dir().join(format!("nerdss-owned-surfaces-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        for (base, key, types) in [
            (
                "VALIDATE_SUITE/implicit_lipid",
                "implicit/cycle",
                ["IL", "B"],
            ),
            ("testAdd/sphere", "sphere_rod/large-cycle", ["M", "A"]),
        ] {
            for name in types {
                fs::copy(
                    format!("../sample_inputs/{base}/{name}.mol"),
                    dir.join(format!("{name}.mol")),
                )
                .unwrap();
            }
            let input = dir.join("control.inp");
            fs::copy(format!("tests/fixtures/{key}.inp"), &input).unwrap();
            let m = Model::load(input).unwrap();
            let mut serial =
                Simulation::with_coordinates(&m, 123, format!("tests/fixtures/{key}.txt")).unwrap();
            assert!(m.implicit.is_some());
            super::local::tests::verify_surface(serial.clone());
            let ranks = 4;
            let domain = Partition::new(ranks, ranks).unwrap();
            let mut copies = vec![serial.clone(); ranks];
            let mut released = false;
            while serial.iteration < m.last_iteration() {
                let old = serial.clone();
                let owner = domain.at(old.particles[0].center[0], m.size[0]).unwrap();
                serial.step().unwrap();
                released |= old.surface_bound() > serial.surface_bound();
                let packets: Vec<_> = (0..ranks)
                    .map(|rank| {
                        let mut bytes = header(&old, ranks, rank, usize::from(rank == owner));
                        if rank == owner {
                            write_particle(&mut bytes, &serial.particles[0]);
                        }
                        seal(&mut bytes);
                        bytes
                    })
                    .collect();
                for (rank, copy) in copies.iter_mut().enumerate() {
                    let mut team = Recorded {
                        rank,
                        packets: packets.clone(),
                    };
                    copy.distributed_step(&mut team, domain).unwrap();
                    assert_eq!(copy.snapshot(), serial.snapshot());
                }
            }
            assert!(released && serial.association_count() > 1, "{key}");
        }
        fs::remove_dir_all(dir).unwrap();
    }

    struct Damage(usize);
    impl Exchange for Damage {
        fn rank(&self) -> usize {
            0
        }
        fn size(&self) -> usize {
            1
        }
        fn gather(&mut self, local: &[u8]) -> Result<Vec<Vec<u8>>> {
            let mut data = local[..local.len() - 8].to_vec();
            match self.0 {
                0 => return Ok(vec![]),
                1 => return Ok(vec![local.to_vec(), local.to_vec()]),
                2 => return Ok(vec![local[..local.len() - 1].to_vec()]),
                3 => data.push(0),
                4 => data.truncate(data.len() - 1),
                5 => data[72..80].copy_from_slice(&f64::NAN.to_le_bytes()),
                6 => data[72..80].copy_from_slice(&1e30f64.to_le_bytes()),
                7 => data.clear(),
                n => data[(n - 8) * 8] ^= 1,
            }
            seal(&mut data);
            Ok(vec![data])
        }
    }
    #[test]
    fn failures_leave_rng_and_coordinates_unchanged() {
        let model = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        let old = sim.snapshot();
        for case in 0..=16 {
            let err = sim.distributed_step(&mut Damage(case), Partition::new(1, 1).unwrap());
            assert!(err.is_err(), "corruption {case} accepted");
            assert_eq!(sim.snapshot(), old);
        }
    }
    #[test]
    fn mismatched_start_is_rejected_before_output() {
        let mut model =
            Model::load("../sample_inputs/VALIDATE_SUITE/hexamer/parms_phex.inp").unwrap();
        model.templates[0].copies = 2;
        model.templates[0].groups[0].0 = 2;
        let mut sim = Simulation::new(&model, 123).unwrap();
        assert!(sim
            .run_distributed(1, ".", &mut Damage(0))
            .unwrap_err()
            .contains("ranks disagree"));
    }
}
