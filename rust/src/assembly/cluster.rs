//! Connected encounter sweep for attached complexes in a reflecting box.
use super::{Assembly, Candidates, Key, Result, Simulation, Visit};
use crate::simulation::Particle;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

struct Pair {
    key: Key,
    owners: [usize; 2],
    radius: f64,
    planar: bool,
}

impl Pair {
    fn overlaps(&self, sim: &Simulation<'_>) -> bool {
        let [a, b] = self.key.map(|e| sim.position(e));
        let dz = if self.planar { 0. } else { a[2] - b[2] };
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
            let members = &self.groups[group];
            for &i in members {
                sim.particles[i] = self.start[&i].clone();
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

    fn run(&mut self, sim: &mut Simulation<'_>) -> Result<bool> {
        // Virtual carrier contacts count in the serial threshold, but
        // never constitute a body to move, collide with or draw RNG for.
        let steps = if self.pairs.len() + self.carrier_visits > 30 {
            10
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
                if attempts == 100 || self.pairs[i].owners.iter().all(|&k| self.fixed[k]) {
                    return Ok(false);
                }
                self.redraw(sim, i + 1, dt)?;
                #[cfg(test)]
                if self.pairs[i]
                    .owners
                    .iter()
                    .any(|&g| !self.fixed[g] && self.groups[g].len() == 3)
                {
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
            }
        }
        Ok(true)
    }
}

impl Simulation<'_> {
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
                    let Visit::Reaction(key, _, _) = visit else {
                        continue;
                    };
                    let [x, y] = key.map(|e| self.slot(e.particle));
                    let other = if x == j { y } else { x };
                    if members.contains(&other) {
                        continue;
                    }
                    let product = rule.lookup(self, key).ok_or("unknown plane contact")?;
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
            while contacts.iter().any(|p| p.overlaps(self)) {
                if attempts == 100 {
                    return Ok(false);
                }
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
                        self.particles[j] = before.particles[j].clone();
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
            // The reference build visits both directions before testing the
            // 30-entry threshold. class_Cluster.cpp compares an uninitialized
            // i2 when deduplicating. Native runs count each physical pair once.
            while let Some(k) = queue.pop_front() {
                for &i in &groups[k] {
                    if self.model.serial_neighbors {
                        if lists[i].cleared {
                            continue;
                        }
                        carrier_visits += lists[i].surface_visits;
                    }
                    for visit in &lists[i].pairs {
                        let Visit::Reaction(key, _, _) = *visit else {
                            continue;
                        };
                        let [a, b] = key.map(owner);
                        let mut physical = key;
                        physical.sort_unstable();
                        if a == b || (!self.model.serial_neighbors && !seen.insert(physical)) {
                            continue;
                        }
                        let other = if k == a { b } else { a };
                        if visited.insert(other) {
                            queue.push_back(other);
                        }
                        let product = rule.lookup(self, key).ok_or("unknown cluster product")?;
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
                done[k] = true;
            }
            if !pairs.is_empty() {
                clusters.push((first, pairs, carrier_visits));
            }
        }
        for (first, pairs, carrier_visits) in clusters {
            let mut start = BTreeMap::new();
            let shift = rule.reservoir.as_ref().unwrap().shift(self, &groups[first]);
            for p in &pairs {
                for &k in &p.owners {
                    for &i in &groups[k] {
                        start
                            .entry(i)
                            .or_insert_with(|| before.particles[i].clone());
                    }
                }
            }
            if !(Sweep {
                groups: &groups,
                fixed: frozen,
                carrier_visits,
                shift,
                pairs,
                start,
            })
            .run(self)?
            {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Endpoint, Model};

    thread_local! {
        pub(super) static TRIMER: std::cell::RefCell<Vec<[usize;5]>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    #[test]
    fn long_anchor_replays() {
        // Recreate the exact input bytes used by anchor_survival.pbs.
        let input = include_str!("../../tests/fixtures/anchor_turnover/model.inp")
            .replace("nItr = 4097", "nItr = 80001")
            .replace("offRatekb = 0", "offRatekb = 1000");
        let dir = std::env::temp_dir().join(format!("nerdss-long-anchor-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("model.inp"), input).unwrap();
        let model = Model::load_with_template_dir(
            dir.join("model.inp"),
            "../sample_inputs/clathrin_invitro_invivo/invitro",
        )
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
        for (step, digest) in [
            (37792, "fb9c29d03e0dfd3b"),
            (49258, "2f5bb31e16162f04"),
            (39269, "80ec650cffcd0c17"),
            (70465, "fe81ebf57d0c99c4"),
            (51289, "a6c11582f63fff63"),
            (65640, "05a6f476c78ce0f0"),
            (75000, "4d713d488319d248"),
        ] {
            let path = format!("tests/fixtures/long_anchor/{step}.rsdat");
            let mut sim = Simulation::restore(&model, &path).unwrap();
            assert_eq!(sim.iteration() + 1, step);
            let released = match step {
                39269 => Some(7022),
                70465 => Some(12610),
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
            let snapshot = sim.snapshot();
            assert_eq!(
                snapshot.lines().next().unwrap(),
                format!("NERDSS-RS 15 {digest}"),
                "step {step}"
            );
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
    fn fixed_partners_and_virtual_visits_at_trimer_threshold() {
        let model = Model::load_with_template_dir(
            "tests/fixtures/reversible/trimer-18-6975.inp",
            "../sample_inputs/clathrin_invitro_invivo/invitro",
        )
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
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
