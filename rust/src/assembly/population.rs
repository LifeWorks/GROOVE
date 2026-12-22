//! Whole-body creation and removal in solution or near a shared plane. Keep live IDs
//! sorted so a compacted slot can never inherit a removed body's bonds.
use super::{Assembly, Complexes, ParticleId, Result, Simulation};
use crate::simulation::Particle;
use std::collections::BTreeSet;

impl Simulation<'_> {
    // Each rigid type allows at most one source and one sink. Their
    // labels can be shared across types, switches and bound products.
    pub(super) fn count_body_edits(&mut self, kind: usize, delta: i64) -> Result<()> {
        if delta == 0 {
            return Ok(());
        }
        if let Some((_, label, _, _)) = self
            .model
            .rules
            .population_observations()
            .find(|&(_, _, ty, birth)| ty == kind && birth == (delta > 0))
        {
            crate::simulation::population::apply_delta(&mut self.sites.switches, label, delta)?;
        }
        Ok(())
    }

    pub(super) fn validate_releases(&self, rule: &Assembly) -> Result<()> {
        let bad = "invalid released dimer";
        if !self.model.bulk_population()
            || self.iteration < 2
            || self.sites.released.len() as u64 > self.association_count()
        {
            return Err(bad.into());
        }
        let mut seen = BTreeSet::new();
        for (&ids, &sites) in &self.sites.released {
            let key = std::array::from_fn(|j| crate::Endpoint {
                particle: ids[j],
                site: sites[j],
            });
            let product = rule.lookup(self, key).ok_or(bad)?;
            // An edit at the cut can stop a product that released on the
            // preceding step. Binding can precede the release by an edit.
            let mut can_release = false;
            let possible = std::iter::once(product)
                .chain(
                    self.model
                        .body_rate_sources()
                        .filter_map(|m| m.assembly.as_ref()?.lookup(self, key)),
                )
                .any(|p| {
                    can_release |= p.release > 0.;
                    can_release && p.can_bind()
                });
            if ids[0] >= ids[1] || !possible {
                return Err(bad.into());
            }
            for e in key {
                let slot = crate::turnover::point_slot(&self.particles, e.particle).ok_or(bad)?;
                let row = &self.sites.order[slot];
                if row.get(e.site) != Some(&(row.len() - 1))
                    || self.complexes.linked(e.particle)
                    || !seen.insert(e.particle)
                {
                    return Err(bad.into());
                }
            }
            let distance = crate::spatial::distance(self.position(key[0]), self.position(key[1]));
            if (distance - product.radius).abs() > 1e-7 * product.radius + 2e-9 {
                return Err(bad.into());
            }
        }
        Ok(())
    }
    #[cfg(test)]
    pub(super) fn update_population(&mut self, rule: &Assembly) -> Result<usize> {
        self.remove_bodies()?;
        let existing = self.population();
        self.create_bodies(rule)?;
        Ok(existing)
    }
    pub(super) fn remove_bodies(&mut self) -> Result<()> {
        let surface = self.model.multi_anchor();

        let mut remove = BTreeSet::new();
        if let Some(&(pattern, probability)) = self.model.rules.removal.first() {
            let pool: Vec<_> = if let Some(states) = &self.model.rules.body_sink {
                if self.iteration == 0 {
                    self.sites.monomers = self.particles.iter().map(|p| p.id).collect();
                }
                self.sites
                    .monomers
                    .iter()
                    .map(|&id| self.slot(id))
                    .filter(|&i| {
                        let p = &self.particles[i];
                        !self.complexes.linked(p.id)
                            && states.iter().zip(&p.states).all(|(expected, actual)| {
                                expected.is_none_or(|value| value == *actual)
                            })
                    })
                    .collect()
            } else {
                self.particles
                    .iter()
                    .enumerate()
                    .filter(|(i, p)| {
                        (!surface || !self.sites.attached[*i]) && !self.complexes.linked(p.id)
                    })
                    .map(|(i, _)| i)
                    .collect()
            };
            let n = self.rng.binomial(pool.len(), probability);
            while remove.len() < n {
                let slot = pool[(self.rng.uniform() * pool.len() as f64) as usize];
                remove.insert(slot);
            }
            self.count_body_edits(pattern.kind, -(n as i64))?;
        }
        if !remove.is_empty() {
            let ids: BTreeSet<_> = remove.iter().map(|&i| self.particles[i].id).collect();
            self.sites.monomers.retain(|id| !ids.contains(id));
            self.sites
                .released
                .retain(|pair, _| !pair.iter().any(|id| ids.contains(id)));
            self.sites
                .history
                .retain(|ends, _| !ends.iter().any(|e| ids.contains(&e.particle)));
            fn compact<T>(rows: &mut Vec<T>, removed: &BTreeSet<usize>) {
                let mut i = 0;
                rows.retain(|_| {
                    i += 1;
                    !removed.contains(&(i - 1))
                });
            }
            compact(&mut self.particles, &remove);
            if surface {
                compact(&mut self.sites.attached, &remove);
                compact(&mut self.sites.anchor_sites, &remove);
            }
            compact(&mut self.sites.order, &remove);
            self.complexes = Complexes::build(
                self.model,
                &self.particles,
                self.complexes.dynamic_bonds.iter().copied(),
            )?;
        }
        Ok(())
    }
    pub(super) fn create_bodies(&mut self, rule: &Assembly) -> Result<()> {
        let surface = self.model.multi_anchor();
        for &(pattern, mean) in &self.model.rules.sources {
            let kind = pattern.kind;
            let births = self.rng.poisson(mean);
            for _ in 0..births {
                let id = ParticleId(self.next_id);
                self.next_id = self
                    .next_id
                    .checked_add(1)
                    .ok_or("assembly particle ID exhaustion")?;
                let mut placed = false;
                for _ in 0..50 {
                    let mut body = Particle::place(id, kind, self.model, &mut self.rng)?;
                    if let Some(states) = &self.model.rules.body_birth {
                        body.states.copy_from_slice(states);
                    }
                    self.particles.push(body);
                    if !self.has_assembly_overlap(rule)? {
                        placed = true;
                        break;
                    }
                    self.particles.pop();
                }
                if !placed {
                    return Err("unable to place a new rigid body".into());
                }
                if self.model.rules.body_sink.is_some() {
                    self.sites.monomers.push(id);
                }
                if self.model.reservoir().is_some() {
                    self.sites.attached.push(false);
                }
                if surface {
                    self.sites.anchor_sites.push(vec![]);
                }
                self.sites
                    .order
                    .push((0..self.model.templates[kind].sites.len()).collect());
            }
            self.count_body_edits(kind, births as i64)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Endpoint, Model};

    #[test]
    fn removing_slot_zero_preserves_bound_ids_and_site_order() {
        let mut model = Model::load("../sample_inputs/gag_coat/solution/parms.inp").unwrap();
        model.rules.removal[0].1 = 1.;
        model.rules.sources[0].1 = 0.;
        model.templates[0].copies = 3;
        model.templates[0].groups[0].0 = 3;
        let mut sim = Simulation::new(&model, 42).unwrap();
        let rule = model.assembly.as_ref().unwrap();
        let (a, b) = (Endpoint::new(1, 0), Endpoint::new(2, 0));
        sim.complexes = Complexes::build(&model, &sim.particles, [(a, b)]).unwrap();
        sim.remove_free_sites([a, b]);
        let before = sim.sites.order[1..].to_vec();
        assert_eq!(sim.update_population(rule).unwrap(), 2);
        assert_eq!(
            sim.particle_ids().collect::<Vec<_>>(),
            [a.particle, b.particle]
        );
        assert_eq!(sim.sites.order, before);
        assert_eq!(sim.members(0), [0, 1]);
        assert_eq!(sim.partner(a), Some(b));
        assert_eq!(sim.update_population(rule).unwrap(), 2);
        assert_eq!(sim.next_id, 3);
    }

    #[test]
    fn exhausted_ids_leave_rng_and_population_unchanged() {
        let mut model = Model::load("../sample_inputs/gag_coat/solution/parms.inp").unwrap();
        model.rules.sources[0].1 = 30.;
        let mut sim = Simulation::new(&model, 1).unwrap();
        sim.next_id = u64::MAX;
        let snapshot = sim.snapshot();
        assert!(sim.step().unwrap_err().contains("ID exhaustion"));
        assert_eq!(sim.snapshot(), snapshot);
    }
}
