use crate::{
    complex::Complexes,
    input::{Template, Vec3},
    math::{euler, reflect, rotate, Rng},
    reaction::Pattern,
    Model, ParticleId, Result,
};

#[derive(Clone)]
pub(crate) struct Particle {
    pub id: ParticleId,
    pub kind: usize,
    pub center: Vec3,
    pub offsets: Vec<Vec3>,
    pub states: Vec<usize>,
}

impl Particle {
    pub(crate) fn create(
        id: ParticleId,
        kind: usize,
        t: &Template,
        size: Vec3,
        rng: &mut Rng,
    ) -> Result<Self> {
        if t.planar {
            let [x, y, z] = size;
            return Ok(Self {
                id,
                kind,
                center: [
                    x * rng.uniform() - x / 2.,
                    y * rng.uniform() - y / 2.,
                    -z / 2.,
                ],
                offsets: vec![t.sites[0].offset],
                states: vec![0],
            });
        }
        for _ in 0..1024 {
            let center = size.map(|w| w * rng.uniform() - w / 2.);
            let q = rng.orientation();
            let offsets = t.sites.iter().map(|s| rotate(q, s.offset)).collect();
            let p = Self {
                id,
                kind,
                center,
                offsets,
                states: vec![0; t.sites.len()],
            };
            if p.inside(size) {
                return Ok(p);
            }
        }
        Err(format!("failed to place {} after 1024 trials", t.name))
    }
    pub fn inside(&self, size: Vec3) -> bool {
        (0..3).all(|i| {
            self.center[i].abs() <= size[i] / 2.
                && self
                    .offsets
                    .iter()
                    .all(|v| (self.center[i] + v[i]).abs() <= size[i] / 2. + 1e-12)
        })
    }
    pub(crate) fn matches(&self, pattern: Pattern) -> bool {
        self.kind == pattern.kind && pattern.state.is_none_or(|s| s == self.states[pattern.site])
    }
    pub(crate) fn propagate(
        &mut self,
        t: &Template,
        size: Vec3,
        dt: f64,
        rng: &mut Rng,
    ) -> Result<()> {
        let delta = rng.displacement(t.d, dt);
        let angles = rng.displacement(t.dr, dt);
        let rotated = if angles != [0.; 3] {
            let q = euler(angles);
            Some(
                self.offsets
                    .iter()
                    .map(|&v| rotate(q, v))
                    .collect::<Vec<_>>(),
            )
        } else {
            None
        };
        let offsets = rotated.as_ref().unwrap_or(&self.offsets);
        // Constrain the whole rigid body by reflecting its center in the
        // interval left after subtracting the projected extent of its sites.
        let mut center = self.center;
        for i in 0..3 {
            let half = size[i] * 0.5;
            let (lo, hi) = offsets.iter().fold((-half, half), |(lo, hi), v| {
                (lo.max(-half - v[i]), hi.min(half - v[i]))
            });
            if lo > hi {
                return Ok(());
            } // reject the entire move if it cannot fit
              // The serial propagator reflects the displacement before
              // adding it to the old center. Preserve that rounding on a
              // single crossing and fold larger jumps over the full interval.
            let proposed = center[i] + delta[i];
            let excess = proposed - proposed.clamp(lo, hi);
            let corrected = center[i] + (delta[i] - 2. * excess);
            center[i] = if (lo..=hi).contains(&corrected) {
                corrected
            } else {
                reflect(proposed, lo, hi)
            };
            if !center[i].is_finite() {
                return Err("non-finite displacement".into());
            }
        }
        self.center = center;
        if let Some(v) = rotated {
            self.offsets = v
        }
        Ok(())
    }
}

/// Particles and fixed rigid components in a reflecting box, including the full random stream.
#[derive(Clone)]
pub struct Simulation<'a> {
    pub(crate) model: &'a Model,
    pub(crate) iteration: u64,
    pub(crate) particles: Vec<Particle>,
    pub(crate) rng: Rng,
    pub(crate) next_id: u64,
    pub(crate) complexes: Complexes,
    pub(crate) associations: crate::events::Associations,
    pub(crate) sites: crate::assembly::SiteState,
    pub(crate) history: crate::binding::History,
}
impl<'a> Simulation<'a> {
    /// Initialize a new simulation at iteration 0.
    pub fn new(model: &'a Model, seed: u32) -> Result<Self> {
        if model.before_add.is_some() {
            return Err("an add file requires a restart".into());
        }
        let mut rng = Rng::new(seed);
        let mut particles = Vec::new();
        for (kind, t) in model.templates.iter().enumerate() {
            if t.implicit {
                if let Some(r) = model.sphere_radius() {
                    crate::sphere::carrier(r, &mut rng)?;
                    continue;
                }
                // The serial carrier is initialized with two planar coordinates.
                rng.uniform();
                rng.uniform();
                continue;
            }
            particles.try_reserve(t.copies).map_err(|e| e.to_string())?;
            for (count, states) in &t.groups {
                for _ in 0..*count {
                    let mut x = Particle::create(
                        ParticleId(particles.len() as u64),
                        kind,
                        t,
                        model.size,
                        &mut rng,
                    )?;
                    if let Some(r) = model.sphere_radius() {
                        for _ in 0..1024 {
                            if crate::sphere::inside(&x, r) {
                                break;
                            }
                            x = Particle::create(x.id, kind, t, model.size, &mut rng)?;
                        }
                        if !crate::sphere::inside(&x, r) {
                            return Err("spherical placement failed".into());
                        }
                    }
                    x.states.copy_from_slice(states);
                    particles.push(x);
                }
            }
        }
        let mut sim = Self {
            model,
            next_id: particles.len() as u64,
            complexes: Complexes::default(),
            particles,
            rng,
            iteration: 0,
            sites: Default::default(),
            history: Default::default(),
            associations: Default::default(),
        };
        if model.uses_implicit_surface() {
            sim.sites.attached = vec![false; sim.population()];
        }
        if let Some(rule) = &model.rules.pair {
            sim.place_points(rule, &[])?;
        }
        if let Some(rule) = &model.assembly {
            sim.place_sites(rule, &[])?;
        }
        Ok(sim)
    }
    /// Current absolute iteration, including any steps before a restart.
    pub fn iteration(&self) -> u64 {
        self.iteration
    }
    /// Live particle count.
    pub fn population(&self) -> usize {
        self.particles.len()
    }
    fn select_removals(&mut self, pattern: Pattern, p: f64, vacant: &mut Vec<usize>) {
        let mut pool: Vec<_> = self
            .particles
            .iter()
            .enumerate()
            .filter_map(|(i, x)| (x.matches(pattern) && !vacant.contains(&i)).then_some(i))
            .collect();
        let n = self.rng.binomial(pool.len(), p);
        if n == 0 {
            return;
        }
        for i in 0..n {
            let j = i + ((pool.len() - i) as f64 * self.rng.uniform()) as usize;
            pool.swap(i, j);
        }
        vacant.extend_from_slice(&pool[..n]);
    }
    /// Perform a single step in the serial event order. Newly created or
    /// state-changed particles skip diffusion during their event step.
    pub fn step(&mut self) -> Result<()> {
        let model = self.model;
        if self.iteration >= model.last_iteration() {
            return Err("already at final iteration".into());
        }
        if let Some(rule) = &model.rules.pair {
            return self.step_pair(rule);
        }
        if let Some(rule) = &model.assembly {
            return self.step_sites(rule);
        }
        if let Some(rule) = &model.implicit {
            return self.step_implicit(rule);
        }
        let mut vacant = vec![];
        for &(pattern, p) in &model.rules.removal {
            self.select_removals(pattern, p, &mut vacant)
        }
        let previous = self.particles.len();
        // Deletions are reused in LIFO order during creation. Both newborns
        // and unfilled slots must be skipped until the next iteration.
        let mut skip = vec![false; previous];
        for &i in &vacant {
            skip[i] = true;
        }
        for &(pattern, mean) in &model.rules.sources {
            let n = self.rng.poisson(mean);
            self.particles.try_reserve(n).map_err(|e| e.to_string())?;
            for _ in 0..n {
                let mut x = Particle::create(
                    ParticleId(self.next_id),
                    pattern.kind,
                    &model.templates[pattern.kind],
                    model.size,
                    &mut self.rng,
                )?;
                self.next_id = self
                    .next_id
                    .checked_add(1)
                    .ok_or("particle ID exhaustion")?;
                x.states[pattern.site] = pattern.state.unwrap_or(0);
                if let Some(slot) = vacant.pop() {
                    self.particles[slot] = x
                } else {
                    self.particles.push(x)
                }
            }
        }

        if !model.rules.changes.is_empty() {
            for (i, x) in self.particles[..previous].iter_mut().enumerate() {
                if skip[i] {
                    continue;
                }
                for change in &model.rules.changes {
                    if x.matches(change.from) && self.rng.uniform() < change.probability {
                        x.states[change.from.site] = change.to;
                        skip[i] = true;
                        break;
                    }
                }
            }
        }

        for (i, x) in self.particles[..previous].iter_mut().enumerate() {
            if skip[i] || self.complexes.linked(x.id) {
                continue;
            }
            x.propagate(
                &model.templates[x.kind],
                model.size,
                model.dt,
                &mut self.rng,
            )?;
        }
        for members in &self.complexes.groups {
            crate::rigid::propagate(model, &mut self.particles, members, &mut self.rng)?;
        }
        vacant.sort_unstable();
        for i in vacant.into_iter().rev() {
            self.particles.swap_remove(i);
            if let Some(p) = self.particles.get(i) {
                self.complexes.moved(p.id, i);
            }
        }
        self.iteration += 1;
        Ok(())
    }
}
