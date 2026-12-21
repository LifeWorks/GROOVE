//! One population update shared by serial motion and MPI replicas of
//! the removal pool. Coordinate movement occurs between sample and commit.
use super::{Model, Particle, ParticleId, Pattern, Result, Rng};

pub(crate) struct Update {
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
            for &(pattern, p) in &model.rules.removal {
                Self::select_removals(
                    order,
                    |i, pat| matches(&particles[i], pat),
                    &mut rng,
                    pattern,
                    p,
                    &mut vacant,
                    &mut skip,
                );
            }
            let mut id = next_id;
            for birth in &model.rules.parents.births {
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
            particles
                .try_reserve(births.len().saturating_sub(vacant.len()))
                .map_err(|e| e.to_string())?;
            *stream = rng;
        }
        Ok(Self {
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
