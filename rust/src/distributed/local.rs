//! Local motion or contact searches without persistent particle replicas.
use super::contacts::routed;
use super::{packet_header, put, read_particle, seal, take, write_particle, Exchange, Partition};
use crate::{checksum, input::Vec3, simulation::Particle, Model, ParticleId, Result, Simulation};
use std::path::Path;

mod decisions;
mod population;
mod resident;

pub(crate) struct WorkerOptions {
    pub export: bool,
    pub rank_output: bool,
    pub resident: bool,
}

fn work_header(m: &Model, step: u64, domain: Partition, rank: usize, n: usize) -> Vec<u8> {
    let mut out = packet_header(m.fingerprint, step, domain.ranks, rank, n);
    out[..4].copy_from_slice(b"NRSW");
    out
}

pub(super) fn read_member(m: &Model, rows: &mut &[u8]) -> Result<Particle> {
    let mut fields = *rows;
    let id = ParticleId(take(&mut fields)?);
    let kind = usize::try_from(take(&mut fields)?).map_err(|_| "invalid work type")?;
    let t = m.templates.get(kind).ok_or("unknown work type")?;
    let mut p = Particle {
        id,
        kind,
        center: [0.; 3],
        offsets: vec![[0.; 3]; t.sites.len()],
        states: Vec::new(),
    };
    read_particle(rows, &mut p)?;

    Ok(p)
}

fn read_motion(rows: &mut &[u8]) -> Result<(Vec3, Vec3)> {
    let mut vector = || -> Result<Vec3> {
        let mut v = [0.; 3];
        for x in &mut v {
            *x = f64::from_bits(take(rows)?);
            if !x.is_finite() {
                return Err("invalid work displacement".into());
            }
        }
        Ok(v)
    };
    let delta = vector()?;
    let angles = vector()?;

    Ok((delta, angles))
}

fn surface_transform(
    m: &Model,
    domain: Partition,
    rank: usize,
    count: usize,
    mut rows: &[u8],
    result: &mut Vec<u8>,
) -> Result<()> {
    let plane = m.implicit.as_ref().ok_or("expected implicit surface")?;
    let mut last = None;
    for _ in 0..count {
        let mut p = read_member(m, &mut rows)?;
        if p.kind != 1
            || last.is_some_and(|id| p.id <= id)
            || domain.at(p.center[0], m.size[0])? != rank
        {
            return Err("invalid surface member or owner".into());
        }
        last = Some(p.id);
        let flags = take(&mut rows)?;
        let bound = flags & 1 != 0;
        let carrier = flags & 2 != 0;
        let (delta, angles) = read_motion(&mut rows)?;
        if flags > 3
            || carrier && !m.single_fixed_rod()
            || bound && (delta[2] != 0. || angles != [0.; 3])
            || carrier && angles != [0.; 3]
        {
            return Err("invalid surface motion".into());
        }
        crate::implicit::Motion {
            bound,
            carrier,
            delta,
            angles,
        }
        .apply(m, plane, &mut p)?;
        write_particle(result, &p);
    }
    if !rows.is_empty() {
        return Err("trailing surface work".into());
    }
    Ok(())
}

fn transform(m: &Model, step: u64, domain: Partition, rank: usize, data: &[u8]) -> Result<Vec<u8>> {
    let (body, hash) = data
        .split_last_chunk::<8>()
        .ok_or("missing work checksum")?;
    if checksum(body) != u64::from_le_bytes(*hash) {
        return Err("bad work checksum".into());
    }
    let grouped = body.starts_with(b"NRSG");
    let mut head = work_header(m, step, domain, rank, 0);
    if m.implicit.is_some() {
        head[..4].copy_from_slice(b"NRSP");
    } else if grouped {
        head[..4].copy_from_slice(b"NRSG");
    }
    let mut rows = body
        .strip_prefix(&head[..head.len() - 8])
        .ok_or("wrong work header")?;
    let count = usize::try_from(take(&mut rows)?).map_err(|_| "invalid work count")?;
    // Each member has three identifiers and a center at minimum.
    if count > rows.len() / if grouped { 48 } else { 96 } {
        return Err("truncated work records".into());
    }
    let mut result = packet_header(m.fingerprint, step, domain.ranks, rank, count);
    if m.implicit.is_some() {
        surface_transform(m, domain, rank, count, rows, &mut result)?;
        seal(&mut result);
        return Ok(result);
    }
    // Ungrouped packets carry independent motions in owner order.
    // Decode first, then transform disjoint slices and encode in that
    // same order. Grouped packets still carry variable-length records.
    if !grouped && m.workers.is_some() {
        let mut motions = crate::simulation::Motions::new(m, count);
        let mut poses = Vec::with_capacity(count);
        for slot in 0..count {
            let mut p = read_member(m, &mut rows)?;
            if domain.at(p.center[0], m.size[0])? != rank {
                return Err("misrouted work".into());
            }
            motions.push(slot, &mut p, read_motion(&mut rows)?)?;
            poses.push(p);
        }
        if !rows.is_empty() {
            return Err("trailing work records".into());
        }
        motions.finish(&mut poses)?;
        for p in poses {
            write_particle(&mut result, &p);
        }
        seal(&mut result);
        return Ok(result);
    }
    let mut remaining = count;
    let mut seen = std::collections::HashSet::new();
    while remaining > 0 {
        let len = if grouped {
            usize::try_from(take(&mut rows)?).map_err(|_| "invalid group length")?
        } else {
            1
        };
        if len == 0 || len > remaining {
            return Err("invalid work group size".into());
        }
        remaining -= len;
        let mut p = read_member(m, &mut rows)?;
        if domain.at(p.center[0], m.size[0])? != rank {
            return Err("misrouted work".into());
        }
        if grouped && !seen.insert(p.id) {
            return Err("duplicate work member".into());
        }
        if len == 1 {
            p.apply_bulk(m, read_motion(&mut rows)?)?;
            write_particle(&mut result, &p);
        } else {
            let mut group = vec![p];
            for i in 1..len {
                let p = read_member(m, &mut rows)?;
                if p.id <= group[i - 1].id || !seen.insert(p.id) {
                    return Err("unordered or duplicate work member".into());
                }
                group.push(p);
            }
            let indices: Vec<_> = (0..len).collect();
            let body = crate::rigid::component(m, &group, &indices)?;
            let (delta, angles) = read_motion(&mut rows)?;
            crate::rigid::move_component(m, &mut group, &indices, body.center, delta, angles)?;
            for p in &group {
                write_particle(&mut result, p);
            }
        }
    }
    if !rows.is_empty() {
        return Err("trailing work records".into());
    }
    seal(&mut result);
    Ok(result)
}

pub(super) fn route_work(
    m: &Model,
    step: u64,
    domain: Partition,
    team: &mut dyn Exchange,
    requests: Vec<Vec<u8>>,
) -> Result<Vec<Vec<u8>>> {
    let incoming = team.scatter_work(requests)?;
    let worker = crate::phases::measure("worker_search");
    let reply = if m.rules.pair.is_some() || m.assembly.is_some() {
        routed::search(m, step, domain, team.rank(), &incoming)?
    } else {
        transform(m, step, domain, team.rank(), &incoming)?
    };
    drop(incoming);
    drop(worker);
    let results = team.collect_work(reply)?;
    let expected = if team.rank() == 0 { domain.ranks } else { 0 };
    if results.len() != expected {
        return Err("unexpected work reply count".into());
    }
    Ok(results)
}

impl Simulation<'_> {
    fn requests(&mut self, domain: Partition, owners: &mut [Vec<usize>]) -> Result<Vec<Vec<u8>>> {
        let grouped = !self.complexes.groups.is_empty();
        let mut targets = Vec::with_capacity(self.complexes.groups.len());
        let mut counts: Vec<_> = owners.iter().map(Vec::len).collect();
        for group in &self.complexes.groups {
            let owner = domain.at(self.particles[group[0]].center[0], self.model.size[0])?;
            counts[owner] += group.len();
            targets.push(owner);
        }
        let mut dest = vec![None; self.population()];
        let mut tasks = Vec::with_capacity(domain.ranks);
        for (rank, slots) in owners.iter().enumerate() {
            tasks.push(work_header(
                self.model,
                self.iteration,
                domain,
                rank,
                counts[rank],
            ));
            if grouped {
                tasks[rank][..4].copy_from_slice(b"NRSG");
            }
            for &slot in slots {
                dest[slot] = Some(rank);
            }
        }
        // Sample in serial slot order, even when consecutive bodies have
        // different owners. Skipped bodies consume no motion draws.
        for (p, rank) in self.particles.iter().zip(dest) {
            let Some(rank) = rank else { continue };
            let t = &self.model.templates[p.kind];
            let task = &mut tasks[rank];
            if grouped {
                put(task, 1);
            }
            write_particle(task, p);
            for d in [t.d, t.dr] {
                for x in self.rng.displacement(d, self.model.dt) {
                    put(task, x.to_bits());
                }
            }
        }
        // Serial order is all free particles followed by whole components.
        // Reply order follows this per-rank list, including any slot reuse.
        for (group, rank) in self.complexes.groups.iter().zip(targets) {
            let task = &mut tasks[rank];
            put(task, group.len() as u64);
            owners[rank].extend_from_slice(group);
            for &slot in group {
                write_particle(task, &self.particles[slot]);
            }
            let body = crate::rigid::component(self.model, &self.particles, group)?;
            for d in [body.d, body.dr] {
                for x in self.rng.displacement(d, self.model.dt) {
                    put(task, x.to_bits());
                }
            }
        }
        for task in &mut tasks {
            seal(task);
        }
        Ok(tasks)
    }

    // Events and the shared carrier update in serial order. A newly
    // captured or just released body receives no independent motion.
    fn dispatch_surface(&mut self, team: &mut dyn Exchange, domain: Partition) -> Result<()> {
        let model = self.model;
        let plane = model.implicit.as_ref().ok_or("missing surface")?;
        let mut trial = self.clone();
        trial.bond_changes.clear();
        let mut owners = vec![Vec::new(); domain.ranks];
        let mut tasks: Vec<_> = (0..domain.ranks)
            .map(|r| {
                let mut bytes = work_header(model, self.iteration, domain, r, 0);
                bytes[..4].copy_from_slice(b"NRSP");
                bytes
            })
            .collect();
        let count_offset = tasks[0].len() - 8;
        trial.advance_implicit_by(
            plane,
            |_| true,
            |slot, p, motion| {
                let rank = domain.at(p.center[0], model.size[0])?;
                owners[rank].push(slot);
                let task = &mut tasks[rank];
                write_particle(task, p);
                put(
                    task,
                    u64::from(motion.bound) | (u64::from(motion.carrier) << 1),
                );
                for x in motion.delta.into_iter().chain(motion.angles) {
                    put(task, x.to_bits());
                }
                Ok(())
            },
        )?;
        for (task, slots) in tasks.iter_mut().zip(&owners) {
            task[count_offset..count_offset + 8]
                .copy_from_slice(&(slots.len() as u64).to_le_bytes());
            seal(task);
        }
        let results = route_work(model, self.iteration, domain, team, tasks)?;
        trial.merge_motion(&owners, results)?;
        trial.iteration += 1;
        trial.validate_implicit(plane)?;
        *self = trial;
        Ok(())
    }

    fn dispatch_step(&mut self, team: &mut dyn Exchange, domain: Partition) -> Result<()> {
        let mut trial = self.clone();
        trial.bond_changes.clear();
        trial.step_independent(|s, skip| {
            let mut owners = s.motion_owners(domain, |slot| {
                skip[slot] || s.complexes.linked(s.particles[slot].id)
            })?;
            let requests = s.requests(domain, &mut owners)?;
            let results = route_work(s.model, s.iteration, domain, team, requests)?;
            s.merge_motion(&owners, results)
        })?;
        *self = trial;
        Ok(())
    }

    fn dispatch_search(&mut self, team: &mut dyn Exchange, domain: Partition) -> Result<()> {
        let mut searched = false;
        let mut search = |s: &Self, cutoff: f64, occupied: Option<&[bool]>| {
            searched = true;
            s.routed_contacts(cutoff, domain, team, occupied)
        };
        let mut trial = self.clone();
        if let Some(pair) = &self.model.rules.pair {
            trial.step_pair(pair, |s, r, busy| search(s, r, Some(busy)))?;
        } else {
            trial.step_sites(
                self.model.assembly.as_ref().ok_or("missing assembly")?,
                |s, r| search(s, r, None),
            )?;
        }
        if !searched {
            let step = trial.iteration;
            let idle = routed::idle(self.model, step, domain);
            if route_work(self.model, step, domain, team, idle)?
                .iter()
                .any(|v| !v.is_empty())
            {
                return Err("unexpected idle contact reply".into());
            }
        }
        *self = trial;
        Ok(())
    }

    /// Only the writer loads a population. Workers check the model and
    /// receive the validated starting iteration before accepting any tasks.
    pub(crate) fn run_local_workers(
        m: &Model,
        initial: Option<Self>,
        end: u64,
        dir: &Path,
        team: &mut dyn Exchange,
        options: WorkerOptions,
    ) -> Result<usize> {
        let WorkerOptions {
            export,
            rank_output,
            resident,
        } = options;
        let contacts = m.rules.pair.is_some() || m.assembly.is_some();
        if team.rank() >= team.size()
            || (team.rank() == 0) != initial.is_some()
            || end > m.last_iteration()
        {
            return Err("invalid rank or target iteration".into());
        }
        let domain = Partition::new(team.size(), team.size())?;
        let mode = std::env::var("NERDSS_MPI_CONTACTS");
        let contests = mode.as_deref() == Ok("4");
        let competing = contests || matches!(mode.as_deref(), Ok("2" | "3"));
        let edits = (contests || mode.as_deref() == Ok("3"))
            && m.rules.pair.as_ref().is_some_and(|r| r.population.active());
        let delegate =
            m.rules.pair.is_some() && team.size() > 1 && (competing || mode.as_deref() == Ok("1"));
        let mut request = b"NRSI\x01".to_vec();
        if delegate {
            request[4] = if contests {
                8
            } else if edits {
                7
            } else if competing {
                6
            } else {
                5
            };
        }
        put(&mut request, m.fingerprint);
        put(&mut request, end);
        let prefix = request.len();
        if let Some(sim) = &initial {
            if export {
                sim.check_cpp_export()?;
            }
            if sim.iteration > end || sim.model.fingerprint != m.fingerprint {
                return Err("invalid initial state or target iteration".into());
            }
            put(&mut request, sim.iteration);
        }
        let reports = team.gather(&request)?;
        let header = &request[..prefix];
        if reports.len() != domain.ranks || reports[1..].iter().any(|v| v != header) {
            return Err("ranks disagree on worker model or target".into());
        }
        let mut payload = reports[0]
            .strip_prefix(header)
            .ok_or("writer model or target differs")?;
        let start = take(&mut payload)?;
        if !payload.is_empty()
            || start > end
            || initial.as_ref().is_some_and(|s| s.iteration != start)
        {
            return Err("invalid worker start".into());
        }
        let population = if resident {
            resident::run(m, initial, start..end, dir, team, export, rank_output)?
        } else if let Some(mut sim) = initial {
            sim.run_segment_by(end, dir, export, rank_output.then_some(domain.ranks), |s| {
                if delegate {
                    decisions::dispatch(s, team, domain, competing, edits, contests)
                } else if contacts {
                    s.dispatch_search(team, domain)
                } else if m.implicit.is_some() {
                    s.dispatch_surface(team, domain)
                } else {
                    s.dispatch_step(team, domain)
                }
            })?;
            sim.population()
        } else {
            for step in start..end {
                if delegate && edits {
                    population::serve(m, step + 1, team)?;
                }
                route_work(m, step + u64::from(contacts), domain, team, Vec::new())?;
                if delegate {
                    decisions::serve(m, step + 1, team)?;
                    if contests {
                        decisions::contests::serve(m, step + 1, team)?;
                    }
                }
            }
            0
        };
        let done = end.to_le_bytes();
        let reports = team.gather(&done)?;
        if reports.len() != domain.ranks || reports.iter().any(|r| r != &done) {
            return Err("worker completion mismatch".into());
        }
        Ok(population)
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    struct Loopback<'a> {
        model: &'a Model,
        step: u64,
        replies: Option<Vec<Vec<u8>>>,
        damage: bool,
    }
    impl Exchange for Loopback<'_> {
        fn rank(&self) -> usize {
            0
        }
        fn size(&self) -> usize {
            8
        }
        fn gather(&mut self, _: &[u8]) -> Result<Vec<Vec<u8>>> {
            panic!("unexpected global gather")
        }
        fn route(&mut self, mut out: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>> {
            let domain = Partition::new(8, 8)?;
            if let Some(mut replies) = self.replies.take() {
                assert!(out[1..].iter().all(Vec::is_empty));
                assert_eq!(out[0], replies[0]);
                if self.damage {
                    replies[7].pop();
                }
                self.step += 1;
                return Ok(replies);
            }
            self.replies = Some(
                out.iter()
                    .enumerate()
                    .map(|(rank, data)| {
                        if self.model.rules.pair.is_some() || self.model.assembly.is_some() {
                            routed::search(self.model, self.step + 1, domain, rank, data)
                        } else {
                            transform(self.model, self.step, domain, rank, data)
                        }
                    })
                    .collect::<Result<_>>()?,
            );
            out[1..].iter_mut().for_each(Vec::clear);
            Ok(out)
        }
    }

    #[test]
    fn routed_motion_matches_serial_and_rolls_back_on_failure() {
        let m = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let mut serial = Simulation::new(&m, 123).unwrap();
        let mut sim = serial.clone();
        let mut team = Loopback {
            model: &m,
            step: 0,
            replies: None,
            damage: false,
        };
        let d = Partition::new(8, 8).unwrap();
        for _ in 0..20 {
            serial.step().unwrap();
            sim.dispatch_step(&mut team, d).unwrap();
            assert_eq!(sim.snapshot(), serial.snapshot());
        }
        team.damage = true;
        assert!(sim.dispatch_step(&mut team, d).is_err());
        assert_eq!(sim.snapshot(), serial.snapshot());
    }

    #[test]
    fn local_groups_cross_slabs_and_preserve_serial_member_order() {
        let m = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let d = Partition::new(8, 8).unwrap();
        for file in ["pairs", "ring"] {
            let mut serial =
                Simulation::with_coordinates(&m, 123, "tests/fixtures/rigid/crossing.txt").unwrap();
            serial
                .load_links(format!("tests/fixtures/rigid/{file}.links"))
                .unwrap();
            let mut sim = serial.clone();
            let mut team = Loopback {
                model: &m,
                step: 0,
                replies: None,
                damage: false,
            };
            let mut moved = false;
            for _ in 0..40 {
                let slab = |s: &Simulation<'_>| d.at(s.particles[0].center[0], m.size[0]).unwrap();
                let old = slab(&serial);
                serial.step().unwrap();
                moved |= old != slab(&serial);
                sim.dispatch_step(&mut team, d).unwrap();
                assert_eq!(sim.snapshot(), serial.snapshot());
            }
            assert!(moved);
            team.damage = true;
            assert!(sim.dispatch_step(&mut team, d).is_err());
            assert_eq!(sim.snapshot(), serial.snapshot());
        }
    }

    pub(in crate::distributed) fn verify_surface(mut serial: Simulation<'_>) {
        let d = Partition::new(8, 8).unwrap();
        let mut sim = serial.clone();
        let mut team = Loopback {
            model: sim.model,
            step: 0,
            replies: None,
            damage: false,
        };
        let rank = d.at(sim.particles[0].center[0], sim.model.size[0]).unwrap();
        let mut packet = work_header(sim.model, 0, d, rank, 1);
        packet[..4].copy_from_slice(b"NRSP");
        write_particle(&mut packet, &sim.particles[0]);
        let draw = packet.len();
        packet.extend_from_slice(&[0; 56]);
        let check = |mut packet: Vec<u8>| {
            seal(&mut packet);
            transform(sim.model, 0, d, rank, &packet)
        };
        assert!(check(packet.clone()).is_ok());
        for (offset, value) in [
            (0, 4u64),
            (8, f64::NAN.to_bits()),
            (24, 1f64.to_bits()),
            (48, 2f64.to_bits()),
        ] {
            let mut bad = packet.clone();
            bad[draw] = 1;
            bad[draw + offset..draw + offset + 8].copy_from_slice(&value.to_le_bytes());
            assert!(check(bad).is_err());
        }
        while serial.iteration < serial.model.last_iteration() {
            let mut broken = Loopback {
                model: sim.model,
                step: sim.iteration,
                replies: None,
                damage: true,
            };
            assert!(sim.dispatch_surface(&mut broken, d).is_err());
            assert_eq!(sim.snapshot(), serial.snapshot());
            serial.step().unwrap();
            sim.dispatch_surface(&mut team, d).unwrap();
            assert_eq!(sim.snapshot(), serial.snapshot());
        }
    }

    #[test]
    fn validate_component_lengths_members_and_ownership() {
        let m = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let mut s = Simulation::new(&m, 123).unwrap();
        s.load_links("tests/fixtures/rigid/pairs.links").unwrap();
        s.particles[0].center[0] = -4.;
        for p in &mut s.particles[1..] {
            p.center[0] = 4.;
        }
        let d = Partition::new(2, 2).unwrap();
        let mut owners = vec![vec![], vec![3]];
        let tasks = s.requests(d, &mut owners).unwrap();
        assert_eq!(owners, [vec![0, 1], vec![3, 2, 4]]);
        let task = &tasks[0];
        assert!(transform(&m, 0, d, 0, task).is_ok());
        let start = work_header(&m, 0, d, 0, 0).len();
        let first = start + 8;
        let second = first + 48 + 24 * s.particles[0].offsets.len();
        for (offset, bits) in [
            (start, 0),
            (start, 3),
            (start, u64::MAX),
            (first + 24, 4f64.to_bits()),
            (first, 2),
            (second, 0),
            (task.len() - 16, f64::NAN.to_bits()),
        ] {
            let mut data = task[..task.len() - 8].to_vec();
            data[offset..offset + 8].copy_from_slice(&bits.to_le_bytes());
            seal(&mut data);
            assert!(transform(&m, 0, d, 0, &data).is_err());
        }
    }

    #[test]
    fn contact_workers_match_serial_and_roll_back_on_bad_replies() {
        for file in [
            "tests/fixtures/pair/short.inp",
            "../sample_inputs/VALIDATE_SUITE/hexamer/parms_phex.inp",
        ] {
            let mut m = Model::load(file).unwrap();
            if m.assembly.is_some() {
                m.templates[0].copies = 6;
                m.templates[0].groups[0].0 = 6;
            }
            let mut serial = if m.rules.pair.is_some() {
                Simulation::with_coordinates(&m, 123, "tests/fixtures/pair/contact.txt").unwrap()
            } else {
                Simulation::new(&m, 123).unwrap()
            };
            let mut s = serial.clone();
            let domain = Partition::new(8, 8).unwrap();
            let mut team = Loopback {
                model: &m,
                step: 0,
                replies: None,
                damage: false,
            };
            for _ in 0..8 {
                serial.step().unwrap();
                s.dispatch_search(&mut team, domain).unwrap();
                assert_eq!(s.snapshot(), serial.snapshot());
            }
            team.damage = true;
            assert!(s.dispatch_search(&mut team, domain).is_err());
            assert_eq!(s.snapshot(), serial.snapshot());
        }
    }

    #[test]
    fn validate_work_identity_count_target_and_displacements() {
        let m = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let mut sim = Simulation::new(&m, 123).unwrap();
        let d = Partition::new(2, 2).unwrap();
        let mut owners = sim.motion_owners(d, |_| false).unwrap();
        let rank = usize::from(owners[0].is_empty());
        let tasks = sim.requests(d, &mut owners).unwrap();
        let task = &tasks[rank];
        let apply = |data: &[u8]| transform(&m, 0, d, rank, data);
        assert!(apply(task).is_ok());
        assert!(apply(&task[..task.len() - 1]).is_err());
        assert!(transform(&m, 1, d, rank, task).is_err());
        assert!(transform(&m, 0, d, 1 - rank, task).is_err());
        let head = work_header(&m, 0, d, rank, 0).len();
        for (offset, bits) in [
            (head - 8, u64::MAX),
            (head + 8, u64::MAX),
            (head + 24, if rank == 0 { 1f64 } else { -1f64 }.to_bits()),
            (task.len() - 16, f64::NAN.to_bits()),
        ] {
            let mut bytes = task[..task.len() - 8].to_vec();
            bytes[offset..offset + 8].copy_from_slice(&bits.to_le_bytes());
            seal(&mut bytes);
            assert!(apply(&bytes).is_err());
        }
    }
}
