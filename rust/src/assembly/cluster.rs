//! Connected encounter sweep for attached complexes in a box or on a sphere.
use super::{Assembly, Candidates, Key, Result, Simulation};
use crate::simulation::Particle;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

// Preserve the direction of the first visit for the sweep. Only the
// lookup key is unordered, and it includes both physical site indices.
fn first_contact(seen: &mut BTreeSet<Key>, mut key: Key) -> bool {
    key.sort_unstable();
    seen.insert(key)
}

struct Pair {
    key: Key,
    owners: [usize; 2],
    radius: f64,
    planar: bool,
}

impl Pair {
    fn overlaps(&self, sim: &Simulation<'_>) -> bool {
        // In a box both anchors share a plane. On a sphere native
        // contacts use the 3D chord. The serial comparison follows the
        // reference's xy projection for two attached partners.
        let xy = self.planar && (sim.model.sphere_radius().is_none() || sim.model.serial_neighbors);
        self.within_radius(sim, xy)
    }

    fn within_radius(&self, sim: &Simulation<'_>, xy: bool) -> bool {
        let [a, b] = self.key.map(|e| sim.position(e));
        let dz = if xy { 0. } else { a[2] - b[2] };
        (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + dz * dz < self.radius * self.radius
    }
}

struct Sweep<'a> {
    groups: &'a [Vec<usize>],
    fixed: &'a [bool],
    pairs: Vec<Pair>,
    carrier_visits: usize,
    // Each failed attempt restarts from the beginning of this substep.
    start: BTreeMap<usize, Particle>,
    shift: f64,
}

impl Sweep<'_> {
    fn redraw(&self, sim: &mut Simulation<'_>, end: usize, dt: f64) -> Result<()> {
        self.draw_groups(sim, self.pairs[..end].iter().flat_map(|p| p.owners), dt)
    }

    fn draw_groups(
        &self,
        sim: &mut Simulation<'_>,
        order: impl IntoIterator<Item = usize>,
        dt: f64,
    ) -> Result<()> {
        let mut moved = BTreeSet::new();
        for group in order {
            if self.fixed[group] || !moved.insert(group) {
                continue;
            }
            if self.groups.is_empty() {
                let p = &mut sim.particles[group];
                p.restore_pose(&self.start[&group]);
                let t = &sim.model.templates[p.kind];
                let delta = sim.rng.cluster_displacement(t.d, dt);
                let angle = sim.rng.cluster_displacement(t.dr, dt);
                p.apply_bulk(sim.model, (delta, angle))?;
                continue;
            }
            let members = &self.groups[group];
            for &i in members {
                sim.particles[i].restore_pose(&self.start[&i]);
            }
            let proposed = sim.propose_sites(members, Some((dt, self.shift)))?;
            for (&i, pose) in members.iter().zip(proposed) {
                sim.particles[i] = pose;
            }
        }
        Ok(())
    }

    // The serial substep samples all pairs first, then replaces those
    // proposals with another draw in first-encountered partner order.
    fn partner_order(&self) -> Vec<usize> {
        let mut partners = BTreeMap::<usize, Vec<usize>>::new();
        for pair in &self.pairs {
            let [a, b] = pair.owners;
            partners.entry(a).or_default().push(b);
        }
        let mut order = Vec::new();
        for k in self.pairs.iter().flat_map(|p| p.owners) {
            if let Some(others) = partners.remove(&k) {
                order.extend(others);
            }
        }
        order
    }

    // After 100 cluster redraws the reference tries each mobile body
    // separately, in first-encounter order. The sphere pair sweep always
    // measures the chord, even when the cluster used the xy projection.
    fn retry_pairs(&self, sim: &mut Simulation<'_>, dt: f64) -> Result<bool> {
        let mut committed = BTreeSet::new();
        let planar = sim.model.sphere_radius().is_none();
        let clash = |p: &Pair, s: &Simulation<'_>| p.within_radius(s, planar && p.planar);
        for k in self.pairs.iter().flat_map(|p| p.owners) {
            if self.fixed[k] || !committed.insert(k) {
                continue;
            }
            for _ in 0..10 {
                let mut order = Vec::new();
                for p in &self.pairs {
                    let [a, b] = p.owners;
                    if k != a && k != b {
                        continue;
                    }
                    let other = if k == a { b } else { a };
                    // The box fallback checks whether the partner is
                    // on the plane. The reverse visit can therefore use
                    // a different metric for a soluble adapter.
                    let xy = if sim.model.serial_neighbors && sim.model.explicit_plane() {
                        sim.anchors(&self.groups[other]) > 0
                    } else {
                        planar && p.planar
                    };
                    if !p.within_radius(sim, xy) {
                        continue;
                    }
                    if order.is_empty() {
                        order.push(k);
                    }
                    if !committed.contains(&other) {
                        order.push(other);
                    }
                }
                if order.is_empty() {
                    break;
                }
                self.draw_groups(sim, order, dt)?;
            }
        }
        Ok(!self.pairs.iter().any(|p| clash(p, sim)))
    }

    // Historical comparisons retain directed lists for partner draw order.
    // The optimized sweep already holds one entry per physical contact.
    fn contact_count(&self, sim: &Simulation<'_>) -> usize {
        if sim.model.serial_neighbors
            && !sim.model.optimized
            && (sim.model.explicit_plane() || sim.model.rod_assembly() || self.groups.is_empty())
        {
            self.pairs
                .iter()
                .map(|p| {
                    let mut key = p.key;
                    key.sort_unstable();
                    key
                })
                .collect::<BTreeSet<_>>()
                .len()
                + self.carrier_visits
        } else {
            self.pairs.len() + self.carrier_visits
        }
    }

    fn run(&mut self, sim: &mut Simulation<'_>) -> Result<bool> {
        // Virtual carrier contacts count in the serial threshold, but
        // never constitute a body to move, collide with or draw RNG for.
        let steps = if self.contact_count(sim) > 30 {
            if sim.model.sphere_radius().is_some() {
                5
            } else {
                10
            }
        } else {
            1
        };
        let dt = sim.model.dt / steps as f64;
        let partners = (steps > 1 && sim.model.serial_neighbors).then(|| self.partner_order());
        for step in 0..steps {
            if step > 0 {
                for (&i, particle) in &mut self.start {
                    *particle = sim.particles[i].clone();
                }
            }
            if steps > 1 {
                self.redraw(sim, self.pairs.len(), dt)?;
                if let Some(order) = &partners {
                    self.draw_groups(sim, order.iter().copied(), dt)?;
                }
            }
            let mut attempts = 0;
            while let Some(i) = self.pairs.iter().position(|p| p.overlaps(sim)) {
                if self.pairs[i].owners.iter().all(|&k| self.fixed[k]) {
                    return Ok(false);
                }
                self.redraw(sim, i + 1, dt)?;
                #[cfg(test)]
                if self.pairs[i].owners.iter().any(|&g| {
                    !self.fixed[g] && self.groups.get(g).is_some_and(|group| group.len() == 3)
                }) {
                    tests::TRIMER.with(|log| {
                        log.borrow_mut().push([
                            self.pairs.len(),
                            self.carrier_visits,
                            steps,
                            step,
                            i,
                        ])
                    });
                }
                attempts += 1;
                if attempts == 100 {
                    // Multi-anchor turnover commits population edits but
                    // rolls back an unresolved cluster as one unit. A pair
                    // redraw would change its RNG stream and v15/v23 replay.
                    let resolved = if sim.model.multi_anchor() {
                        !self.pairs.iter().any(|p| p.overlaps(sim))
                    } else {
                        self.retry_pairs(sim, dt)?
                    };
                    if !resolved {
                        return Ok(false);
                    }
                    break;
                }
            }
        }
        Ok(true)
    }
}

impl Simulation<'_> {
    // Free single-site reactants are singleton groups. Binding and
    // conversion consume both visits, but a surviving encounter can
    // still see a stationary partner at its new position.
    pub(crate) fn sweep_point_cluster(
        &mut self,
        before: &Self,
        lists: &[Vec<crate::Contact>],
        committed: &mut [bool],
        first: usize,
    ) -> Result<()> {
        let mut queue = VecDeque::from([first]);
        let mut visited = BTreeSet::from([first]);
        let mut seen = BTreeSet::new();
        let mut pairs = Vec::new();
        let mut start = BTreeMap::new();
        let rules = self.model.rules.pair.as_ref().expect("point contacts");
        let anchored = |i: usize| {
            let p = &self.particles[i];
            self.model.templates[p.kind].planar
                || self
                    .complexes
                    .members(p.id)
                    .is_some_and(|group| self.anchors(group) > 0)
        };
        while let Some(i) = queue.pop_front() {
            if committed[i] {
                continue;
            }
            start.insert(i, before.particles[i].clone());
            for c in &lists[i] {
                let key = [c.a, c.b];
                let [a, b] = key.map(|e| self.slot(e.particle));
                let j = if a == i { b } else { a };
                let Some(rule) = rules.lookup(&self.particles[i], &self.particles[j]) else {
                    continue;
                };
                if (!self.model.serial_neighbors || self.model.optimized)
                    && !first_contact(&mut seen, key)
                {
                    continue;
                }
                if visited.insert(j) {
                    queue.push_back(j);
                }
                pairs.push(Pair {
                    key,
                    owners: [i, j],
                    radius: rule.kernel.radius(),
                    planar: anchored(i) && anchored(j),
                });
            }
        }
        let mut sweep = Sweep {
            groups: &[],
            fixed: committed,
            pairs,
            carrier_visits: 0,
            start,
            shift: 0.,
        };
        if !sweep.run(self)? {
            // A failed redraw rejects the connected mobile proposals.
            // The point solver still checks all free contacts afterwards.
            for &i in sweep.start.keys() {
                self.particles[i].restore_pose(&before.particles[i]);
            }
        }
        for i in visited {
            committed[i] = true;
        }
        Ok(())
    }

    // Stock visits components in slot order. A contact can become occupied
    // during selection, so the sweep needs the original candidate list.
    // Previously propagated groups stay fixed while later partners retry.
    pub(super) fn sweep_plane(
        &mut self,
        before: &Self,
        rule: &Assembly,
        lists: &[Candidates],
        frozen: &[bool],
    ) -> Result<bool> {
        let mut done = frozen.to_vec();
        for i in 0..lists.len() {
            if done[i] {
                continue;
            }
            let members = self.members(i);
            let mut contacts = Vec::new();
            for &j in &members {
                done[j] = true;
                for &visit in &lists[j].pairs {
                    let Some(key) = visit.reaction() else {
                        continue;
                    };
                    let [x, y] = key.map(|e| self.slot(e.particle));
                    let other = if x == j { y } else { x };
                    if members.contains(&other) {
                        continue;
                    }
                    // A competing conversion can retire the active plane
                    // state after this list was built. The remaining
                    // partner still sweeps against its original radius.
                    let source: &Self = if self.model.state_plane() {
                        before
                    } else {
                        self
                    };
                    let product = rule.lookup(source, key).ok_or("unknown plane contact")?;
                    contacts.push(Pair {
                        key,
                        owners: [i, other],
                        radius: product.radius,
                        planar: self.anchors(&members) > 0
                            && self.anchors(&self.members(other)) > 0,
                    });
                }
            }
            let mut attempts = 0;
            // Both serial box sweeps stop after the tenth redraw. The
            // separate free-site guard still checks the completed poses.
            while attempts < 10 && contacts.iter().any(|p| p.overlaps(self)) {
                attempts += 1;
                let mut redraw = vec![i];
                for pair in &contacts {
                    let other = pair.owners[1];
                    if !done[other] && pair.overlaps(self) {
                        let owner = self.slot(self.complexes.owner(self.particles[other].id).0);
                        if !redraw.contains(&owner) {
                            redraw.push(owner);
                        }
                    }
                }
                for k in redraw {
                    let indices = self.members(k);
                    for &j in &indices {
                        self.particles[j].restore_pose(&before.particles[j]);
                    }
                    let body = crate::rigid::component(self.model, &self.particles, &indices)?;
                    // Retry code draws all six axes, even for a planar point.
                    let step = self.rng.cluster_displacement(body.d, self.model.dt);
                    let angles = self.rng.cluster_displacement(body.dr, self.model.dt);
                    crate::rigid::move_component(
                        self.model,
                        &mut self.particles,
                        &indices,
                        body.center,
                        step,
                        angles,
                    )?;
                }
            }
        }
        Ok(true)
    }

    pub(super) fn sweep_clusters(
        &mut self,
        before: &Self,
        rule: &Assembly,
        lists: &[Candidates],
        frozen: &[bool],
    ) -> Result<bool> {
        let n = self.population();
        let mut groups = vec![Vec::new(); n];
        let owner = |e: crate::Endpoint| self.slot(self.complexes.owner(e.particle).0);
        let owners: Vec<_> = self
            .particles
            .iter()
            .map(|p| self.slot(self.complexes.owner(p.id).0))
            .collect();
        for (i, &k) in owners.iter().enumerate() {
            groups[k].push(i);
        }
        let anchored: Vec<_> = groups.iter().map(|g| self.anchors(g) > 0).collect();
        let mut done = frozen.to_vec();
        let mut clusters = Vec::new();
        for &first in &owners {
            if done[first] || !anchored[first] {
                continue;
            }
            let mut queue = VecDeque::from([first]);
            let mut visited = BTreeSet::from([first]);
            let mut seen = BTreeSet::new();
            let mut pairs = Vec::new();
            let mut carrier_visits = 0;
            // Only the historical serial comparison keeps reciprocal visits.
            let unique = !self.model.serial_neighbors || self.model.optimized;
            while let Some(k) = queue.pop_front() {
                for &i in &groups[k] {
                    if self.model.serial_neighbors {
                        if lists[i].cleared {
                            continue;
                        }
                        carrier_visits += lists[i].surface_visits;
                    }
                    for visit in &lists[i].pairs {
                        let Some(key) = visit.reaction() else {
                            continue;
                        };
                        let [a, b] = key.map(owner);
                        if a == b || (unique && !first_contact(&mut seen, key)) {
                            continue;
                        }
                        let other = if k == a { b } else { a };
                        if visited.insert(other) {
                            queue.push_back(other);
                        }
                        // The conversion winner may have consumed the active
                        // state of another candidate in this connected set.
                        let source: &Self = if self.model.state_plane() {
                            before
                        } else {
                            self
                        };
                        let product = rule.lookup(source, key).ok_or("unknown cluster product")?;
                        pairs.push(Pair {
                            key,
                            owners: [k, other],
                            radius: product.radius,
                            planar: anchored[k] && anchored[other],
                        });
                    }
                }
            }
            for k in visited {
                for &i in &groups[k] {
                    done[i] = true;
                }
            }
            if !pairs.is_empty() {
                clusters.push((first, pairs, carrier_visits));
            }
        }
        // The serial driver visits bulk and surface groups in molecule order.
        // Earlier bulk moves and completed sweeps still participate in contact
        // tests but cannot be sampled again by a later surface sweep.
        let mut committed = frozen.to_vec();
        let mut cursor = 0;
        for (first, pairs, carrier_visits) in clusters {
            if self.model.serial_neighbors {
                while cursor < groups[first][0] {
                    committed[owners[cursor]] = true;
                    cursor += 1;
                }
            }
            let mut start = BTreeMap::new();
            // Only an implicit plane displaces the reflecting boundary.
            let shift = rule
                .reservoir
                .as_ref()
                .map_or(0., |r| r.shift(self, &groups[first]));
            for p in &pairs {
                for &k in &p.owners {
                    for &i in &groups[k] {
                        start
                            .entry(i)
                            .or_insert_with(|| before.particles[i].clone());
                    }
                }
            }
            let mut sweep = Sweep {
                groups: &groups,
                fixed: &committed,
                carrier_visits,
                shift,
                pairs,
                start,
            };
            if !sweep.run(self)? {
                return Ok(false);
            }
            if self.model.serial_neighbors {
                for k in sweep.pairs.iter().flat_map(|pair| pair.owners) {
                    committed[k] = true;
                }
            }
        }
        // Unconnected soluble groups follow the ordinary ordered sweep.
        // Do not give a component already in a cluster another set of draws.
        if self.model.explicit_network() && self.model.serial_neighbors {
            return self.sweep_plane(before, rule, lists, &done);
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assembly::Visit;
    use crate::{Endpoint, Model};

    fn test_dir(case: &str) -> std::path::PathBuf {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("nerdss-{case}-{}-{stamp}", std::process::id()))
    }

    thread_local! {
        pub(super) static TRIMER: std::cell::RefCell<Vec<[usize;5]>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    // C++ witnesses in the paired matrix. The last safe frame and last
    // matching RNG state differ when a stock capture violates sigma (#32).
    #[test]
    fn paired_serial_cluster_prefixes() {
        use std::fmt::Write;
        use std::fs;
        let dir = test_dir("clusters");
        fs::create_dir(&dir).unwrap();
        let data = include_str!("../../tests/fixtures/long_anchor/paired.txt");
        for (index, line) in data.lines().skip(1).enumerate() {
            let mut fields = line.split_whitespace();
            let [n, gap, rate, seed, target, xyz_end, rng_end]: [usize; 7] =
                std::array::from_fn(|_| fields.next().unwrap().parse().unwrap());
            let mut input = include_str!("../../tests/fixtures/anchor_turnover/model.inp")
                .replace(
                    "start parameters\n",
                    "start parameters\n    transitionWrite = 1\n",
                )
                .replace("nItr = 4097", &format!("nItr = {}", 11.max(target + 2)))
                .replace("clat : 1", &format!("clat : {n}"))
                .replace("onRate3Dka = 0.0001 ", "onRate3Dka = 0.00000104 ")
                .replace("onRate3Dka = 100000 ", "onRate3Dka = 13.0 ");
            if rate == 100 {
                input = input
                    .replace("onRate3Dka = 0.277 ", "onRate3Dka = 100 ")
                    .replace("onRate3Dka = 0.1385 ", "onRate3Dka = 50.0 ");
            }
            fs::write(dir.join("model.inp"), input).unwrap();
            let mut coords = String::new();
            for j in 0..n {
                let x = ((j % 2) as f64 + (j / 2 % 2) as f64 * 0.5) * gap as f64;
                let y = (j / 2 * gap) as f64 * 0.8660254;
                writeln!(
                    coords,
                    "ATOM  {:5} COM  clat {:4}    {x:8.3}{y:8.3}-493.000",
                    j + 1,
                    j + 1
                )
                .unwrap();
            }
            fs::write(dir.join("start.txt"), coords).unwrap();
            let model = Model::load_with_template_dir(
                dir.join("model.inp"),
                "../sample_inputs/clathrin_invitro_invivo/invitro",
            )
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
            let mut sim =
                Simulation::with_coordinates(&model, seed as u32, dir.join("start.txt")).unwrap();
            let out = dir.join(index.to_string());
            sim.run_to(10.max(target + 1) as u64, &out).unwrap();
            let xyz = fs::read_to_string(out.join("trajectory.xyz")).unwrap();
            let prefix: String = xyz
                .split_inclusive('\n')
                .take((8 * n + 2) * (xyz_end + 1))
                .collect();
            let rng: Vec<u8> = (1..=rng_end)
                .flat_map(|t| fs::read(out.join(format!("RESTARTS/rng_state{t}"))).unwrap())
                .collect();
            // Preserve historical prefixes and compare the entire run
            // against the independently corrected serial C++ driver.
            let all_rng: Vec<u8> = (1..=10.max(target + 1))
                .flat_map(|t| fs::read(out.join(format!("RESTARTS/rng_state{t}"))).unwrap())
                .collect();
            for bytes in [prefix.as_bytes(), &rng, xyz.as_bytes(), &all_rng] {
                assert_eq!(
                    format!("{:016x}", crate::checksum(bytes)),
                    fields.next().unwrap(),
                    "{line}"
                );
            }
            if xyz_end < rng_end {
                let rows: Vec<_> = xyz.lines().collect();
                let width = 8 * n + 2;
                let first = xyz_end * width + 2;
                assert_eq!(
                    rows[first..first + width - 2],
                    rows[first + width..first + 2 * width - 2],
                    "{line}"
                );
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    // The serial library can use different math implementations on
    // different hosts. Compare each float to the original computed state.
    // Everything else, including random words and visit order, stays exact.
    fn compare_anchor_snapshot(step: u64, digest: &str, sim: &Simulation<'_>) {
        let path = format!("tests/fixtures/long_anchor/replayed/{step}.rsdat");
        let reference = Simulation::restore(sim.model, path).unwrap();
        let expected = reference.snapshot();
        assert_eq!(
            expected.lines().next().unwrap(),
            format!("NERDSS-RS 15 {digest}")
        );
        let actual = sim.snapshot();
        if actual == expected {
            eprintln!("anchor {step} exact");
            return;
        }
        let mut measured = sim.clone();
        let mut differences = 0;
        let mut largest = 0_f64;
        let mut compare = |a: f64, b: f64| {
            let delta = (a - b).abs();
            assert!(delta <= 1e-13, "anchor {step} expected {b}, got {a}");
            if a.to_bits() != b.to_bits() {
                differences += 1;
                largest = largest.max(delta);
            }
        };
        assert_eq!(measured.particles.len(), reference.particles.len());
        for (a, b) in measured.particles.iter_mut().zip(&reference.particles) {
            assert_eq!(a.offsets.len(), b.offsets.len());
            let actual = a.center.iter_mut().chain(a.offsets.iter_mut().flatten());
            let expected = b.center.iter().chain(b.offsets.iter().flatten());
            for (v, &r) in actual.zip(expected) {
                compare(*v, r);
                *v = r;
            }
        }
        for (key, entry) in measured.sites.history.iter_mut() {
            let &(diffusion, event) = reference.sites.history.get(key).unwrap();
            compare(entry.0, diffusion);
            compare(entry.1.distance(), event.distance());
            compare(entry.1.weight(), event.weight());
            *entry = (diffusion, event);
        }
        assert!(
            measured.snapshot() == expected,
            "anchor {step} discrete state differs"
        );
        eprintln!("anchor {step} {differences} float differences, max {largest:e}");
        assert!(
            std::env::var_os("GROOVE_EXACT_REPLAY").is_none(),
            "anchor {step} expected exact Kodiak replay"
        );
    }

    #[test]
    fn long_anchor_replays() {
        // Recreate the exact input bytes used by anchor_survival.pbs.
        let input = include_str!("../../tests/fixtures/anchor_turnover/model.inp")
            .replace("nItr = 4097", "nItr = 80001")
            .replace("offRatekb = 0", "offRatekb = 1000");
        let dir = test_dir("long-anchor");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("model.inp"), input).unwrap();
        let model = Model::load_with_template_dir(
            dir.join("model.inp"),
            "../sample_inputs/clathrin_invitro_invivo/invitro",
        )
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
        // This historical exposure ended before the next checkpoint,
        // but the pre-release pose already violated the capture constraint.
        let bad = Simulation::restore(&model, "tests/fixtures/long_anchor/39771.rsdat");
        assert!(matches!(bad,Err(e) if e=="invalid attached pose"));
        for (step, digest) in [
            (37792, "fb9c29d03e0dfd3b"),
            (49258, "2f5bb31e16162f04"),
            (39269, "80ec650cffcd0c17"),
            (70465, "fe81ebf57d0c99c4"),
            (51289, "48c6b2b0f2cd98fb"),
            (65640, "05a6f476c78ce0f0"),
            (75000, "4d713d488319d248"),
            (43391, "044bdd59fe78b9eb"),
            (44650, "aed8f90f50b3513d"),
            (67266, "5b840bb617ac31fb"),
            (67267, "e70c8f526440c653"),
            (52558, "40359946ba626915"),
            (69817, "676805ecce4fdeb6"),
            (70743, "6da277e473e4ed91"),
            (71153, "3f8ece364134d600"),
            (72929, "093382323dcd2472"),
        ] {
            let path = format!("tests/fixtures/long_anchor/{step}.rsdat");
            let mut sim = Simulation::restore(&model, &path).unwrap();
            assert_eq!(sim.iteration() + 1, step);
            let released = match step {
                39269 => Some(7022),
                70465 => Some(12610),
                43391 => Some(7853),
                44650 => Some(8112),
                71153 => Some(3959),
                _ => None,
            };
            let anchors = |state: &Simulation<'_>, id| {
                state
                    .particle_surface_counts()
                    .find(|(p, _)| p.0 == id)
                    .unwrap()
                    .1
            };
            if let Some(id) = released {
                assert_eq!(anchors(&sim, id), 1);
            }
            TRIMER.with(|log| log.borrow_mut().clear());
            sim.step().unwrap();
            if let Some(id) = released {
                assert_eq!(anchors(&sim, id), 0);
            }
            if step == 37792 || step == 49258 {
                let event = if step == 37792 {
                    [26, 3, 1, 0, 11]
                } else {
                    [28, 3, 10, 9, 5]
                };
                TRIMER.with(|log| assert!(log.borrow().contains(&event)));
            }
            if let Some((event, n)) = match step {
                52558 => Some(([28, 3, 10, 1, 1], 2)),
                69817 => Some(([26, 3, 1, 0, 0], 1)),
                70743 => Some(([26, 3, 1, 0, 2], 1)),
                _ => None,
            } {
                TRIMER.with(|log| {
                    assert_eq!(log.borrow().iter().filter(|&&r| r == event).count(), n)
                });
            }
            if matches!(step, 67266 | 67267) {
                let substep = if step == 67266 { 9 } else { 0 };
                TRIMER.with(|log| {
                    assert_eq!(
                        log.borrow()
                            .iter()
                            .filter(|&&r| r == [28, 3, 10, substep, 8])
                            .count(),
                        if step == 67266 { 3 } else { 1 }
                    )
                });
            }
            let snapshot = sim.snapshot();
            if step == 72929 {
                assert_eq!(
                    anchors(&sim, 13159),
                    0,
                    "invalid first capture must be rejected"
                );
            }
            compare_anchor_snapshot(step, digest, &sim);
            let tmp = dir.join("step.rsdat");
            std::fs::write(&tmp, &snapshot).unwrap();
            let restored = Simulation::restore(&model, &tmp).unwrap();
            std::fs::remove_file(tmp).unwrap();
            assert!(snapshot == restored.snapshot());
            if step == 75000 {
                let a = Endpoint::new(270, 2);
                let b = Endpoint::new(414, 0);
                assert!(restored
                    .links()
                    .any(|edge| edge == (a, b) || edge == (b, a)));
                assert!(restored.in_cycle(a, b));
                assert!(restored.links().any(|(x, y)| !restored.in_cycle(x, y)));
            }
        }
        std::fs::remove_file(dir.join("model.inp")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn natural_turnover_during_rollback_and_double_cycle_release() {
        let dir = test_dir("dense");
        std::fs::create_dir(&dir).unwrap();
        for (seed, step, digest) in [
            (207, 9296, "NERDSS-RS 15 06e323ab8addf19d"),
            (253, 17943, "NERDSS-RS 23 b383d2cd0e188a52"),
        ] {
            // Reproduce the two natural stress inputs generated by dense.pbs.
            let mut input = include_str!("../../tests/fixtures/anchor_turnover/model.inp")
                .replace("1000,1000,1000", "450,450,1000")
                .replace("IL : 9000", "IL : 1822");
            input = if seed == 207 {
                input
                    .replace("nItr = 4097", "nItr = 30001")
                    .replace("0.0001 #M", "0.001 #M")
                    .replace("loopCoopFactor = 0.001", "loopCoopFactor = 1")
            } else {
                input
                    .replace("nItr = 4097", "nItr = 22001")
                    .replace("0.0001 #M", "0.0015 #M")
                    .replace("onRate3Dka = 3.047 ", "onRate3Dka = 304.7 ")
                    .replace("onRate3Dka = 1.5235 ", "onRate3Dka = 152.35 ")
                    .replace("offRatekb = 10", "offRatekb = 100")
            };
            let path = dir.join("model.inp");
            std::fs::write(&path, input.replace("offRatekb = 0", "offRatekb = 1000")).unwrap();
            let model = Model::load_with_template_dir(
                &path,
                "../sample_inputs/clathrin_invitro_invivo/invitro",
            )
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
            std::fs::remove_file(path).unwrap();
            let mut s =
                Simulation::restore(&model, format!("tests/fixtures/long_anchor/{step}.rsdat"))
                    .unwrap();
            let before = s.clone();
            TRIMER.with(|log| log.borrow_mut().clear());
            s.step().unwrap();
            assert_eq!(s.iteration, step);
            assert_eq!(s.next_id, before.next_id + 1);
            let snap = s.snapshot();
            assert_eq!(snap.lines().next().unwrap(), digest);
            if seed == 207 {
                TRIMER.with(|log| assert!(!log.borrow().is_empty()));
                let mut expected = before;
                expected
                    .update_population(model.assembly.as_ref().unwrap())
                    .unwrap();
                expected.iteration += 1;
                expected.rng = s.rng.clone();
                expected.sites.history.clear();
                assert!(expected.snapshot() == snap);
                assert!(s.bond_changes.is_empty());
            } else {
                let (a, b) = (Endpoint::new(3878, 2), Endpoint::new(5251, 1));
                assert!(before.in_cycle(a, b));
                assert_eq!(before.partner(a), Some(b));
                assert!(s.partner(a).is_none());
                assert_eq!(s.complex_id(a.particle), s.complex_id(b.particle));
                let rank = |state: &Simulation<'_>| {
                    let group = state.members(state.slot(a.particle));
                    let n = state
                        .links()
                        .filter(|(x, _)| {
                            state.complex_id(x.particle) == state.complex_id(a.particle)
                        })
                        .count();
                    n + 1 - group.len()
                };
                assert_eq!((rank(&before), rank(&s)), (2, 1));
                assert_eq!(s.population() + 2, before.population());
            }
            let path = dir.join("after.rsdat");
            std::fs::write(&path, snap).unwrap();
            let mut resumed = Simulation::restore(&model, &path).unwrap();
            let last = if seed == 253 { 18081 } else { step + 4 };
            while s.iteration < last {
                s.step().unwrap();
                resumed.step().unwrap();
                assert!(s.snapshot() == resumed.snapshot());
                if seed == 253 {
                    let (a, b, closed) = match s.iteration {
                        17945 => (Endpoint::new(3878, 2), Endpoint::new(5251, 1), true),
                        18077 | 18079 => (
                            Endpoint::new(2002, 2),
                            Endpoint::new(2223, 2),
                            s.iteration == 18079,
                        ),
                        _ => continue,
                    };
                    assert_eq!(s.partner(a) == Some(b), closed);
                    assert_eq!(s.complex_id(a.particle), s.complex_id(b.particle));
                    if closed {
                        assert!(s.in_cycle(a, b));
                    }
                    std::fs::write(&path, s.snapshot()).unwrap();
                    resumed = Simulation::restore(&model, &path).unwrap();
                    assert!(s.snapshot() == resumed.snapshot());
                }
            }
            std::fs::remove_file(path).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn restore_after_opening_each_ring_edge() {
        let input = include_str!("../../tests/fixtures/anchor_turnover/model.inp")
            .replace("nItr = 4097", "nItr = 80001")
            .replace("offRatekb = 0", "offRatekb = 1000");
        let dir = test_dir("ring");
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("model.inp");
        std::fs::write(&path, input).unwrap();
        let mut model = Model::load_with_template_dir(
            &path,
            "../sample_inputs/clathrin_invitro_invivo/invitro",
        )
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
        let mut state =
            Simulation::restore(&model, "tests/fixtures/long_anchor/75000.rsdat").unwrap();
        state.step().unwrap();
        let file = dir.join("open.rsdat");
        std::fs::write(&file, state.snapshot()).unwrap();
        drop(state);
        // Force exactly one release in the production path, without changing
        // the source fingerprint, geometry, ordering, or association rates.
        for product in &mut model.assembly.as_mut().unwrap().products {
            product.release = 1.;
            product.correction = 1.;
        }
        let rule = model.assembly.as_ref().unwrap();
        let closed = Simulation::restore(&model, &file).unwrap();
        let ring = [270, 3854, 6838, 344, 7829, 414];
        let mut tested = 0;
        for &(a, b) in &closed.complexes.dynamic_bonds {
            if !ring.contains(&a.particle.0) || !ring.contains(&b.particle.0) {
                continue;
            }
            assert!(closed.in_cycle(a, b));
            let mut open = closed.clone();
            let mut frozen = vec![false; open.population()];
            open.release_product(
                rule.lookup(&closed, [a, b]).unwrap(),
                &[(a, b)],
                &mut frozen,
                &mut BTreeSet::new(),
            )
            .unwrap();
            assert_eq!(open.links().count() + 1, closed.links().count());
            assert_eq!(open.complex_count(), closed.complex_count());
            let file = dir.join("open.rsdat");
            std::fs::write(&file, open.snapshot()).unwrap();
            let mut replay =
                Simulation::restore(&model, &file).unwrap_or_else(|e| panic!("{a:?} {b:?} {e}"));
            assert!(open.snapshot() == replay.snapshot());
            if !open.sites.opened.is_empty() {
                assert!(open.snapshot().starts_with("NERDSS-RS 23 "));
                let dest = dir.join("lossy-export");
                let error = open
                    .clone()
                    .run_to_with_cpp(open.iteration(), &dest)
                    .unwrap_err();
                assert!(error.contains("v23"), "{error}");
                assert!(!dest.exists());
                let mut corrupt = open.clone();
                corrupt.sites.opened.insert([a, b]);
                std::fs::write(&file, corrupt.snapshot()).unwrap();
                assert!(Simulation::restore(&model, &file).is_err());
            } else {
                assert!(open.snapshot().starts_with("NERDSS-RS 15 "));
            }
            let mut reclosed = replay.clone();
            reclosed.bind_sites(rule, [a, b], &mut frozen).unwrap();
            assert!(reclosed.in_cycle(a, b));
            assert!(reclosed.sites.opened.is_empty());
            assert!(reclosed.snapshot().starts_with("NERDSS-RS 15 "));
            assert_eq!(reclosed.links().count(), closed.links().count());
            std::fs::write(&file, reclosed.snapshot()).unwrap();
            let mut restored = Simulation::restore(&model, &file).unwrap();
            assert!(reclosed.snapshot() == restored.snapshot());
            reclosed.step().unwrap();
            restored.step().unwrap();
            assert!(reclosed.snapshot() == restored.snapshot());
            open.step().unwrap();
            replay.step().unwrap();
            assert!(open.snapshot() == replay.snapshot());
            tested += 1;
        }
        assert_eq!(tested, 6);
        // Build a second hexagon around the shared 270--3854 edge by
        // rotating four copies of existing poses 180 degrees about its
        // midpoint. Reuse unlinked IDs to preserve population bookkeeping.
        let mut double = closed.clone();
        double.sites.history.clear();
        let free: Vec<_> = double
            .particles
            .iter()
            .filter(|p| !double.complexes.linked(p.id))
            .take(4)
            .map(|p| p.id)
            .collect();
        let center = |id| closed.particles[closed.slot(crate::ParticleId(id))].center;
        for (&id, source) in free.iter().zip([6838, 344, 7829, 414]) {
            let from = closed.slot(crate::ParticleId(source));
            let slot = double.slot(id);
            let p = &mut double.particles[slot];
            p.center = center(source);
            p.offsets.clone_from(&closed.particles[from].offsets);
            for k in 0..2 {
                p.center[k] = center(270)[k] + center(3854)[k] - p.center[k];
                for v in &mut p.offsets {
                    v[k] = -v[k];
                }
            }
        }
        let edges = [
            (270, 0, free[0].0, 2),
            (free[0].0, 1, free[1].0, 2),
            (free[1].0, 1, free[2].0, 1),
            (free[2].0, 0, free[3].0, 1),
            (free[3].0, 0, 3854, 0),
        ];
        for (a, i, b, j) in edges {
            let mut pair = [Endpoint::new(a, i), Endpoint::new(b, j)];
            pair.sort();
            double.complexes = crate::complex::Complexes::build(
                &model,
                &double.particles,
                double.links().chain([(pair[0], pair[1])]),
            )
            .unwrap();
            double.remove_free_sites(pair);
        }
        let file = dir.join("open.rsdat");
        let shared = [Endpoint::new(270, 1), Endpoint::new(3854, 2)];
        let across = [Endpoint::new(344, 1), Endpoint::new(7829, 1)];
        let mut frozen = vec![false; double.population()];
        let groups = double.complex_count();
        for (key, join) in [
            (shared, false),
            (across, false),
            (across, true),
            (shared, true),
        ] {
            let [a, b] = key;
            if join {
                double.bind_sites(rule, key, &mut frozen).unwrap();
            } else {
                assert!(double.in_cycle(a, b));
                double
                    .release_product(
                        rule.lookup(&double, key).unwrap(),
                        &[(a, b)],
                        &mut frozen,
                        &mut BTreeSet::new(),
                    )
                    .unwrap();
            }
            assert_eq!(double.complex_count(), groups);
            assert_eq!(double.partner(a) == Some(b), join);
            std::fs::write(&file, double.snapshot()).unwrap();
            let restored = Simulation::restore(&model, &file).unwrap();
            assert!(restored.snapshot() == double.snapshot());
            double = restored;
        }
        assert!(double.sites.opened.is_empty());
        assert!(double.in_cycle(shared[0], shared[1]));
        assert!(double.in_cycle(across[0], across[1]));
        std::fs::remove_file(dir.join("open.rsdat")).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    fn encounter(i: usize, j: usize) -> Pair {
        Pair {
            key: [Endpoint::new(i as u64, 0), Endpoint::new(j as u64, 0)],
            owners: [i, j],
            radius: 1e-8,
            planar: false,
        }
    }

    #[test]
    fn projected_distance_and_immovable_groups() {
        let model = Model::load("../sample_inputs/clathrin_pioneer/ap2cla/parms.inp").unwrap();
        let mut sim = Simulation::new(&model, 93).unwrap();
        let mut pair = encounter(0, 1);
        sim.particles[1].center = sim.particles[0].center;
        sim.particles[1].center[2] += 5.;
        sim.particles[1].offsets = sim.particles[0].offsets.clone();
        assert!(!pair.overlaps(&sim));
        pair.planar = true;
        assert!(pair.overlaps(&sim));
        let mut sweep = Sweep {
            groups: &[vec![0], vec![1]],
            fixed: &[true, true],
            carrier_visits: 0,
            pairs: vec![pair],
            start: BTreeMap::new(),
            shift: 0.,
        };
        let cursor = sim.rng.next;
        assert!(!sweep.run(&mut sim).unwrap());
        assert_eq!(cursor, sim.rng.next);
    }

    #[test]
    fn reciprocal_contacts_keep_distinct_partner_sites() {
        let mut seen = BTreeSet::new();
        let a = Endpoint::new(8, 2);
        let b = Endpoint::new(4, 0);
        let c = Endpoint::new(4, 1);
        assert!(first_contact(&mut seen, [a, b]));
        assert!(!first_contact(&mut seen, [b, a]));
        assert!(first_contact(&mut seen, [c, a]));
        assert!(!first_contact(&mut seen, [a, c]));
        assert_eq!(seen.len(), 2);
    }

    #[test]
    fn fixed_partners_and_virtual_visits_at_trimer_threshold() {
        let load = || {
            Model::load_with_template_dir(
                "tests/fixtures/reversible/trimer-18-6975.inp",
                "../sample_inputs/clathrin_invitro_invivo/invitro",
            )
            .unwrap()
            .with_serial_neighbors()
            .unwrap()
        };
        let model = load();
        let before = Simulation::restore(
            &model,
            "tests/fixtures/reversible/trimer-18-6975-before.rsdat",
        )
        .unwrap();
        let members = before.members(0);
        assert_eq!(members.len(), 3);
        let mut fixed = vec![true; before.population()];
        for &i in &members {
            fixed[i] = false;
        }
        let rule = model.assembly.as_ref().unwrap();
        let mut lists = vec![Candidates::default(); fixed.len()];
        // Use distinct sites on the trimer and distant stationary bodies.
        // The reverse list of each reacted partner has been cleared.
        let mut count = 0;
        for &i in &members {
            for j in [1, 3, 4, 5] {
                for site in 0..3 {
                    let key = [
                        Endpoint::new(before.particles[i].id.0, site),
                        Endpoint::new(before.particles[j].id.0, site),
                    ];
                    let v = Visit::Reaction(key, 100., 1.);
                    lists[i].pairs.push(v);
                    lists[j].pairs.push(v);
                    lists[j].cleared = true;
                    count += 1;
                    if count == 28 {
                        break;
                    }
                }
                if count == 28 {
                    break;
                }
            }
            if count == 28 {
                break;
            }
        }
        for extra in 1..=4 {
            lists[0].surface_visits = extra;
            let mut sim = before.clone();
            assert!(sim.sweep_clusters(&before, rule, &lists, &fixed).unwrap());
            // Once a probability has been evaluated, the original contact
            // must still count towards the same sweep and retry threshold.
            let mut evaluated = lists.clone();
            for &slot in &members {
                for visit in &mut evaluated[slot].pairs {
                    *visit = Visit::Evaluated(visit.endpoints(), 0.);
                }
            }
            let mut replay = before.clone();
            assert!(replay
                .sweep_clusters(&before, rule, &evaluated, &fixed)
                .unwrap());
            assert_eq!(replay.snapshot(), sim.snapshot());
            assert_eq!(before.rng.next == sim.rng.next, extra <= 2);
            for (i, &immobile) in fixed.iter().enumerate() {
                assert_eq!(
                    before.particles[i].center == sim.particles[i].center,
                    immobile || extra <= 2
                );
            }
            for &k in &members {
                let distance = |s: &Simulation<'_>| {
                    crate::spatial::distance(s.particles[0].center, s.particles[k].center)
                };
                assert!((distance(&before) - distance(&sim)).abs() < 1e-9);
            }
        }
        // Reuse the same 28 physical contacts with reciprocal visits
        // present. Historical multi-arm comparisons keep both directions.
        for j in [1, 3, 4, 5] {
            lists[j].cleared = false;
            for visit in &mut lists[j].pairs {
                if let Visit::Reaction(key, _, _) = visit {
                    key.reverse();
                }
            }
        }
        let mut optimized = load();
        optimized.optimized = true;
        for profile in [&model, &optimized] {
            let mut start = before.clone();
            start.model = profile;
            let rules = profile.assembly.as_ref().unwrap();
            for extra in [2, 3] {
                lists[0].surface_visits = extra;
                let mut sim = start.clone();
                assert!(sim.sweep_clusters(&start, rules, &lists, &fixed).unwrap());
                let substeps = sim.rng.next != start.rng.next;
                println!(
                    "optimized={} reciprocal=28 carrier={extra} substeps={substeps}",
                    profile.optimized
                );
                assert_eq!(substeps, !profile.optimized || extra == 3);
                for (i, &immobile) in fixed.iter().enumerate() {
                    assert_eq!(
                        start.particles[i].center == sim.particles[i].center,
                        immobile || !substeps
                    );
                }
            }
        }
    }

    #[test]
    fn sphere_cluster_substeps_follow_the_curved_surface() {
        let mut model = Model::load("../sample_inputs/gagsphere/parms.inp").unwrap();
        model.cluster_overlap = true;
        let mut sim = Simulation::new(&model, 123).unwrap();
        for _ in 0..6 {
            sim.step().unwrap();
        }
        let attached = sim.sites.attached.iter().position(|&yes| yes).unwrap();
        let ids: Vec<_> = std::iter::once(attached)
            .chain((0..sim.population()).filter(|&i| i != attached))
            .take(9)
            .collect();
        let groups: Vec<_> = (0..sim.population()).map(|i| vec![i]).collect();
        let fixed = vec![false; sim.population()];
        let mut expected = sim.clone();
        let pairs = ids
            .iter()
            .enumerate()
            .flat_map(|(i, &a)| ids[i + 1..].iter().map(move |&b| encounter(a, b)))
            .take(31)
            .collect();
        let start = ids.iter().map(|&i| (i, sim.particles[i].clone())).collect();
        let mut sweep = Sweep {
            groups: &groups,
            fixed: &fixed,
            carrier_visits: 0,
            pairs,
            start,
            shift: 0.,
        };
        assert!(sweep.run(&mut sim).unwrap());
        let sphere = model.reservoir().unwrap().sphere(1).unwrap();
        for _ in 0..5 {
            for &i in &ids {
                if i == attached {
                    let d = expected.reservoir_diffusion(&[i], 1);
                    sphere
                        .move_bound(
                            &mut expected.particles[i],
                            d,
                            model.dt / 5.,
                            &mut expected.rng,
                        )
                        .unwrap();
                } else {
                    expected.particles[i] = expected
                        .propose_sites(&[i], Some((model.dt / 5., 0.)))
                        .unwrap()
                        .pop()
                        .unwrap();
                }
            }
        }
        assert_eq!(
            expected.particles[attached].center,
            sim.particles[attached].center
        );
        assert!(sim.valid_anchor(attached));
        assert_eq!(expected.rng.next, sim.rng.next);
    }

    #[test]
    fn cluster_pair_fallback_retries_only_uncommitted_groups() {
        let model = Model::load("../sample_inputs/clathrin_pioneer/ap2cla/parms.inp").unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        let mut expected = sim.clone();
        let mut sweep = Sweep {
            groups: &[vec![0], vec![1], vec![2]],
            fixed: &[false, false, true],
            carrier_visits: 0,
            pairs: vec![encounter(1, 0), encounter(0, 1), encounter(1, 2)],
            start: sim.particles.iter().take(3).cloned().enumerate().collect(),
            shift: 0.,
        };
        // Conflicting duplicate visits share one proposal for each mobile
        // group. A fixed neighbor never participates in the redraw.
        for i in [0, 2] {
            sim.particles[i].center = sim.particles[1].center;
            sim.particles[i].offsets = sim.particles[1].offsets.clone();
        }
        expected.particles[2] = sim.particles[2].clone();
        let dt = model.dt / 10.;
        assert!(sweep.retry_pairs(&mut sim, dt).unwrap());
        for i in [1, 0] {
            expected.particles[i] = expected
                .propose_sites(&[i], Some((dt, 0.)))
                .unwrap()
                .pop()
                .unwrap();
        }
        assert_eq!(sim.snapshot(), expected.snapshot());

        // An impossible radius reaches the actual 100-redraw threshold.
        // Only group 1 can move. Consume ten more draws before rejection.
        sweep.pairs = vec![encounter(1, 2)];
        sweep.pairs[0].radius = 1e8;
        assert!(!sweep.run(&mut sim).unwrap());
        for _ in 0..110 {
            expected.particles[1] = sweep.start[&1].clone();
            expected.particles[1] = expected
                .propose_sites(&[1], Some((model.dt, 0.)))
                .unwrap()
                .pop()
                .unwrap();
        }
        assert_eq!(sim.snapshot(), expected.snapshot());
    }

    #[test]
    fn cluster_pair_fallback_on_sphere_uses_chord() {
        let model = Model::load("../sample_inputs/gagsphere/parms.inp")
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        let mut pair = encounter(0, 1);
        pair.planar = true;
        sim.particles[1].center = sim.particles[0].center;
        sim.particles[1].center[2] += 5.;
        sim.particles[1].offsets = sim.particles[0].offsets.clone();
        assert!(pair.overlaps(&sim));
        let sweep = Sweep {
            groups: &[vec![0], vec![1]],
            fixed: &[false, false],
            carrier_visits: 0,
            pairs: vec![pair],
            start: BTreeMap::new(),
            shift: 0.,
        };
        let cursor = sim.rng.next;
        assert!(sweep.retry_pairs(&mut sim, model.dt / 5.).unwrap());
        assert_eq!(cursor, sim.rng.next);
    }

    #[test]
    fn thirty_one_contacts_use_ten_substeps() {
        let model = Model::load("../sample_inputs/clathrin_pioneer/ap2cla/parms.inp").unwrap();
        let groups: Vec<_> = (0..9).map(|i| vec![i]).collect();
        for (size, carrier_visits) in [(29, 0), (30, 0), (31, 0), (32, 0), (28, 2), (28, 3)] {
            let mut sim = Simulation::new(&model, 123).unwrap();
            let mut expected = sim.clone();
            let pairs = (0..9)
                .flat_map(|i| (i + 1..9).map(move |j| encounter(i, j)))
                .take(size)
                .collect();
            let start = sim.particles.iter().take(9).cloned().enumerate().collect();
            let mut sweep = Sweep {
                groups: &groups,
                fixed: &[false; 9],
                carrier_visits,
                pairs,
                start,
                shift: 0.,
            };
            assert!(sweep.run(&mut sim).unwrap());
            if size + carrier_visits > 30 {
                for _ in 0..10 {
                    for i in 0..9 {
                        let p = expected
                            .propose_sites(&[i], Some((model.dt / 10., 0.)))
                            .unwrap()
                            .pop()
                            .unwrap();
                        expected.particles[i] = p;
                    }
                }
            }
            assert_eq!(sim.snapshot(), expected.snapshot());
        }
    }
}
