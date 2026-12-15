//! Ordered serial placement. The grid is updated after every relocation,
//! so subsequent checks see the new center in the same pass.
use crate::{
    reaction::PairRules,
    simulation::Particle,
    spatial::{cell_index, cell_width, distance},
    Result, Simulation,
};
use std::collections::{BTreeSet, HashMap};

impl Simulation<'_> {
    pub(crate) fn place_points(&mut self, rule: &PairRules, supplied: &[usize]) -> Result<()> {
        let width = cell_width(rule.max_radius);
        let mut cells = HashMap::<[i64; 3], BTreeSet<usize>>::new();
        for (i, p) in self.particles.iter().enumerate() {
            cells
                .entry(cell_index(p.center, width))
                .or_default()
                .insert(i);
        }
        // Process anchors first, then any random points relocated into
        // a collision with other mobile points. Only mobile points may move.
        let mut fixed = vec![false; self.population()];
        for &i in supplied {
            fixed[i] = true;
        }
        let mut pending = Vec::new();
        for pass in 0..=50 {
            let mut changed = false;
            let mobile = (0..self.population()).filter(|&i| !fixed[i]);
            for i in supplied.iter().copied().chain(mobile) {
                let center = self.particles[i].center;
                let [x, y, z] = cell_index(center, width);
                pending.clear();
                for a in x - 1..=x + 1 {
                    for b in y - 1..=y + 1 {
                        for c in z - 1..=z + 1 {
                            if let Some(group) = cells.get(&[a, b, c]) {
                                pending.extend(group.iter().copied());
                            }
                        }
                    }
                }
                // C++ scans ordered (i,j) pairs in storage order.
                pending.sort_unstable();
                for &j in &pending {
                    let p = &self.particles[j];
                    let Some(pair) = rule.lookup(&self.particles[i], p) else {
                        continue;
                    };
                    if i == j || distance(center, p.center) >= pair.kernel.radius() {
                        continue;
                    }
                    if fixed[j] {
                        if fixed[i] {
                            return Err("overlapping free pair in supplied coordinates".into());
                        }
                        continue;
                    }
                    if pass == 50 {
                        return Err("failed to place non-overlapping points after 50 passes".into());
                    }
                    let old = cell_index(p.center, width);
                    let mut next = Particle::create(
                        p.id,
                        p.kind,
                        &self.model.templates[p.kind],
                        self.model.size,
                        &mut self.rng,
                    )?;
                    next.states.clone_from(&p.states);
                    let new = cell_index(next.center, width);
                    if old != new {
                        cells.get_mut(&old).unwrap().remove(&j);
                        cells.entry(new).or_default().insert(j);
                    }
                    self.particles[j] = next;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        Ok(())
    }
}
