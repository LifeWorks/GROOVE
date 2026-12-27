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

type Cells = HashMap<[i64; 3], BTreeSet<usize>>;

impl crate::Model {
    // Search bins contain centers. The final exclusion still tests sites.
    pub(crate) fn point_search_width(&self, radius: f64) -> f64 {
        let lever = self
            .templates
            .iter()
            .map(|t| t.sites[0].offset[0].abs())
            .fold(0., f64::max);
        radius + 2. * lever
    }
}

impl Simulation<'_> {
    pub(crate) fn place_points(&mut self, rule: &PairRules, supplied: &[usize]) -> Result<()> {
        self.place_ordered(
            supplied,
            self.model.point_search_width(rule.max_radius),
            None,
            |a, b, fixed| {
                rule.lookup(a, b).is_some_and(|p| {
                    let separation = distance(a.contact_position(), b.contact_position());
                    if fixed {
                        p.kernel.overlaps(separation)
                    } else {
                        // Keep the serial relocation sequence for sampled points.
                        separation < p.kernel.radius()
                    }
                })
            },
        )
    }

    pub(crate) fn place_added_points(&mut self, rule: &PairRules, old: usize) -> Result<()> {
        // Existing bound endpoints may touch at sigma or lie close to
        // another group. Preserve the entire validated parent pose.
        let first_new = self.particles[old].id;
        self.place_ordered(
            &(0..old).collect::<Vec<_>>(),
            self.model.point_search_width(rule.max_radius),
            None,
            |a, b, _| {
                (a.id >= first_new || b.id >= first_new)
                    && rule.lookup(a, b).is_some_and(|p| {
                        distance(a.contact_position(), b.contact_position()) < p.kernel.radius()
                    })
            },
        )
    }

    // generate_coordinates.cpp checks the first rule for each source
    // site and pair of kinds against *all* destination sites, in both
    // directions. Keep the independent reactive-site check afterwards.
    pub(crate) fn place_serial_sites(&mut self, rule: &Assembly, supplied: &[usize]) -> Result<()> {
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
        let max = radii.iter().copied().fold(0., f64::max);
        let surface = self.sites.carrier.is_some().then_some(rule);
        if self.model.optimized {
            // The maximum only bounds the cell scan. A reaction excludes
            // its own pair of sites in the declared source states.
            return self.place_ordered(supplied, 2. * max + rule.radius, surface, |a, b, _| {
                rule.products.iter().any(|p| {
                    let overlaps = |a: &Particle, b: &Particle| {
                        if [a.kind, b.kind] != p.kinds {
                            return false;
                        }
                        let [i, j] = p.sites;
                        if p.states[0].is_some_and(|s| a.states[i] != s)
                            || p.states[1].is_some_and(|s| b.states[j] != s)
                        {
                            return false;
                        }
                        let x = std::array::from_fn(|k| a.center[k] + a.offsets[i][k]);
                        let y = std::array::from_fn(|k| b.center[k] + b.offsets[j][k]);
                        distance(x, y) < p.radius
                    };
                    overlaps(a, b) || overlaps(b, a)
                })
            });
        }
        let range = |a: f64, b: f64| (a + b + 2.) as f32 as f64;
        self.place_ordered(supplied, range(max, max), surface, |a, b, _| {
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

    // The virtual carrier is first in both loops of the serial generator.
    // As a source it checks all destination sites. As a destination it is
    // only tested against the rod's reactive site. Keep explicit IDs intact.
    fn carrier_contact(&self, rule: &Assembly, i: usize, source: bool) -> bool {
        let carrier = self.sites.carrier.unwrap();
        let p = &self.particles[i];
        let Some(contact) = rule.products.iter().find(|r| r.kinds == [p.kind, 0]) else {
            return false;
        };
        Self::touches_carrier(p, carrier, contact.sites[0], contact.radius, source)
    }

    fn touches_carrier(
        p: &Particle,
        carrier: crate::angles::rod::Carrier,
        site: usize,
        radius: f64,
        source: bool,
    ) -> bool {
        p.offsets.iter().enumerate().any(|(j, v)| {
            (source || j == site)
                && distance(carrier.site, std::array::from_fn(|k| p.center[k] + v[k])) < radius
        })
    }

    // Single-rule rods have no mutual reactions. Visit the carrier in
    // both directions without building a grid of the noninteracting rods.
    // After translating supplied centers, only the carrier may relocate.
    pub(crate) fn place_single_carrier(&mut self, supplied: Option<&[usize]>) -> Result<()> {
        use crate::angles::rod::Carrier;
        let plane = self.model.implicit.as_ref().unwrap();
        let touches = |p: &Particle, c: Carrier, source| {
            Self::touches_carrier(p, c, plane.site, plane.radius, source)
        };
        let mut carrier = self.sites.carrier.unwrap();
        for pass in 0..=50 {
            let mut changed = false;
            if supplied.is_none() {
                for p in &mut self.particles {
                    if touches(p, carrier, true) {
                        if pass == 50 {
                            return Err(
                                "failed to place single-rule rods near carrier after 50 passes"
                                    .into(),
                            );
                        }
                        *p = Particle::place(p.id, p.kind, self.model, &mut self.rng)?;
                        changed = true;
                    }
                }
            }
            for j in 0..supplied.map_or(self.population(), <[usize]>::len) {
                let p = &self.particles[supplied.map_or(j, |indices| indices[j])];
                if touches(p, carrier, false) {
                    if pass == 50 {
                        return Err("failed to place surface carrier after 50 passes".into());
                    }
                    carrier = Carrier::sample(self.model, &mut self.rng)?;
                    changed = true;
                }
            }
            if !changed {
                self.sites.carrier = Some(carrier);
                return Ok(());
            }
        }
        unreachable!()
    }

    fn relocate(&mut self, j: usize, cells: &mut Cells, width: f64) -> Result<()> {
        let p = &self.particles[j];
        let old = cell_index(p.center, width);
        let mut next = Particle::place(p.id, p.kind, self.model, &mut self.rng)?;
        next.states.clone_from(&p.states);
        let new = cell_index(next.center, width);
        if old != new {
            cells.get_mut(&old).unwrap().remove(&j);
            cells.entry(new).or_default().insert(j);
        }
        self.particles[j] = next;
        Ok(())
    }

    fn place_ordered(
        &mut self,
        supplied: &[usize],
        radius: f64,
        surface: Option<&Assembly>,
        overlaps: impl Fn(&Particle, &Particle, bool) -> bool,
    ) -> Result<()> {
        let width = cell_width(radius);
        let mut cells = Cells::new();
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
        let neighbors = |cells: &Cells, center, pending: &mut Vec<usize>| {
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
            pending.sort_unstable();
        };
        // After -c, the optimized pass moves only random particles that
        // actually collided with file coordinates. A subsequent collision
        // moves that same particle again, leaving its new neighbor alone.
        let repair = self.model.optimized && !supplied.is_empty() && surface.is_none();
        let mut replaced = Vec::new();
        let mut queued = vec![false; if repair { self.population() } else { 0 }];
        for pass in 0..=50 {
            let mut changed = false;
            let translated = surface.is_some() && !supplied.is_empty();
            if let Some(rule) = surface.filter(|_| !translated) {
                for j in 0..self.population() {
                    if self.carrier_contact(rule, j, true) {
                        if pass == 50 {
                            return Err("failed to place rods near carrier after 50 passes".into());
                        }
                        self.relocate(j, &mut cells, width)?;
                        changed = true;
                    }
                }
            }
            let mobile = (0..self.population()).filter(|&i| !translated && !repair && !fixed[i]);
            for i in supplied.iter().copied().chain(mobile) {
                if surface.is_some_and(|rule| self.carrier_contact(rule, i, false)) {
                    if pass == 50 {
                        return Err("failed to place surface carrier after 50 passes".into());
                    }
                    self.sites.carrier = Some(crate::angles::rod::Carrier::sample(
                        self.model,
                        &mut self.rng,
                    )?);
                    changed = true;
                }
                // Scan ordered pairs in storage order.
                neighbors(&cells, self.particles[i].center, &mut pending);
                for &j in &pending {
                    let p = &self.particles[j];
                    if i == j || !overlaps(&self.particles[i], p, fixed[i] && fixed[j]) {
                        continue;
                    }
                    if fixed[j] {
                        if fixed[i] && !translated {
                            return Err("overlapping free pair in supplied coordinates".into());
                        }
                        continue;
                    }
                    if pass == 50 {
                        return Err("failed to place non-overlapping points after 50 passes".into());
                    }
                    self.relocate(j, &mut cells, width)?;
                    if repair && !queued[j] {
                        replaced.push(j);
                        queued[j] = true;
                    }
                    changed = true;
                }
            }
            if !replaced.is_empty() {
                let mut retry = Vec::new();
                for j in replaced {
                    neighbors(&cells, self.particles[j].center, &mut pending);
                    if pending
                        .iter()
                        .any(|&i| i != j && overlaps(&self.particles[i], &self.particles[j], false))
                    {
                        if pass == 50 {
                            return Err(
                                "failed to resolve relocated particles after 50 passes".into()
                            );
                        }
                        self.relocate(j, &mut cells, width)?;
                        retry.push(j);
                        changed = true;
                    } else {
                        queued[j] = false;
                    }
                }
                replaced = retry;
            }
            if !changed {
                break;
            }
        }
        Ok(())
    }
}
