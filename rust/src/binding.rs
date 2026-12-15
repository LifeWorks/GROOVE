//! Experimental serial dynamics for one reversible pair of point types.
//! No sources or sinks can coexist with this rule, so ID equals slot.
use crate::{
    complex::Complexes, reaction::PairRule, simulation::Particle, spatial::distance, Encounter,
    Endpoint, PairKernel3D, ParticleId, Result, Simulation,
};
use std::collections::BTreeMap;

pub(crate) type History = BTreeMap<(ParticleId, ParticleId), Encounter>;

fn slots(a: Endpoint, b: Endpoint) -> (usize, usize) {
    (a.particle.0 as usize, b.particle.0 as usize)
}

impl Simulation<'_> {
    // Free sites of unlike types must stay at least sigma apart. Allow
    // roundoff from translating a dimer many steps before it dissociates.
    fn conflicts(&self, radius: f64) -> Result<Vec<(usize, usize)>> {
        let mut conflicts = Vec::new();
        for c in self.nearby_sites(radius)? {
            let (i, j) = slots(c.a, c.b);
            if c.distance < radius * (1. - 1e-10)
                && self.particles[i].kind != self.particles[j].kind
                && !self.complexes.linked(c.a.particle)
                && !self.complexes.linked(c.b.particle)
            {
                conflicts.push((i, j));
            }
        }
        Ok(conflicts)
    }

    pub(crate) fn place_points(&mut self, kernel: PairKernel3D) -> Result<()> {
        for _ in 0..1024 {
            let mut retry = vec![false; self.population()];
            for (_, j) in self.conflicts(kernel.radius())? {
                retry[j] = true;
            }
            if !retry.contains(&true) {
                return Ok(());
            }
            for (p, replace) in self.particles.iter_mut().zip(retry) {
                if replace {
                    *p = Particle::create(
                        p.id,
                        p.kind,
                        &self.model.templates[p.kind],
                        self.model.size,
                        &mut self.rng,
                    )?;
                }
            }
        }
        Err("failed to place non-overlapping points".into())
    }

    pub(crate) fn validate_pairs(&self) -> Result<()> {
        let Some(rule) = &self.model.rules.pair else {
            return Ok(());
        };
        let radius = rule.kernel.radius();
        let mut expected = self
            .model
            .templates
            .iter()
            .enumerate()
            .flat_map(|(kind, t)| std::iter::repeat_n(kind, t.copies));
        for (i, p) in self.particles.iter().enumerate() {
            if p.id.0 != i as u64 || expected.next() != Some(p.kind) || p.offsets != [[0.; 3]] {
                return Err("invalid dynamic particle identity or offset".into());
            }
        }
        if expected.next().is_some() || self.next_id != self.population() as u64 {
            return Err("invalid dynamic population".into());
        }
        for (a, b) in self.links() {
            let (i, j) = slots(a, b);
            let (p, q) = (&self.particles[i], &self.particles[j]);
            if p.kind == q.kind || (distance(p.center, q.center) / radius - 1.).abs() > 1e-10 {
                return Err("invalid dynamic bond geometry".into());
            }
        }
        for (&(a, b), encounter) in &self.history {
            if a >= b
                || b.0 >= self.next_id
                || self.complexes.linked(a)
                || self.complexes.linked(b)
                || self.particles[a.0 as usize].kind == self.particles[b.0 as usize].kind
                || encounter.probability() >= 1.
                || self.iteration == 0
            {
                return Err("invalid dynamic pair history".into());
            }
        }
        if !self.conflicts(radius)?.is_empty() {
            return Err("overlapping free pair".into());
        }
        Ok(())
    }

    // The two displacements are proportional to the diffusivities. Both
    // destinations lie on the original segment inside the reflecting box.
    fn join(&mut self, i: usize, j: usize, r: f64, radius: f64) {
        let a = self.particles[i].center;
        let b = self.particles[j].center;
        let d = |k: usize| self.model.templates[self.particles[k].kind].d[0];
        let (da, db) = (d(i), d(j));
        let shift = 1. - radius / r;
        for axis in 0..3 {
            let delta = (b[axis] - a[axis]) * shift;
            self.particles[i].center[axis] += delta * (da / (da + db));
            self.particles[j].center[axis] -= delta * (db / (da + db));
        }
    }

    fn propose(&mut self, i: usize) -> Result<()> {
        let p = &mut self.particles[i];
        p.propagate(
            &self.model.templates[p.kind],
            self.model.size,
            self.model.dt,
            &mut self.rng,
        )
    }

    fn resolve_conflicts(&mut self, before: &Self, frozen: &[bool], radius: f64) -> Result<()> {
        let mut retry = vec![false; self.population()];
        for _ in 0..64 {
            let conflicts = self.conflicts(radius)?;
            if conflicts.is_empty() {
                return Ok(());
            }
            retry.fill(false);
            for (i, j) in conflicts {
                retry[i] = !frozen[i];
                retry[j] = !frozen[j];
            }
            for (i, &again) in retry.iter().enumerate() {
                if again {
                    self.particles[i].center = before.particles[i].center;
                    self.propose(i)?;
                }
            }
        }
        // Restore the complete free-particle proposal on exhaustion. Rolling
        // back just one endpoint could create another overlap elsewhere.
        for (i, p) in self.particles.iter_mut().enumerate() {
            if !frozen[i] && !self.complexes.linked(p.id) {
                p.center = before.particles[i].center;
            }
        }
        Ok(())
    }

    pub(crate) fn step_pair(&mut self, rule: &PairRule) -> Result<()> {
        let kernel = rule.kernel;
        let radius = kernel.radius();
        // Stage all RNG draws and moves so a numerical error leaves a
        // checkpointable state with its original random stream.
        let mut trial = Self {
            model: self.model,
            iteration: self.iteration + 1,
            next_id: self.next_id,
            particles: self.particles.clone(),
            rng: self.rng.clone(),
            complexes: Complexes::default(),
            history: History::new(),
        };
        let mut occupied: Vec<_> = self
            .particles
            .iter()
            .map(|p| self.complexes.linked(p.id))
            .collect();
        let mut frozen = vec![false; self.population()];
        let mut edges: Vec<_> = self.links().collect();
        // GSL draws once for a nonempty population even at p=0 or p=1.
        if !edges.is_empty() && (rule.off == 0. || rule.off == 1.) {
            trial.rng.uniform();
        }
        let n = trial.rng.binomial(edges.len(), rule.off);
        for i in 0..n {
            let j = i + ((edges.len() - i) as f64 * trial.rng.uniform()) as usize;
            edges.swap(i, j);
        }
        let mut retained = Vec::new();
        for (index, (a, b)) in edges.into_iter().enumerate() {
            let (i, j) = slots(a, b);
            // Reject releases that would expose overlapping free sites.
            let blocked = |k: usize| {
                self.particles.iter().enumerate().any(|(l, p)| {
                    !occupied[l]
                        && p.kind != self.particles[k].kind
                        && distance(p.center, self.particles[k].center) < radius
                })
            };
            if index < n && !blocked(i) && !blocked(j) {
                occupied[i] = false;
                occupied[j] = false;
                frozen[i] = true;
                frozen[j] = true;
            } else {
                retained.push((a, b));
            }
        }
        let mut candidates = vec![Vec::new(); self.population()];
        for c in self.nearby_sites(kernel.cutoff())? {
            let (i, j) = slots(c.a, c.b);
            if !occupied[i]
                && !occupied[j]
                && !frozen[i]
                && !frozen[j]
                && self.particles[i].kind != self.particles[j].kind
                && c.distance < kernel.cutoff()
            {
                candidates[i].push(c);
                candidates[j].push(c);
            }
        }
        // As in perform_bimolecular_reactions, propose movement immediately
        // after a failed set of trials. A visited endpoint still consumes a
        // draw at its partner, but cannot be chosen a second time.
        for (slot, contacts) in candidates.into_iter().enumerate() {
            if frozen[slot] || occupied[slot] {
                continue;
            }
            for c in contacts {
                let (i, j) = slots(c.a, c.b);
                let draw = trial.rng.uniform() + trial.rng.uniform() / 4294967296.;
                if slot != i || occupied[j] {
                    continue;
                }
                let key = (c.a.particle, c.b.particle);
                let Some(event) = kernel.encounter(c.distance, self.history.get(&key).copied())?
                else {
                    continue;
                };
                if draw < event.probability() || event.probability() == 1. {
                    trial.join(i, j, c.distance, radius);
                    retained.push((c.a, c.b));
                    occupied[i] = true;
                    occupied[j] = true;
                    frozen[i] = true;
                    frozen[j] = true;
                    break;
                }
                trial.history.insert(key, event);
            }
            if !occupied[slot] {
                trial.propose(slot)?;
            }
        }
        trial
            .history
            .retain(|(a, b), _| !occupied[a.0 as usize] && !occupied[b.0 as usize]);
        trial.complexes = Complexes::build(self.model, &trial.particles, retained)?;
        trial.resolve_conflicts(self, &frozen, radius)?;
        for members in &trial.complexes.groups {
            if !frozen[members[0]] {
                crate::rigid::propagate(self.model, &mut trial.particles, members, &mut trial.rng)?;
            }
        }
        *self = trial;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Model;

    fn contact(model: &Model, seed: u32) -> Simulation<'_> {
        let mut sim = Simulation::new(model, seed).unwrap();
        sim.particles[0].center = [-1., 0., 0.];
        sim.particles[1].center = [1., 0., 0.];
        sim
    }

    #[test]
    fn unequal_diffusivities_preserve_center_of_diffusion() {
        let mut model = Model::load("tests/fixtures/pair/short.inp").unwrap();
        model.templates[0].d = [10.; 3];
        model.templates[1].d = [30.; 3];
        let mut sim = contact(&model, 1);
        sim.particles[0].center = [-3., 0., 0.];
        sim.join(0, 1, 4., 2.);
        assert_eq!(sim.particles[0].center, [-2.5, 0., 0.]);
        assert_eq!(sim.particles[1].center, [-0.5, 0., 0.]);
    }

    #[test]
    fn numerical_error_does_not_advance_rng_or_state() {
        let model = Model::load("tests/fixtures/pair/short.inp").unwrap();
        let mut sim = contact(&model, 123);
        let kernel = model.rules.pair.as_ref().unwrap().kernel;
        let old = kernel.weighted(2., 2.7).unwrap();
        sim.history.insert((ParticleId(0), ParticleId(1)), old);
        let before = sim.snapshot();
        assert!(sim.step().unwrap_err().contains("weighted probability"));
        assert_eq!(sim.snapshot(), before);
    }

    #[test]
    #[ignore = "PBS only, 8192 seeds"]
    fn contact_ensemble() {
        let mut model = Model::load("tests/fixtures/pair/short.inp").unwrap();
        // A deliberately observable release probability for bound samples.
        model.rules.pair.as_mut().unwrap().off = 0.5;
        let mut count = 0;
        let mut released = 0;
        for seed in 1..=8192 {
            let mut sim = contact(&model, seed);
            sim.step().unwrap();
            if sim.links().count() == 1 {
                count += 1;
                sim.step().unwrap();
                released += usize::from(sim.links().count() == 0);
            }
        }
        let check = |label: &str, k: usize, n: usize, p: f64| {
            let observed = k as f64 / n as f64;
            println!("{label} {k}/{n} = {observed:.8}, expected {p:.8}");
            assert!((observed - p).abs() < 6. * (p * (1. - p) / n as f64).sqrt());
        };
        check("contact", count, 8192, 0.36819736011401283);
        check("release", released, count, 0.5);
    }
}
