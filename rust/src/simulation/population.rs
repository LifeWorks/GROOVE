//! One population update shared by serial motion and MPI replicas of
//! the removal pool. Coordinate movement occurs between sample and commit.
use super::{Model, Particle, ParticleId, Pattern, Result, Rng};

pub(crate) type Observations = std::collections::BTreeMap<String, i64>;

pub(crate) fn apply_observations(counts: &mut Observations, changes: &Observations) -> Result<()> {
    for (name, &delta) in changes {
        apply_delta(counts, name, delta)?;
    }
    Ok(())
}

pub(crate) fn apply_delta(counts: &mut Observations, name: &str, delta: i64) -> Result<()> {
    let value = counts
        .get_mut(name)
        .ok_or("missing population observable")?;
    *value = value
        .checked_add(delta)
        .ok_or("population observable limit reached")?;
    Ok(())
}

impl crate::Simulation<'_> {
    /// Distinct catalysts can convert the same free point. Every point
    /// can be counted once, including if several rules share a label.
    pub(crate) fn validate_restored_counts(&self) -> Result<()> {
        if !self.model.tracks_plane_conversions() {
            return self.model.validate_observations(
                &self.sites.switches,
                self.iteration,
                self.population(),
                self.next_id,
            );
        }
        let products = &self.model.assembly.as_ref().unwrap().products;
        let all_observed = products
            .iter()
            .filter(|p| p.plane_target.is_some())
            .all(|p| p.observable.is_some());
        let mut terminal = vec![0i128; self.model.templates[0].sites[0].states.len()];
        for p in self
            .particles
            .iter()
            .filter(|p| p.kind == 0 && p.states[0] != 0)
        {
            terminal[p.states[0]] += 1;
        }
        let converted = terminal.iter().sum::<i128>();
        let total = self
            .sites
            .switches
            .values()
            .copied()
            .map(i128::from)
            .sum::<i128>();
        // A shared label can cover several targets. A terminal point
        // with just one possible label must contribute to that label.
        let mut eligible = vec![std::collections::BTreeSet::new(); terminal.len()];
        for p in products {
            if let Some(target) = p.plane_target {
                eligible[target].insert(p.observable.as_deref());
            }
        }
        for (label, &observed) in &self.sites.switches {
            let (mut required, mut possible) = (0i128, 0i128);
            for (labels, &count) in eligible.iter().zip(&terminal) {
                if labels.contains(&Some(label.as_str())) {
                    possible += count;
                    if labels.len() == 1 {
                        required += count;
                    }
                }
            }
            if !(required..=possible).contains(&i128::from(observed)) {
                return Err("inconsistent plane conversion counts".into());
            }
        }
        if total > converted || (all_observed && total != converted) {
            return Err("inconsistent plane conversion counts".into());
        }
        Ok(())
    }
}

impl Model {
    pub(crate) fn validate_observations(
        &self,
        saved: &Observations,
        iteration: u64,
        population: usize,
        allocated: u64,
    ) -> Result<()> {
        let initial = self.initial_switches();
        // Stock independent checkpoints restart their ID sequence at the
        // live slot count. Removed points could already have contributed
        // to every preceding sample, including when no points survive.
        // An implicit carrier supplies sites, never explicit body IDs.
        let initial_points = self
            .templates
            .iter()
            .filter(|t| !t.implicit)
            .map(|t| t.copies as u64)
            .sum::<u64>();
        let capacity = if self.independent_serial_ids() {
            allocated.max(initial_points)
        } else {
            allocated
        };
        let mut total = 0i128;
        let mut separate = true;
        for (name, &value) in saved {
            let delta = i128::from(value) - i128::from(initial[name]);
            let changes = self
                .rules
                .state_observations()
                .any(|(_, label, _, _)| label == name);
            let mut edits = self
                .rules
                .population_observations()
                .filter(|(_, label, _, _)| label == name)
                .peekable();
            if edits.peek().is_some() {
                // A removal label may be negative. A shared state and edit
                // label does not isolate the change in particle count.
                separate &= !changes;
                let supported =
                    (changes && delta > 0) || edits.any(|(_, _, _, birth)| birth == (delta > 0));
                if delta != 0 && (iteration == 0 || !supported) {
                    return Err("impossible population observable".into());
                }
                total += delta;
            } else if !changes
                || delta < 0
                || delta > i128::from(iteration.saturating_mul(capacity))
            {
                return Err("impossible state observable".into());
            }
        }
        if separate
            && self.rules.observes_population()
            && self.rules.population_observations().count()
                == self.rules.population_rows.len()
                    + self.rules.parents.serial.len()
                    + self
                        .rules
                        .pair
                        .as_ref()
                        .map_or(0, |p| p.population.serial.len())
            && total + i128::from(initial_points) != population as i128
        {
            return Err("population observable total mismatch".into());
        }
        Ok(())
    }
}

pub(crate) struct Update {
    pub observations: Observations,
    pub skip: Vec<bool>,
    pub vacant: Vec<usize>,
    pub births: Vec<Particle>,
}

impl Update {
    fn select_removals(
        order: &[usize],
        matches: impl Fn(usize, Pattern) -> bool,
        rng: &mut Rng,
        pattern: Pattern,
        p: f64,
        vacant: &mut Vec<usize>,
        skip: &mut [bool],
    ) {
        let pool: Vec<_> = (0..skip.len())
            .map(|i| order.get(i).copied().unwrap_or(i))
            .filter(|&slot| !skip[slot] && matches(slot, pattern))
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

    fn compact_independent<T>(
        particles: &mut Vec<T>,
        mut moved: impl FnMut(&T, usize),
        mut vacant: Vec<usize>,
        order: &mut Vec<usize>,
    ) {
        if !vacant.is_empty() {
            // Remove empty tails before filling the most recently vacated
            // slot. Inverse positions allow constant-time tail removal.
            let mut position = vec![usize::MAX; particles.len()];
            for (n, &slot) in vacant.iter().enumerate() {
                position[slot] = n;
            }
            while !vacant.is_empty() {
                let tail = particles.len() - 1;
                let n = position[tail];
                if n != usize::MAX {
                    particles.pop();
                    vacant.swap_remove(n);
                    if let Some(&slot) = vacant.get(n) {
                        position[slot] = n;
                    }
                } else {
                    let slot = vacant.pop().unwrap();
                    particles.swap_remove(slot);
                    position[slot] = usize::MAX;
                    moved(&particles[slot], slot);
                    // C++ re-appends a relocated monomer to its type list.
                    order.push(slot);
                }
            }
            order.retain(|&slot| slot < particles.len());
        }
        if order.is_sorted() {
            order.clear();
        }
    }

    pub fn sample<T>(
        model: &Model,
        particles: &mut Vec<T>,
        next_id: u64,
        order: &[usize],
        stream: &mut Rng,
        matches: impl Fn(&T, Pattern) -> bool,
        mut center: impl FnMut(&T) -> Result<[f64; 3]>,
    ) -> Result<Self> {
        let mut observations = Observations::new();
        let mut count = |label: &Option<String>, delta| {
            if let Some(name) = label {
                *observations.entry(name.clone()).or_default() += delta;
            }
        };
        let mut skip = vec![false; particles.len()];
        let mut vacant = vec![];
        let mut births = vec![];
        if !model.rules.sources.is_empty()
            || !model.rules.removal.is_empty()
            || model.rules.parents.active()
        {
            // Stage the random stream and births so an impossible placement
            // cannot consume IDs, remove survivors or lose the sampling order.
            let mut rng = stream.clone();
            let rules = &model.rules;
            for (&(pattern, p), row) in rules.removal.iter().zip(
                rules
                    .population_rows
                    .iter()
                    .filter(|r| r.source_radius.is_none()),
            ) {
                let before = vacant.len();
                Self::select_removals(
                    order,
                    |i, pat| matches(&particles[i], pat),
                    &mut rng,
                    pattern,
                    p,
                    &mut vacant,
                    &mut skip,
                );
                count(&row.observable, -((vacant.len() - before) as i64));
            }
            let mut id = next_id;
            for (birth, row) in rules.parents.births.iter().zip(&rules.parents.serial) {
                let crate::reaction::Parent::Free(pattern) = birth.parent else {
                    return Err("independent creation requires a free parent".into());
                };
                // The parent list follows live slot order, not the order
                // used for a removal draw. Skip parents selected by prior
                // channels, including a sink in this same step.
                let pool: Vec<_> = particles
                    .iter()
                    .enumerate()
                    .filter_map(|(i, p)| (!skip[i] && matches(p, pattern)).then_some(i))
                    .collect();
                let mut n = rng.binomial(pool.len(), birth.probability);
                count(&row.observable, n as i64);
                births.try_reserve(n).map_err(|e| e.to_string())?;
                while n > 0 {
                    let i = pool[(rng.uniform() * pool.len() as f64) as usize];
                    if skip[i] {
                        continue;
                    }
                    let origin = center(&particles[i])?;
                    births.push(birth.place(model, ParticleId(id), origin, &mut rng, |_| true)?);
                    id = id.checked_add(1).ok_or("particle ID exhaustion")?;
                    skip[i] = true;
                    n -= 1;
                }
            }
            for (&(pattern, mean), row) in rules.sources.iter().zip(
                rules
                    .population_rows
                    .iter()
                    .filter(|r| r.source_radius.is_some()),
            ) {
                let n = rng.poisson(mean);
                count(&row.observable, n as i64);
                births.try_reserve(n).map_err(|e| e.to_string())?;
                for _ in 0..n {
                    let mut x = Particle::place(ParticleId(id), pattern.kind, model, &mut rng)?;
                    id = id.checked_add(1).ok_or("particle ID exhaustion")?;
                    x.states[pattern.site] = pattern.state.unwrap_or(0);
                    births.push(x);
                }
            }
            particles
                .try_reserve(births.len().saturating_sub(vacant.len()))
                .map_err(|e| e.to_string())?;
            *stream = rng;
        }
        Ok(Self {
            observations,
            skip,
            vacant,
            births,
        })
    }

    pub fn commit<T>(
        self,
        particles: &mut Vec<T>,
        next_id: &mut u64,
        order: &mut Vec<usize>,
        mut insert: impl FnMut(Particle) -> T,
        moved: impl FnMut(&T, usize),
    ) {
        let Self {
            mut skip,
            mut vacant,
            births,
            ..
        } = self;
        if !vacant.is_empty() || !births.is_empty() {
            let reordered = !vacant.is_empty() || !order.is_empty();
            if !vacant.is_empty() {
                if order.is_empty() {
                    order.extend(0..particles.len());
                }
                // The skip mask also includes state changes, which keep
                // their slots and original rank in future removal pools.
                skip.fill(false);
                for &slot in &vacant {
                    skip[slot] = true;
                }
                order.retain(|&slot| !skip[slot]);
            }
            *next_id += births.len() as u64;
            for birth in births {
                let x = insert(birth);
                let slot = if let Some(slot) = vacant.pop() {
                    particles[slot] = x;
                    slot
                } else {
                    particles.push(x);
                    particles.len() - 1
                };
                if reordered {
                    order.push(slot);
                }
            }
            if reordered {
                Self::compact_independent(particles, moved, vacant, order);
            }
        }
    }
}
