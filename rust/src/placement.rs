//! Ordered serial placement. The grid is updated after every relocation,
//! so subsequent checks see the new center in the same pass.
use crate::{
    reaction::PairRules,
    simulation::Particle,
    site_rules::Assembly,
    spatial::{cell_index, cell_width, distance},
    Result, Simulation,
};
use std::collections::{BTreeSet, HashMap};

impl Simulation<'_> {
    pub(crate) fn place_points(&mut self, rule: &PairRules, supplied: &[usize]) -> Result<()> {
        self.place_ordered(supplied, rule.max_radius, |a, b| {
            rule.lookup(a, b)
                .is_some_and(|p| distance(a.center, b.center) < p.kernel.radius())
        })
    }

    pub(crate) fn place_added_points(&mut self, rule: &PairRules, old: usize) -> Result<()> {
        // Existing bound endpoints may touch at sigma or lie close to
        // another group. Preserve the entire validated parent pose.
        let first_new = self.particles[old].id;
        self.place_ordered(&(0..old).collect::<Vec<_>>(), rule.max_radius, |a, b| {
            (a.id >= first_new || b.id >= first_new)
                && rule
                    .lookup(a, b)
                    .is_some_and(|p| distance(a.center, b.center) < p.kernel.radius())
        })
    }

    // generate_coordinates.cpp checks the first rule for each source
    // site and pair of kinds against *all* destination sites, in both
    // directions. Keep the independent reactive-site check afterwards.
    pub(crate) fn place_serial_sites(&mut self, rule: &Assembly) -> Result<()> {
        let radii: Vec<_> = self
            .model
            .templates
            .iter()
            .map(|t| {
                t.sites
                    .iter()
                    .map(|s| distance([0.; 3], s.offset))
                    .fold(0., f64::max)
            })
            .collect();
        let range = |a: f64, b: f64| (a + b + 2.) as f32 as f64;
        let max = radii.iter().copied().fold(0., f64::max);
        self.place_ordered(&[], range(max, max), |a, b| {
            if distance(a.center, b.center) >= range(radii[a.kind], radii[b.kind]) {
                return false;
            }
            a.offsets.iter().enumerate().any(|(i, offset)| {
                let Some(p) = rule.products.iter().find(|p| {
                    (p.kinds == [a.kind, b.kind] && p.sites[0] == i)
                        || (p.kinds == [b.kind, a.kind] && p.sites[1] == i)
                }) else {
                    return false;
                };
                let x = std::array::from_fn(|k| a.center[k] + offset[k]);
                b.offsets.iter().any(|v| {
                    let y = std::array::from_fn(|k| b.center[k] + v[k]);
                    distance(x, y) < p.radius
                })
            })
        })
    }

    fn place_ordered(
        &mut self,
        supplied: &[usize],
        radius: f64,
        overlaps: impl Fn(&Particle, &Particle) -> bool,
    ) -> Result<()> {
        let width = cell_width(radius);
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
                    if i == j || !overlaps(&self.particles[i], p) {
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
                    let mut next = Particle::place(p.id, p.kind, self.model, &mut self.rng)?;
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
