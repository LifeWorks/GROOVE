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
        let steps = if self.pairs.len() > 30 { 10 } else { 1 };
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
                attempts += 1;
            }
        }
        Ok(true)
    }
}

impl Simulation<'_> {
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
            // The reference build visits both directions before testing the
            // 30-entry threshold. class_Cluster.cpp compares an uninitialized
            // i2 when deduplicating. Native runs count each physical pair once.
            while let Some(k) = queue.pop_front() {
                for &i in &groups[k] {
                    for visit in &lists[i].pairs {
                        let Visit::Reaction(key, _, _) = *visit else {
                            continue;
                        };
                        let [a, b] = key.map(owner);
                        if a == b || (!self.model.serial_neighbors && !seen.insert(key)) {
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
                clusters.push((first, pairs));
            }
        }
        for (first, pairs) in clusters {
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
            pairs: vec![pair],
            start: BTreeMap::new(),
            shift: 0.,
        };
        let cursor = sim.rng.next;
        assert!(!sweep.run(&mut sim).unwrap());
        assert_eq!(cursor, sim.rng.next);
    }

    #[test]
    fn thirty_one_contacts_use_ten_substeps() {
        let model = Model::load("../sample_inputs/clathrin_pioneer/ap2cla/parms.inp").unwrap();
        let groups: Vec<_> = (0..9).map(|i| vec![i]).collect();
        for size in [30, 31] {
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
                pairs,
                start,
                shift: 0.,
            };
            assert!(sweep.run(&mut sim).unwrap());
            if size > 30 {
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
