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

impl Model {
    pub(crate) fn change_state(&self, kind: usize, states: &mut [usize], rng: &mut Rng) -> bool {
        for change in &self.rules.changes {
            let from = change.from;
            if kind == from.kind
                && from.state.is_none_or(|s| s == states[from.site])
                && rng.uniform() < change.probability
            {
                states[from.site] = change.to;
                return true;
            }
        }
        false
    }
}

impl Particle {
    pub(crate) fn place(id: ParticleId, kind: usize, model: &Model, rng: &mut Rng) -> Result<Self> {
        for _ in 0..1024 {
            let p = Self::create(id, kind, model, rng)?;
            if model
                .sphere_radius()
                .is_none_or(|r| crate::sphere::inside(&p, r))
            {
                return Ok(p);
            }
        }
        Err("spherical placement failed".into())
    }

    pub(crate) fn create(
        id: ParticleId,
        kind: usize,
        model: &Model,
        rng: &mut Rng,
    ) -> Result<Self> {
        let t = &model.templates[kind];
        let size = model.size;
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
            if model
                .compartment
                .as_ref()
                .is_some_and(|c| !c.accepts(kind, center))
            {
                continue;
            }
            let offsets = if model.spherical_rod().is_some() {
                crate::angles::rod::initial_offsets(center, t, rng)
            } else {
                let q = rng.orientation();
                t.sites.iter().map(|s| rotate(q, s.offset)).collect()
            };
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
    pub(crate) fn validate_independent_plane(&self, model: &Model) -> Result<()> {
        if model.independent_plane()
            && (self.center[2] != -0.5 * model.size[2] || self.offsets != [[0.; 3]])
        {
            return Err("particle outside the lower membrane plane or nonzero site offset".into());
        }
        Ok(())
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
    pub(crate) fn diffuse_bulk(&mut self, model: &Model, rng: &mut Rng) -> Result<()> {
        let t = &model.templates[self.kind];
        if let Some(r) = model.sphere_radius() {
            crate::sphere::diffuse_free(self, t, model.dt, rng, r)
        } else {
            self.propagate(t, model.size, model.dt, rng)
        }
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
        self.move_box(size, delta, angles)
    }

    pub(crate) fn move_box(&mut self, size: Vec3, delta: Vec3, angles: Vec3) -> Result<()> {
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

/// Particles and fixed rigid components in a reflecting container, including the full random stream.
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
    // Only the last committed step, excluded from checkpoints.
    pub(crate) bond_changes: Vec<crate::events::BondChange>,
    // Slots in serial monomer-list order, filtered by type at selection.
    // Empty means the list is already in storage order.
    pub(crate) removal_order: Vec<usize>,
    pub(crate) history: crate::binding::History,
}
impl<'a> Simulation<'a> {
    /// Initialize a new simulation at iteration 0.
    pub fn new(model: &'a Model, seed: u32) -> Result<Self> {
        if model.before_add.is_some() || model.before_rates.is_some() {
            return Err("an add file requires a restart".into());
        }
        let mut rng = Rng::new(seed);
        let mut carrier = None;
        let mut particles = Vec::new();
        for (kind, t) in model.templates.iter().enumerate() {
            if t.implicit {
                if let Some(r) = model.sphere_radius() {
                    let point = crate::sphere::carrier(r, &mut rng)?;
                    if let Some(s) = model.spherical_rod() {
                        carrier = Some(crate::angles::rod::Carrier::new(point, s)?);
                    }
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
                    let mut x =
                        Particle::place(ParticleId(particles.len() as u64), kind, model, &mut rng)?;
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
            sites: crate::assembly::SiteState {
                carrier,
                ..Default::default()
            },
            removal_order: Vec::new(),
            bond_changes: Vec::new(),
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
    fn select_removals(
        &self,
        rng: &mut Rng,
        pattern: Pattern,
        p: f64,
        vacant: &mut Vec<usize>,
        skip: &mut [bool],
    ) {
        let pool: Vec<_> = (0..self.population())
            .map(|i| self.removal_order.get(i).copied().unwrap_or(i))
            .filter(|&slot| !skip[slot] && self.particles[slot].matches(pattern))
            .collect();
        let mut n = rng.binomial(pool.len(), p);
        // The serial sampler retries duplicate draws against the same pool.
        while n != 0 {
            let slot = pool[(pool.len() as f64 * rng.uniform()) as usize];
            if !skip[slot] {
                skip[slot] = true;
                vacant.push(slot);
                n -= 1;
            }
        }
    }

    fn compact_independent(&mut self, mut vacant: Vec<usize>, mut order: Vec<usize>) {
        if !vacant.is_empty() {
            // Remove empty tails before filling the most recently vacated
            // slot. Inverse positions allow constant-time tail removal.
            let mut position = vec![usize::MAX; self.population()];
            for (n, &slot) in vacant.iter().enumerate() {
                position[slot] = n;
            }
            while !vacant.is_empty() {
                let tail = self.population() - 1;
                let n = position[tail];
                if n != usize::MAX {
                    self.particles.pop();
                    vacant.swap_remove(n);
                    if let Some(&slot) = vacant.get(n) {
                        position[slot] = n;
                    }
                } else {
                    let slot = vacant.pop().unwrap();
                    self.particles.swap_remove(slot);
                    position[slot] = usize::MAX;
                    self.complexes.moved(self.particles[slot].id, slot);
                    // C++ re-appends a relocated monomer to its type list.
                    order.push(slot);
                }
            }
            order.retain(|&slot| slot < self.population());
        }
        if order.is_sorted() {
            order.clear();
        }
        self.removal_order = order;
    }
    /// Perform a single step in the serial event order. Newly created or
    /// state-changed particles skip diffusion during their event step.
    pub fn step(&mut self) -> Result<()> {
        let model = self.model;
        if self.iteration >= model.last_iteration() {
            return Err("already at final iteration".into());
        }
        self.bond_changes.clear();
        if let Some(rule) = &model.rules.pair {
            return self.step_pair(rule, Self::nearby_sites);
        }
        if let Some(rule) = &model.assembly {
            return self.step_sites(rule, Self::assembly_contacts);
        }
        if let Some(rule) = &model.implicit {
            let mut trial = self.clone();
            trial.advance_implicit(rule, |_| true)?;
            trial.iteration += 1;
            *self = trial;
            return Ok(());
        }
        self.step_independent(Self::move_independent)
    }

    fn move_independent(&mut self, skip: &[bool]) -> Result<()> {
        let model = self.model;
        for (i, x) in self.particles.iter_mut().enumerate() {
            if skip[i] || self.complexes.linked(x.id) {
                continue;
            }
            x.diffuse_bulk(model, &mut self.rng)?;
        }
        for members in &self.complexes.groups {
            crate::rigid::propagate(model, &mut self.particles, members, &mut self.rng)?;
        }
        Ok(())
    }

    pub(crate) fn step_independent(
        &mut self,
        motion: impl FnOnce(&mut Self, &[bool]) -> Result<()>,
    ) -> Result<()> {
        let model = self.model;
        let mut skip = vec![false; self.population()];
        let mut vacant = vec![];
        let mut births = vec![];
        if !model.rules.sources.is_empty() || !model.rules.removal.is_empty() {
            // Stage the random stream and births so an impossible placement
            // cannot consume IDs, remove survivors or lose the sampling order.
            let mut rng = self.rng.clone();
            for &(pattern, p) in &model.rules.removal {
                self.select_removals(&mut rng, pattern, p, &mut vacant, &mut skip);
            }
            let mut id = self.next_id;
            for &(pattern, mean) in &model.rules.sources {
                let n = rng.poisson(mean);
                births.try_reserve(n).map_err(|e| e.to_string())?;
                for _ in 0..n {
                    let mut x = Particle::place(ParticleId(id), pattern.kind, model, &mut rng)?;
                    id = id.checked_add(1).ok_or("particle ID exhaustion")?;
                    x.states[pattern.site] = pattern.state.unwrap_or(0);
                    births.push(x);
                }
            }
            self.particles
                .try_reserve(births.len().saturating_sub(vacant.len()))
                .map_err(|e| e.to_string())?;
            self.rng = rng;
        }
        // New particles do not change state or move in their creation step.
        // Wait to install them until all surviving particles have moved.
        if !model.rules.changes.is_empty() {
            for (i, x) in self.particles.iter_mut().enumerate() {
                if skip[i] {
                    continue;
                }
                skip[i] = model.change_state(x.kind, &mut x.states, &mut self.rng);
            }
        }

        motion(self, &skip)?;
        if !vacant.is_empty() || !births.is_empty() {
            let mut order = std::mem::take(&mut self.removal_order);
            let reordered = !vacant.is_empty() || !order.is_empty();
            if !vacant.is_empty() {
                if order.is_empty() {
                    order.extend(0..self.population());
                }
                // The skip mask also includes state changes, which keep
                // their slots and original rank in future removal pools.
                skip.fill(false);
                for &slot in &vacant {
                    skip[slot] = true;
                }
                order.retain(|&slot| !skip[slot]);
            }
            self.next_id += births.len() as u64;
            for x in births {
                let slot = if let Some(slot) = vacant.pop() {
                    self.particles[slot] = x;
                    slot
                } else {
                    self.particles.push(x);
                    self.particles.len() - 1
                };
                if reordered {
                    order.push(slot);
                }
            }
            if reordered {
                self.compact_independent(vacant, order);
            }
        }
        self.iteration += 1;
        Ok(())
    }
}
