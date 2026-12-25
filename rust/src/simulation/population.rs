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
    /// Count the shortest path per point and check all feasible full
    /// turns against the actual named and unobserved channels.
    pub(crate) fn validate_restored_counts(&self) -> Result<()> {
        if !self.model.tracks_plane_conversions() {
            return self.model.validate_observations(
                &self.sites.switches,
                self.iteration,
                self.population(),
                self.next_id,
            );
        }
        let assembly = self.model.assembly.as_ref().unwrap();
        let paths = assembly.plane_paths(&self.model.templates[0])?;
        let mut visits = vec![0u128; paths.edges];
        let mut turns = 0;
        for p in self.particles.iter().filter(|p| p.kind == 0) {
            let mut state = p.states[0];
            let initial = self.model.templates[0].initial_plane_state(p.id.0)?;
            let mut remaining = self.iteration;
            while state != initial {
                let (before, edge) = paths
                    .previous(initial, state)
                    .ok_or("unreachable plane state")?;
                remaining = remaining
                    .checked_sub(1)
                    .ok_or("plane conversion history exceeds elapsed steps")?;
                visits[edge] += 1;
                state = before;
            }
            if paths.previous(initial, initial).is_some() {
                // Each point can use any number of its remaining full
                // turns. Their sum covers every integer up to this bound.
                turns += u128::from(remaining / paths.cycle.len() as u64);
            }
        }
        if !plane_counts_possible(
            &visits,
            &self.sites.switches,
            &paths.channels,
            &paths.cycle,
            turns,
        ) {
            return Err("inconsistent plane conversion counts".into());
        }
        Ok(())
    }
}

/// Each full turn adds one visit to every edge on the cycle. The
/// named demands become easier to satisfy as the number of turns rises.
/// Once they fit, the remaining visits must all admit a silent channel.
/// Failure at this second stage means the mandatory named edges need
/// more counts than their labels can supply, also true at larger totals.
fn plane_counts_possible(
    visits: &[u128],
    observed: &Observations,
    channels: &[(usize, Option<&str>)],
    cycle: &[usize],
    max_turns: u128,
) -> bool {
    let mut lo = 0;
    let mut hi = max_turns;
    let mut totals = visits.to_vec();
    while lo <= hi {
        let n = lo + (hi - lo) / 2;
        for &e in cycle {
            totals[e] = visits[e] + n;
        }
        match assign_plane_counts(&totals, observed, channels) {
            Assignment::Complete => return true,
            Assignment::TooFew => lo = n + 1,
            Assignment::TooMany if n > 0 => hi = n - 1,
            _ => return false,
        }
    }
    false
}

enum Assignment {
    TooFew,
    TooMany,
    Complete,
    Invalid,
}

// Supply named channels first. Then allow the anonymous channel to
// reroute named assignments along residual edges, keeping their totals.
fn assign_plane_counts(
    terminal: &[u128],
    observed: &Observations,
    channels: &[(usize, Option<&str>)],
) -> Assignment {
    use std::collections::BTreeMap;

    let source = 0;
    let silent = observed.len() + 1;
    let states = silent + 1;
    let sink = states + terminal.len();
    let mut capacity = vec![BTreeMap::new(); sink + 1];
    let mut labels = BTreeMap::new();
    let mut remaining = terminal.iter().sum::<u128>();
    for (i, (name, &count)) in observed.iter().enumerate() {
        let Ok(count) = u128::try_from(count) else {
            return Assignment::Invalid;
        };
        let Some(rest) = remaining.checked_sub(count) else {
            return Assignment::TooFew;
        };
        remaining = rest;
        labels.insert(name.as_str(), i + 1);
        capacity[source].insert(i + 1, count);
    }
    for (i, &count) in terminal.iter().enumerate() {
        capacity[states + i].insert(sink, count);
    }
    for &(target, label) in channels {
        let node = match label {
            None => silent,
            Some(name) => match labels.get(name) {
                Some(&node) => node,
                None => return Assignment::Invalid,
            },
        };
        capacity[node].insert(states + target, terminal[target]);
    }
    if !assign_channels(&mut capacity, sink) {
        return Assignment::TooFew;
    }
    capacity[source].insert(silent, remaining);
    if assign_channels(&mut capacity, sink) {
        Assignment::Complete
    } else {
        Assignment::TooMany
    }
}

fn assign_channels(capacity: &mut [std::collections::BTreeMap<usize, u128>], sink: usize) -> bool {
    use std::collections::VecDeque;

    let source = 0;
    // A later label may need a state used by an earlier shared label.
    // Follow residual edges to reassign that flow to another target.
    while capacity[source].values().any(|&n| n > 0) {
        let mut parent = vec![None; sink + 1];
        parent[source] = Some(source);
        let mut queue = VecDeque::from([source]);
        while let Some(i) = queue.pop_front() {
            for (&j, &count) in &capacity[i] {
                if count > 0 && parent[j].is_none() {
                    parent[j] = Some(i);
                    queue.push_back(j);
                }
            }
            if parent[sink].is_some() {
                break;
            }
        }
        if parent[sink].is_none() {
            return false;
        }
        let mut amount = u128::MAX;
        let mut j = sink;
        while j != source {
            let i = parent[j].unwrap();
            amount = amount.min(capacity[i][&j]);
            j = i;
        }
        j = sink;
        while j != source {
            let i = parent[j].unwrap();
            *capacity[i].get_mut(&j).unwrap() -= amount;
            *capacity[j].entry(i).or_default() += amount;
            j = i;
        }
    }
    true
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

#[cfg(test)]
mod plane_tests {
    use super::{plane_counts_possible, Observations};
    use std::collections::BTreeSet;

    #[test]
    fn cycle_counts_match_every_labeling_through_three_full_turns() {
        // One extra visit to the first edge, and an unrelated visit
        // which competes for the same A counter. Enumerate histories
        // separately from the search over whole-cycle capacities.
        let labels = [Some("A"), Some("B"), None];
        for p in 1..8 {
            for q in 1..8 {
                let mut channels = vec![(2, Some("A"))];
                for (edge, mask) in [(0, p), (1, q)] {
                    for (i, label) in labels.into_iter().enumerate() {
                        if mask & (1 << i) != 0 {
                            channels.push((edge, label));
                        }
                    }
                }
                let mut counts = BTreeSet::from([(1i64, 0i64)]);
                let mut possible = BTreeSet::new();
                for step in 0..7 {
                    let mut next = BTreeSet::new();
                    for &(edge, label) in &channels {
                        if edge == step % 2 {
                            for &(a, b) in &counts {
                                next.insert((
                                    a + i64::from(label == Some("A")),
                                    b + i64::from(label == Some("B")),
                                ));
                            }
                        }
                    }
                    counts = next;
                    if step % 2 == 0 {
                        possible.extend(counts.iter().copied());
                    }
                }
                for a in 0..=9 {
                    for b in 0..=9 {
                        let observed = Observations::from([("A".into(), a), ("B".into(), b)]);
                        assert_eq!(
                            plane_counts_possible(&[1, 0, 1], &observed, &channels, &[0, 1], 3),
                            possible.contains(&(a, b)),
                            "P={p} Q={q} A={a} B={b}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn many_silent_turns_use_aggregate_counts() {
        let observed = Observations::from([("A".into(), 1_000_000_000_000)]);
        let channels = [(0, Some("A")), (1, None)];
        for (max, expected) in [
            (999_999_999_999, false),
            (1_000_000_000_000, true),
            (u128::from(u64::MAX), true),
        ] {
            assert_eq!(
                plane_counts_possible(&[0, 0], &observed, &channels, &[0, 1], max),
                expected
            );
        }
    }

    #[test]
    fn shared_and_silent_labels_match_every_two_target_assignment() {
        // Each state can be reached by any nonempty subset of A, B
        // and the unobserved channel. Enumerate the possibilities for
        // two P points and one Q point independently of the flow solver.
        let labels = [Some("A"), Some("B"), None];
        for p in 1..8 {
            for q in 1..8 {
                let mut allowed = Vec::new();
                let mut counts = BTreeSet::from([(0i64, 0i64)]);
                for (state, mask) in [(1, p), (1, p), (2, q)] {
                    let mut next = BTreeSet::new();
                    for (i, label) in labels.into_iter().enumerate() {
                        if mask & (1 << i) == 0 {
                            continue;
                        }
                        allowed.push((state, label));
                        for &(a, b) in &counts {
                            next.insert((a + i64::from(i == 0), b + i64::from(i == 1)));
                        }
                    }
                    counts = next;
                }
                for a in -1..=4 {
                    for b in -1..=4 {
                        let observed = Observations::from([("A".into(), a), ("B".into(), b)]);
                        assert_eq!(
                            plane_counts_possible(&[0, 2, 1], &observed, &allowed, &[], 0),
                            counts.contains(&(a, b)),
                            "P={p} Q={q} A={a} B={b}"
                        );
                    }
                }
            }
        }
    }
}
