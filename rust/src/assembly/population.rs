//! Whole-body creation and removal on a shared plane. Keep live IDs
//! sorted so a compacted slot can never inherit a removed body's bonds.
use super::{Assembly, Complexes, ParticleId, Result, Simulation};
use crate::simulation::Particle;
use std::collections::BTreeSet;

impl Simulation<'_> {
    pub(super) fn update_population(&mut self, rule: &Assembly) -> Result<usize> {
        let pool: Vec<_> = self
            .particles
            .iter()
            .enumerate()
            .filter(|(i, p)| !self.sites.attached[*i] && !self.complexes.linked(p.id))
            .map(|(i, _)| i)
            .collect();
        let n = self.rng.binomial(pool.len(), self.model.rules.removal[0].1);
        let mut remove = BTreeSet::new();
        while remove.len() < n {
            let slot = pool[(self.rng.uniform() * pool.len() as f64) as usize];
            remove.insert(slot);
        }
        if !remove.is_empty() {
            let ids: BTreeSet<_> = remove.iter().map(|&i| self.particles[i].id).collect();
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
            compact(&mut self.sites.attached, &remove);
            compact(&mut self.sites.anchor_sites, &remove);
            compact(&mut self.sites.order, &remove);
            self.complexes = Complexes::build(
                self.model,
                &self.particles,
                self.complexes.dynamic_bonds.iter().copied(),
            )?;
        }
        let old = self.population();
        let births = self.rng.poisson(self.model.rules.sources[0].1);
        for _ in 0..births {
            let id = ParticleId(self.next_id);
            self.next_id = self
                .next_id
                .checked_add(1)
                .ok_or("assembly particle ID exhaustion")?;
            let mut placed = false;
            for _ in 0..50 {
                let body = Particle::place(id, 1, self.model, &mut self.rng)?;
                self.particles.push(body);
                if !self.has_assembly_overlap(rule)? {
                    placed = true;
                    break;
                }
                self.particles.pop();
            }
            if !placed {
                return Err("unable to place a new surface partner".into());
            }
            self.sites.attached.push(false);
            self.sites.anchor_sites.push(vec![]);
            self.sites
                .order
                .push((0..self.model.templates[1].sites.len()).collect());
        }
        Ok(old)
    }
}
