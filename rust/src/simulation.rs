pub(crate) mod population;
use crate::{
    complex::Complexes,
    input::{Template, Vec3},
    math::{euler, reflect, rotate, Rng},
    reaction::Pattern,
    Model, ParticleId, Result,
};

impl Template {
    // The number and order of draws here also define placement on restart.
    pub(crate) fn sample_center(&self, size: Vec3, mut uniform: impl FnMut() -> f64) -> Vec3 {
        let mut draw = |width| width * uniform() - width / 2.;
        if self.fiber {
            [draw(size[0]), 0., 0.]
        } else if self.planar {
            [draw(size[0]), draw(size[1]), -size[2] / 2.]
        } else {
            size.map(draw)
        }
    }
}

#[derive(Clone)]
pub(crate) struct Particle {
    pub id: ParticleId,
    pub kind: usize,
    pub center: Vec3,
    pub offsets: Vec<Vec3>,
    pub states: Vec<usize>,
}

// A committed step can reuse its previous particle rows for the next
// proposal. A simulation copy or checkpoint starts without any old rows.
#[derive(Default)]
pub(crate) struct TrialParticles(Vec<Particle>);

impl Clone for TrialParticles {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl TrialParticles {
    fn prepare(&mut self, source: &[Particle]) -> Vec<Particle> {
        let mut rows = std::mem::take(&mut self.0);
        rows.truncate(source.len());
        // Births, deletion and transmission can change every field in a slot.
        for (dst, src) in rows.iter_mut().zip(source) {
            let Particle {
                id,
                kind,
                center,
                offsets,
                states,
            } = src;
            dst.id = *id;
            dst.kind = *kind;
            dst.center = *center;
            dst.offsets.clone_from(offsets);
            dst.states.clone_from(states);
        }
        rows.extend_from_slice(&source[rows.len()..]);
        rows
    }
}

// Sample in global slot order. Store work only for particles owned by
// this rank. The serial path needs no proposal buffer.
pub(crate) struct Motions<'a> {
    model: &'a Model,
    pending: Option<Vec<Option<(Vec3, Vec3)>>>,
}

impl<'a> Motions<'a> {
    pub(crate) fn new(model: &'a Model, count: usize) -> Self {
        Self {
            model,
            pending: model.workers.as_ref().map(|_| vec![None; count]),
        }
    }

    pub(crate) fn push(
        &mut self,
        slot: usize,
        p: &mut Particle,
        motion: (Vec3, Vec3),
    ) -> Result<()> {
        if let Some(proposals) = &mut self.pending {
            proposals[slot] = Some(motion);
            Ok(())
        } else {
            p.apply_bulk(self.model, motion)
        }
    }

    pub(crate) fn finish(self, particles: &mut [Particle]) -> Result<()> {
        if let (Some(pool), Some(proposals)) = (self.model.workers.as_deref(), self.pending) {
            if proposals.len() != particles.len() {
                return Err("wrong motion batch length".into());
            }
            crate::workers::chunks(pool, particles, |start, chunk| {
                for (p, proposal) in chunk.iter_mut().zip(&proposals[start..]) {
                    if let Some(motion) = *proposal {
                        p.apply_bulk(self.model, motion)?;
                    }
                }
                Ok(())
            })?;
        }
        Ok(())
    }
}

pub(crate) fn sample_motion(t: &Template, dt: f64, rng: &mut Rng) -> (Vec3, Vec3) {
    (rng.displacement(t.d, dt), rng.displacement(t.dr, dt))
}

impl Model {
    pub(crate) fn change_state(&self, kind: usize, states: &mut [usize], rng: &mut Rng) -> bool {
        self.change_free_state(kind, states, rng, |_| true)
    }
    pub(crate) fn change_free_state(
        &self,
        kind: usize,
        states: &mut [usize],
        rng: &mut Rng,
        free: impl Fn(usize) -> bool,
    ) -> bool {
        self.selected_change(kind, states, || rng.uniform(), free)
            .is_some()
    }

    pub(crate) fn initial_contacts(&self) -> std::collections::BTreeMap<String, i64> {
        self.rules
            .pair
            .iter()
            .flat_map(|p| &p.entries)
            .filter(|rule| rule.state_product.is_some())
            .filter_map(|rule| Some((rule.observable.clone()?, 0)))
            .collect()
    }

    pub(crate) fn initial_switches(&self) -> std::collections::BTreeMap<String, i64> {
        // Preserve each old counter's first declaration. A new label
        // may belong to a free change on a previously declared type.
        let parent = self.rules.pair.as_ref().and(self.before_add.as_deref());
        let mut counts = parent.map(Self::initial_switches).unwrap_or_default();
        if self.tracks_plane_conversions() {
            let products = &self.assembly.as_ref().unwrap().products;
            for product in products.iter().filter(|p| p.contact_change.is_some()) {
                if let Some(label) = &product.observable {
                    counts.insert(label.clone(), 0);
                }
            }
            return counts;
        }
        let mut observations = self
            .rules
            .population_observations()
            .map(|(line, name, kind, _)| (line, name, kind, true))
            .chain(self.rules.state_observations())
            .collect::<Vec<_>>();
        observations.sort_by_key(|r| r.0);
        for (line, name, kind, initial_copies) in observations {
            // A bond or contact rule may have declared the label first.
            // Its contribution is accumulated separately from the edits.
            let pair_first = self.rules.pair.as_ref().is_some_and(|p| {
                p.entries
                    .iter()
                    .any(|rule| rule.line < line && rule.observable.as_deref() == Some(name))
            });
            let product_first = self.assembly.as_ref().is_some_and(|a| {
                a.products
                    .iter()
                    .any(|rule| rule.line < line && rule.observable.as_deref() == Some(name))
            });
            // The first declaration sets a shared counter. A return to
            // state zero starts at the original type's copy count.
            counts.entry(name.to_owned()).or_insert(
                if !pair_first && !product_first && initial_copies {
                    self.templates[kind].copies as i64
                } else {
                    0
                },
            );
        }
        for label in self.bulk_contact_labels() {
            counts.entry(label.to_owned()).or_default();
        }
        counts
    }

    pub(crate) fn counted_change(
        &self,
        kind: usize,
        states: &mut [usize],
        rng: &mut Rng,
        counts: &mut std::collections::BTreeMap<String, i64>,
    ) -> Result<bool> {
        let Some(change) = self.selected_change(kind, states, || rng.uniform(), |_| true) else {
            return Ok(false);
        };
        if let Some(label) = &change.observable {
            let count = counts.get_mut(label).ok_or("missing switch counter")?;
            *count = count.checked_add(1).ok_or("switch counter exhausted")?;
        }
        Ok(true)
    }

    pub(crate) fn selected_change(
        &self,
        kind: usize,
        states: &mut [usize],
        mut uniform: impl FnMut() -> f64,
        free: impl Fn(usize) -> bool,
    ) -> Option<&crate::reaction::StateChange> {
        // The serial solver tries stateful interfaces in template order
        // and stops after one success. Keep the reaction table in input
        // order for C++ reaction IDs and draw only for a matching rule.
        for site in 0..states.len() {
            for change in &self.rules.changes {
                let from = change.from;
                if kind != from.kind
                    || site != from.site
                    || !free(site)
                    || from.state != Some(states[site])
                {
                    continue;
                }
                // find_which_state_change_reaction retains the last matching
                // row. Even a zero rate consumes this site's single draw.
                let selected = change.rates.iter().rev().find(|rate| {
                    rate.conditions
                        .iter()
                        .all(|p| free(p.site) && p.state == Some(states[p.site]))
                });
                if selected.is_some_and(|rate| uniform() < rate.probability) {
                    states[site] = change.to;
                    return Some(change);
                }
            }
        }
        None
    }
}

impl Particle {
    // Single-site contact rules use the interface. An axial promoter can
    // have a fixed lever arm even though its rotational diffusion is zero.
    pub(crate) fn contact_position(&self) -> Vec3 {
        std::array::from_fn(|axis| self.center[axis] + self.offsets[0][axis])
    }

    // A motion retry starts at the old pose, after any free site changes
    // and their observable increments have already been accepted.
    pub(crate) fn restore_pose(&mut self, start: &Self) {
        self.center = start.center;
        self.offsets.clone_from(&start.offsets);
    }

    pub(crate) fn place(id: ParticleId, kind: usize, model: &Model, rng: &mut Rng) -> Result<Self> {
        for _ in 0..1024 {
            let p = Self::create(id, kind, model, rng)?;
            if (!model.templates[kind].fiber || p.inside(model.size))
                && model
                    .sphere_radius()
                    .is_none_or(|r| crate::sphere::inside(&p, r))
            {
                return Ok(p);
            }
        }
        Err(if model.templates[kind].fiber {
            "axial placement failed"
        } else {
            "spherical placement failed"
        }
        .into())
    }

    pub(crate) fn optimized_offsets(t: &Template, center: Vec3, rng: &mut Rng) -> Vec<Vec3> {
        let q = rng.uniform_rotation();
        t.sites
            .iter()
            .map(|site| {
                // Rotate all sites around the same sampled or supplied center.
                let local = std::array::from_fn(|k| (center[k] + site.offset[k]) - center[k]);
                let rotated = rotate(q, local);
                std::array::from_fn(|k| (center[k] + rotated[k]) - center[k])
            })
            .collect()
    }

    pub(crate) fn create(
        id: ParticleId,
        kind: usize,
        model: &Model,
        rng: &mut Rng,
    ) -> Result<Self> {
        let t = &model.templates[kind];
        let size = model.size;
        if t.fiber || t.planar {
            return Ok(Self {
                id,
                kind,
                center: t.sample_center(size, || rng.uniform()),
                offsets: vec![t.sites[0].offset],
                states: vec![0],
            });
        }
        for _ in 0..1024 {
            let center = t.sample_center(size, || rng.uniform());
            if model
                .compartment
                .as_ref()
                .is_some_and(|c| !c.accepts(kind, center))
            {
                continue;
            }
            let offsets = if model.optimized {
                Self::optimized_offsets(t, center, rng)
            } else if model.serial_rod_pose(kind) {
                // The serial catalyst is rotated about its sampled center,
                // before translation to any supplied contact coordinates.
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
            && ((model.templates[self.kind].planar && self.center[2] != -0.5 * model.size[2])
                || self.offsets != [[0.; 3]])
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
        self.apply_bulk(
            model,
            sample_motion(&model.templates[self.kind], model.dt, rng),
        )
    }

    pub(crate) fn apply_bulk(
        &mut self,
        model: &Model,
        (delta, angles): (Vec3, Vec3),
    ) -> Result<()> {
        if let Some(radius) = model.sphere_radius() {
            crate::sphere::move_free(self, delta, angles, radius)
        } else {
            self.move_box(model.size, delta, angles)
        }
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
    // A serial restart can specify a new timestep without changing
    // the elapsed seconds of the already completed iterations.
    pub(crate) time_origin: TimeOrigin,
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
pub(crate) type TimeOrigin = Option<(u64, f64)>;

pub(crate) fn elapsed_seconds(model: &Model, step: u64, origin: TimeOrigin) -> f64 {
    let (start, elapsed) = origin.unwrap_or((0, 0.));
    (step - start) as f64 * model.dt * 1e-6 + elapsed
}

pub(crate) fn check_origin(
    model: &Model,
    current: u64,
    step: u64,
    seconds: f64,
) -> Result<TimeOrigin> {
    if step > current
        || current > model.last_iteration()
        || seconds < 0.
        || !(seconds + (model.last_iteration() - step) as f64 * model.dt * 1e-6).is_finite()
    {
        return Err("invalid restart time origin".into());
    }
    Ok((seconds != step as f64 * model.dt * 1e-6).then_some((step, seconds)))
}

impl<'a> Simulation<'a> {
    pub(crate) fn stage_particles(&mut self) -> Vec<Particle> {
        self.sites.trial_particles.prepare(&self.particles)
    }

    pub(crate) fn commit_trial(&mut self, mut trial: Self) {
        trial.sites.trial_particles.0 = std::mem::take(&mut self.particles);
        *self = trial;
    }

    /// Initialize a new simulation at iteration 0.
    pub fn new(model: &'a Model, seed: u32) -> Result<Self> {
        Self::placed(model, seed, None)
    }

    pub(crate) fn placed(
        model: &'a Model,
        seed: u32,
        supplied: Option<Vec<Vec<Vec3>>>,
    ) -> Result<Self> {
        if model.before_add.is_some() || model.before_rates.is_some() {
            return Err("an add file requires a restart".into());
        }
        let mut rng = Rng::new(seed);
        let mut carrier = None;
        let mut particles = Vec::new();
        for (kind, t) in model.templates.iter().enumerate() {
            if t.implicit {
                if model.initial_rod_carrier() {
                    carrier = Some(crate::angles::rod::Carrier::sample(model, &mut rng)?);
                } else if let Some(r) = model.sphere_radius() {
                    crate::sphere::carrier(r, &mut rng)?;
                } else {
                    // Other planar models still sample both initial coordinates.
                    rng.uniform();
                    rng.uniform();
                }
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
                switches: model.initial_switches(),
                contact_counts: model.initial_contacts(),
                ..Default::default()
            },
            removal_order: Vec::new(),
            time_origin: None,
            bond_changes: Vec::new(),
            history: Default::default(),
            associations: Default::default(),
        };
        if model.uses_implicit_surface() {
            sim.sites.attached = vec![false; sim.population()];
        }
        if let Some(rule) = &model.rules.pair {
            sim.place_points(rule, &[])?;
            if model.point_transitions() {
                sim.sites.transitions =
                    crate::transitions::Transitions::new(model, sim.population());
            }
        }
        if let Some(rule) = &model.assembly {
            sim.place_sites(rule, &[])?;
        }
        if model.single_fixed_rod() {
            sim.place_single_carrier(None)?;
        }
        if let Some(centers) = supplied {
            sim.translate_centers(centers)?;
        }
        // With a fresh -f the original reads fromRestart only after
        // choosing the construction path. The optional stream replaces
        // the seed's remaining draws after all placement, including -c.
        if model.initial_stream {
            let path = std::path::Path::new("rng_state");
            if path.try_exists().map_err(|e| e.to_string())? {
                sim.rng = Rng::read_gsl(path)?;
            } else {
                eprintln!(
                    "warning: fromRestart requested without rng_state, retaining the seeded stream"
                );
            }
        }
        Ok(sim)
    }
    /// Current absolute iteration, including any steps before a restart.
    pub fn iteration(&self) -> u64 {
        self.iteration
    }
    /// Elapsed seconds at the current iteration, including prior run segments.
    pub fn time_seconds(&self) -> f64 {
        elapsed_seconds(self.model, self.iteration, self.time_origin)
    }

    pub(crate) fn set_time_origin(&mut self, step: u64, seconds: f64) -> Result<()> {
        self.time_origin = check_origin(self.model, self.iteration, step, seconds)?;
        Ok(())
    }

    /// Current centers in nm, keyed by persistent particle ID.
    pub fn particle_centers(&self) -> impl Iterator<Item = (ParticleId, [f64; 3])> + '_ {
        self.typed_centers().map(|(id, _, point)| (id, point))
    }

    /// Live particle ID, current template index and center in nm.
    /// A compartment transfer changes the template while preserving the ID.
    pub fn typed_centers(&self) -> impl Iterator<Item = (ParticleId, usize, [f64; 3])> + '_ {
        self.particles.iter().map(|p| (p.id, p.kind, p.center))
    }

    /// State indices in template site order, keyed by persistent particle ID.
    /// An unlabelled site has index zero.
    pub fn particle_states(&self) -> impl Iterator<Item = (ParticleId, &[usize])> + '_ {
        self.particles.iter().map(|p| (p.id, p.states.as_slice()))
    }

    /// Live particle count.
    pub fn population(&self) -> usize {
        self.particles.len()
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
            return self.step_pair(rule, Self::free_pair_contacts);
        }
        if let Some(rule) = &model.assembly {
            return self.step_sites(rule, Self::assembly_candidates);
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
        self.move_owned(skip, None)
    }

    // Ranks consume proposals in the same order even for remote particles.
    // Only owners apply transforms. No worker draws random numbers.
    pub(crate) fn move_owned(&mut self, skip: &[bool], local: Option<&[bool]>) -> Result<()> {
        let model = self.model;
        let owned = |i: usize| local.is_none_or(|mask| mask[i]);
        let mut motions = Motions::new(model, self.particles.len());
        for (i, p) in self.particles.iter_mut().enumerate() {
            if skip[i] || self.complexes.linked(p.id) {
                continue;
            }
            let motion = sample_motion(&model.templates[p.kind], model.dt, &mut self.rng);
            if owned(i) {
                motions.push(i, p, motion)?;
            }
        }
        motions.finish(&mut self.particles)?;
        for group in &self.complexes.groups {
            crate::rigid::propagate_owned(
                model,
                &mut self.particles,
                group,
                &mut self.rng,
                owned(group[0]),
            )?;
        }
        Ok(())
    }

    pub(crate) fn step_independent(
        &mut self,
        motion: impl FnOnce(&mut Self, &[bool]) -> Result<()>,
    ) -> Result<()> {
        let model = self.model;
        let mut update = population::Update::sample(
            model,
            &mut self.particles,
            self.next_id,
            &self.removal_order,
            &mut self.rng,
            Particle::matches,
            |p| Ok(p.center),
        )?;
        let skip = &mut update.skip;
        // New particles do not change state or move in their creation step.
        // Wait to install them until all surviving particles have moved.
        if !model.rules.changes.is_empty() {
            for (i, x) in self.particles.iter_mut().enumerate() {
                if skip[i] {
                    continue;
                }
                skip[i] = model.counted_change(
                    x.kind,
                    &mut x.states,
                    &mut self.rng,
                    &mut self.sites.switches,
                )?;
            }
        }

        motion(self, skip)?;
        population::apply_observations(&mut self.sites.switches, &update.observations)?;
        self.sites.point_slots.frame = update.commit(
            &mut self.particles,
            &mut self.next_id,
            &mut self.removal_order,
            |p| p,
            |p, slot| self.complexes.moved(p.id, slot),
        );
        self.iteration += 1;
        Ok(())
    }
}
