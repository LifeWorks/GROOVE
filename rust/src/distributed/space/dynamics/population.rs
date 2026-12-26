//! Local source, sink and parent decisions. A child's ID depends on its
//! parent ID and the accepted set, independent of the current partition.
mod addition;
mod placement;
use super::*;
use crate::{
    reaction::{Parent, Pattern},
    simulation::population::{apply_delta, Observations},
};
use placement::{Placement, Trial, Trials};

#[derive(Default)]
pub(super) struct Population {
    pub(super) next: u64,
    pub(super) live: u64,
    created: Vec<u64>,
    removed: Vec<u64>,
}

// Every source or appended point keeps its own stream for wall
// rejections and later attempts after a collision on any layout.
fn sample_position(model: &Model, kind: usize, rng: &mut Stream) -> Vec3 {
    loop {
        let p = model.templates[kind].sample_center(model.size, || rng.uniform());
        if model
            .sphere_radius()
            .is_none_or(|r| crate::sphere::length(p) <= r)
        {
            return p;
        }
    }
}

pub(in crate::distributed::space) fn list(ids: &[u64]) -> String {
    if ids.is_empty() {
        return "-".into();
    }
    ids.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
}

fn count(obs: &mut Observations, label: &Option<String>, delta: i64) -> Result<()> {
    if let Some(key) = label {
        apply_delta(obs, key, delta)?;
    }
    Ok(())
}

fn matches(g: &Group, pattern: Pattern) -> bool {
    g.members.len() == 1
        && g.members[0].kind == pattern.kind
        && pattern.state.is_none_or(|s| g.state(0) == s)
}

// Exclusive birth prefix and global birth/removal totals by recursive
// doubling. Each round covers the next disjoint ranges on both sides.
// No rank collects the per-rank list or a global set of selected IDs.
// An impossible first placement cancels the whole update. Forward a
// one-byte failure in place of both counts for the rest of the scan.
// After each stride all ranks within that distance have the failure.
pub(in crate::distributed::space) fn scan<E: Exchange + ?Sized>(
    team: &mut E,
    local: [u64; 2],
    mut failed: bool,
) -> Result<(u64, u64, u64)> {
    let (rank, n) = (team.rank(), team.size());
    let mut left = local;
    let mut right = local;
    let mut stride = 1;
    while stride < n {
        let mut mail = Mail::new();
        if rank + stride < n {
            send(&mut mail, rank + stride, &left);
        }
        if rank >= stride {
            send(&mut mail, rank - stride, &right);
        }
        if failed {
            for packet in mail.values_mut() {
                *packet = vec![1];
            }
        }
        for (source, packet) in team.neighbors(mail.into_iter().collect())? {
            if packet == [1] {
                failed = true;
                continue;
            }
            let side = if source < rank { &mut left } else { &mut right };
            let mut data = &packet[..];
            for count in side {
                *count = count
                    .checked_add(take(&mut data)?)
                    .ok_or("inconsistent regional total")?;
            }
        }
        stride *= 2;
    }
    if failed {
        return Err("failed to place a child in the distributed domain".into());
    }
    Ok((
        left[0] - local[0],
        left[0] - local[0] + right[0],
        left[1] - local[1] + right[1],
    ))
}

// Both point and rigid target losses rank eligible IDs independently
// of the spatial layout. Route only candidates and selected IDs.
pub(in crate::distributed::space) fn select_excess<E: Exchange + ?Sized>(
    team: &mut E,
    seed: u32,
    step: u64,
    target: usize,
    eligible: impl Iterator<Item = u64>,
) -> Result<BTreeSet<u64>> {
    use super::super::regions::exchange;
    let mut retired = BTreeSet::new();
    // Partition by disjoint intervals of the random key. Each ID
    // has one decision owner and a tie is broken by its stable ID.
    let mut requests = Mail::new();
    for id in eligible {
        let key = removal_priority(seed, step, id);
        let owner = ((key as u128 * team.size() as u128) >> 64) as usize;
        put(requests.entry(owner).or_default(), id);
    }
    let mut pool = Vec::new();
    for (origin, batch) in exchange(team, requests)? {
        let mut ids = batch.as_slice();
        while !ids.is_empty() {
            let id = take(&mut ids)?;
            pool.push((removal_priority(seed, step, id), id, origin));
        }
    }
    let (prefix, total, _) = scan(team, [pool.len() as u64, 0], false)?;
    let excess = total.saturating_sub(target as u64);
    if excess == 0 {
        return Ok(retired);
    }
    pool.sort_unstable();
    let count = excess.saturating_sub(prefix).min(pool.len() as u64);
    let mut replies = Mail::new();
    for (_, id, origin) in pool.into_iter().take(count as usize) {
        put(replies.entry(origin).or_default(), id);
    }
    for (_, batch) in exchange(team, replies)? {
        let mut ids = batch.as_slice();
        while !ids.is_empty() {
            retired.insert(take(&mut ids)?);
        }
    }

    Ok(retired)
}

impl Population {
    pub(super) fn start(m: &Model) -> Option<Self> {
        let r = &m.rules;
        if r.sources.is_empty()
            && r.removal.is_empty()
            && !r.parents.active()
            && !r.pair.as_ref().is_some_and(|p| p.population.active())
        {
            return None;
        }
        let live = m.templates.iter().map(|t| t.copies as u64).sum();
        Some(Self {
            next: live,
            live,
            ..Self::default()
        })
    }

    pub(super) fn row(&self) -> String {
        format!(
            "\t{}\t{}\t{}",
            self.next,
            list(&self.created),
            list(&self.removed)
        )
    }

    fn allocate(&mut self, n: u64) -> Result<u64> {
        let first = self.next;
        self.next = first.checked_add(n).ok_or("point ID exhaustion")?;
        self.live = self.live.checked_add(n).ok_or("population limit reached")?;
        Ok(first)
    }

    // The selected parent IDs are unique. Assign each increasing ID range
    // to one rank. That rank sorts its selection, uses a prefix of the
    // per-range counts and returns just the new IDs to their owners.
    fn assign(
        &mut self,
        team: &mut dyn Exchange,
        parents: &BTreeMap<u64, usize>,
        enabled: bool,
        failed: bool,
    ) -> Result<BTreeMap<u64, u64>> {
        let mut sorted = BTreeMap::new();
        if enabled {
            let mut mail = Mail::new();
            for &id in parents.keys() {
                let bucket =
                    (u128::from(id) * team.size() as u128 / u128::from(self.next)) as usize;
                if bucket == team.rank() {
                    sorted.insert(id, team.rank());
                } else {
                    send(&mut mail, bucket, &[id]);
                }
            }
            for (src, packet) in team.neighbors(mail.into_iter().collect())? {
                let mut data = &packet[..];
                while !data.is_empty() {
                    if sorted.insert(take(&mut data)?, src).is_some() {
                        return Err("multiple owners of a selected parent".into());
                    }
                }
            }
        }
        let (prefix, births, deaths) = scan(
            team,
            [sorted.len() as u64, self.removed.len() as u64],
            failed,
        )?;
        self.live = self
            .live
            .checked_sub(deaths)
            .ok_or("inconsistent removal count")?;
        let first = self.allocate(births)? + prefix;
        let mut ids = BTreeMap::new();
        if enabled {
            let mut mail = Mail::new();
            for (i, (parent, owner)) in sorted.into_iter().enumerate() {
                let child = first + i as u64;
                if owner == team.rank() {
                    ids.insert(parent, child);
                } else {
                    send(&mut mail, owner, &[parent, child]);
                }
            }
            for (_, packet) in team.neighbors(mail.into_iter().collect())? {
                let mut data = &packet[..];
                while !data.is_empty() {
                    let parent = take(&mut data)?;
                    let id = take(&mut data)?;
                    if ids.insert(parent, id).is_some() {
                        return Err("repeated parent allocation".into());
                    }
                }
            }
            if !ids.keys().eq(parents.keys()) {
                return Err("incomplete parent allocation".into());
            }
        }
        Ok(ids)
    }
}

impl Dynamics<'_> {
    // A pending removal still counts as one endpoint of a split. If
    // the other endpoint conflicts, resolve restores the entire dimer.
    pub(super) fn commit_removals(
        &mut self,
        team: &mut dyn Exchange,
        splits: &BTreeMap<u64, u64>,
        pending: &BTreeMap<u64, Option<&str>>,
    ) -> Result<()> {
        let pop = self
            .population
            .as_mut()
            .ok_or("missing dynamic point counters")?;
        let mut n = 0;
        for (&id, &label) in pending {
            if splits.contains_key(&id) {
                if let Some(label) = label {
                    apply_delta(&mut self.switches, label, -1)?;
                }
                pop.removed.push(id);
                n += 1;
            }
        }
        let (_, _, total) = scan(team, [0, n], false)?;
        pop.live = pop
            .live
            .checked_sub(total)
            .ok_or("inconsistent coupled deaths")?;
        Ok(())
    }

    pub(super) fn edit_population(
        &mut self,
        team: &mut dyn Exchange,
        changes: &mut Changes,
    ) -> Result<BTreeSet<u64>> {
        let mut frozen = BTreeSet::new();
        let Some(pop) = &mut self.population else {
            return Ok(frozen);
        };
        let model = self.model;
        let rules = &model.rules;
        let mut stage = Population {
            next: pop.next,
            live: pop.live,
            ..Population::default()
        };
        let mut observations = self.switches.clone();
        let mut parents = BTreeMap::new();
        let stream = |id, index: usize, channel| {
            Stream::new(self.seed, self.step, id, index as u64, channel)
        };
        let sinks: Vec<_> = if let Some(pairs) = &rules.pair {
            pairs
                .population
                .deaths
                .iter()
                .zip(
                    pairs
                        .population
                        .serial
                        .iter()
                        .filter(|r| r.child.is_none())
                        .map(|r| (&r.observable, r.rate == -1.)),
                )
                .collect()
        } else {
            rules
                .removal
                .iter()
                .zip(
                    rules
                        .population_rows
                        .iter()
                        .filter(|r| r.source_radius.is_none())
                        .map(|r| (&r.observable, r.rate == -1.)),
                )
                .collect()
        };
        let edits = rules
            .pair
            .as_ref()
            .map_or(&rules.parents, |r| &r.population);
        let labels = edits
            .serial
            .iter()
            .filter(|r| r.child.is_some() && !r.parents.is_empty())
            .map(|r| &r.observable)
            .collect::<Vec<_>>();
        let mut retired = BTreeSet::new();
        for (i, (&(pattern, p), (label, target))) in sinks.into_iter().enumerate() {
            let eligible = self.domain.owned.iter().filter_map(|(&id, g)| {
                (!retired.contains(&id) && matches(g, pattern)).then_some(id)
            });
            let selected = if target {
                select_excess(
                    team,
                    self.seed,
                    self.step,
                    model.templates[pattern.kind].copies,
                    eligible,
                )?
            } else {
                eligible
                    .filter(|&id| stream(id, i, 5).uniform() < p)
                    .collect()
            };
            count(&mut observations, label, -(selected.len() as i64))?;
            retired.extend(selected);
        }
        stage.removed.extend(retired.iter().copied());
        for (&id, g) in &self.domain.owned {
            if retired.contains(&id) {
                continue;
            }
            for (i, rule) in edits.births.iter().enumerate() {
                let eligible = match rule.parent {
                    Parent::Free(pattern) => matches(g, pattern),
                    Parent::Bound(key) if g.members.len() == 2 => {
                        let mut pair = [g.key(0), g.key(1)];
                        pair.sort_unstable();
                        pair == key
                    }
                    _ => false,
                };
                if eligible && stream(id, i, 6).uniform() < rule.probability {
                    parents.insert(id, i);
                    break;
                }
            }
        }

        // Trial directions depend on the parent and rule only. Draw them
        // before allocation so even a remote failure uses the existing
        // prefix scan. Commit the assigned IDs after every owner succeeds.
        let mut planned = Vec::with_capacity(parents.len());
        let mut failed = false;
        for (&parent, &index) in &parents {
            let birth = &edits.births[index];
            let origin = &self.domain.owned[&parent];
            let child = (birth.child.kind, birth.child.state.unwrap_or(0));
            // A free parent excludes its own reactive child. No draw
            // can put a shorter creation shell outside that radius.
            if origin.members.len() == 1
                && self
                    .rules
                    .and_then(|r| r.get(origin.key(0), child))
                    .is_some_and(|r| r.kernel.overlaps(birth.radius))
            {
                failed = true;
                break;
            }
            let mut rng = stream(parent, index, 9);
            let Ok(p) = birth.place_with(
                model,
                ParticleId(pop.next),
                origin.anchor(),
                || rng.uniform(),
                |_| true,
            ) else {
                failed = true;
                break;
            };
            if origin.members.len() == 1 {
                frozen.insert(parent);
            }
            planned.push((Trial { parent, index, rng }, p.center));
        }

        let assigned = stage.assign(team, &parents, !edits.births.is_empty(), failed)?;
        let mut children = Vec::with_capacity(planned.len());
        let mut trials = BTreeMap::new();
        for (trial, position) in planned {
            let id = assigned[&trial.parent];
            let child = &edits.births[trial.index].child;
            children.push((
                Member {
                    id,
                    kind: child.kind,
                    position,
                },
                child.state.unwrap_or(0),
            ));
            count(&mut observations, labels[trial.index], 1)?;
            if rules.pair.is_some() {
                trials.insert(id, trial);
            }
        }

        // All ranks reproduce the same source count. Only one rank
        // generates each point. The normal refresh routes it by position.
        let sources = rules.sources.iter().zip(
            rules
                .population_rows
                .iter()
                .filter(|r| r.source_radius.is_some())
                .map(|r| (r.rate, &r.observable)),
        );
        let pair_sources = edits.sources.iter().zip(
            edits
                .serial
                .iter()
                .filter(|r| r.parents.is_empty())
                .map(|r| (r.rate, &r.observable)),
        );
        let mut returning = BTreeMap::new();
        if let Some(pair) = self.rules.filter(|_| {
            edits
                .serial
                .iter()
                .any(|r| r.parents.is_empty() && r.rate == -1.)
        }) {
            let mut released = Switches::default();
            for g in self.domain.owned.values().filter(|g| g.members.len() == 2) {
                if let Some(rule) = pair.selected_release(g, self.seed, self.step)? {
                    released.release(pair, g, rule, self.seed, self.step)?;
                    for point in &g.members {
                        if !released.removals.contains_key(&point.id) {
                            *returning.entry(point.kind).or_insert(0usize) += 1;
                        }
                    }
                }
            }
        }
        let mut free_trials = BTreeMap::new();
        for (index, (&(pattern, mean), (rate, label))) in sources.chain(pair_sources).enumerate() {
            let mut rng = stream(0, index, 7);
            let n = if rate == -1. {
                let free = self
                    .domain
                    .owned
                    .iter()
                    .filter(|(id, g)| {
                        !retired.contains(*id)
                            && g.members.len() == 1
                            && g.members[0].kind == pattern.kind
                    })
                    .count();
                let added = children
                    .iter()
                    .filter(|(p, _)| p.kind == pattern.kind)
                    .count();
                let released = returning.get(&pattern.kind).copied().unwrap_or(0);
                let (_, total, _) = scan(team, [(free + added + released) as u64, 0], false)?;
                model.templates[pattern.kind]
                    .copies
                    .saturating_sub(total as usize)
            } else {
                Rng::poisson_with(mean, || rng.uniform())
            };
            let first = stage.allocate(n as u64)?;
            for i in (team.rank()..n).step_by(team.size()) {
                let id = first + i as u64;
                let mut rng = stream(id, index, 8);
                let position = sample_position(model, pattern.kind, &mut rng);
                if self.rules.is_some() {
                    free_trials.insert(id, rng);
                }
                children.push((
                    Member {
                        id,
                        kind: pattern.kind,
                        position,
                    },
                    pattern.state.unwrap_or(0),
                ));
                count(&mut observations, label, 1)?;
            }
        }

        let removed = stage
            .removed
            .iter()
            .filter_map(|id| self.domain.owned.remove(id))
            .collect::<Vec<_>>();
        let clocks = self.transitions.0.iter().flatten().count();
        if clocks != 0 {
            changes
                .retired
                .extend(removed.iter().map(|g| g.members[0].kind));
        }
        for (point, state) in children {
            let mut child = Group::new(vec![point])?;
            child.clocks.resize(clocks, self.step);
            if self.stateful {
                child.states.push(state);
            }
            stage.created.push(point.id);
            frozen.insert(point.id);
            self.domain.owned.insert(point.id, child);
        }
        if let Some(reactions) = self.rules {
            if stage.next > pop.next {
                let mut placement = Placement {
                    model,
                    domain: &mut self.domain,
                    rules: reactions,
                    first: pop.next,
                    trials: Trials::Birth(trials, free_trials),
                };
                if let Err(error) = placement.resolve(team) {
                    self.domain.owned.retain(|&id, _| id < pop.next);
                    for g in removed {
                        self.domain.owned.insert(g.id(), g);
                    }
                    self.domain.halo(team)?;
                    return Err(error);
                }
                placement.freeze(team, &mut frozen)?;
            } else if stage.live != pop.live {
                self.domain.halo(team)?;
            }
        }
        *pop = stage;
        self.switches = observations;
        Ok(frozen)
    }
}
