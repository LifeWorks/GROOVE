//! Local source, sink and parent decisions. A child's ID depends on its
//! parent ID and the accepted set, independent of the current partition.
use super::*;
use crate::{
    reaction::{Parent, Pattern},
    simulation::population::{apply_delta, Observations},
};

#[derive(Default)]
pub(super) struct Population {
    pub(super) next: u64,
    pub(super) live: u64,
    created: Vec<u64>,
    removed: Vec<u64>,
}

fn list(ids: &[u64]) -> String {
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
fn scan(team: &mut dyn Exchange, local: [u64; 2]) -> Result<(u64, u64, u64)> {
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
        for (source, packet) in team.neighbors(mail.into_iter().collect())? {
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
    Ok((
        left[0] - local[0],
        left[0] - local[0] + right[0],
        left[1] - local[1] + right[1],
    ))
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
        let (prefix, births, deaths) =
            scan(team, [sorted.len() as u64, self.removed.len() as u64])?;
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
        let (_, _, total) = scan(team, [0, n])?;
        pop.live = pop
            .live
            .checked_sub(total)
            .ok_or("inconsistent coupled deaths")?;
        Ok(())
    }

    pub(super) fn edit_population(&mut self, team: &mut dyn Exchange) -> Result<BTreeSet<u64>> {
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
                        .map(|r| &r.observable),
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
                        .map(|r| &r.observable),
                )
                .collect()
        };
        'point: for (&id, g) in &self.domain.owned {
            for (i, &(&(pattern, p), label)) in sinks.iter().enumerate() {
                if matches(g, pattern) && stream(id, i, 5).uniform() < p {
                    stage.removed.push(id);
                    count(&mut observations, label, -1)?;
                    continue 'point;
                }
            }
            for (i, rule) in rules.parents.births.iter().enumerate() {
                let Parent::Free(pattern) = rule.parent else {
                    return Err("expected a free parent".into());
                };
                if matches(g, pattern) && stream(id, i, 6).uniform() < rule.probability {
                    parents.insert(id, i);
                    break;
                }
            }
        }

        let assigned = stage.assign(team, &parents, rules.parents.active())?;
        let mut children = Vec::new();
        for (parent, id) in assigned {
            let index = parents[&parent];
            let birth = &rules.parents.births[index];
            let mut rng = stream(parent, index, 9);
            let p = birth.place_with(
                model,
                ParticleId(id),
                self.domain.owned[&parent].anchor(),
                || rng.uniform(),
                |_| true,
            )?;
            children.push((
                Member {
                    id,
                    kind: p.kind,
                    position: p.center,
                },
                p.states[0],
            ));
            frozen.insert(parent);
            count(
                &mut observations,
                &rules.parents.serial[index].observable,
                1,
            )?;
        }

        // All ranks reproduce the same source count. Only one rank
        // generates each point. The normal refresh routes it by position.
        let sources = rules
            .population_rows
            .iter()
            .filter(|r| r.source_radius.is_some());
        for (index, (&(pattern, mean), row)) in rules.sources.iter().zip(sources).enumerate() {
            let mut rng = stream(0, index, 7);
            let n = Rng::poisson_with(mean, || rng.uniform());
            let first = stage.allocate(n as u64)?;
            for i in (team.rank()..n).step_by(team.size()) {
                let id = first + i as u64;
                let mut rng = stream(id, index, 8);
                let position = model.size.map(|s| s * rng.uniform() - s / 2.);
                children.push((
                    Member {
                        id,
                        kind: pattern.kind,
                        position,
                    },
                    pattern.state.unwrap_or(0),
                ));
                count(&mut observations, &row.observable, 1)?;
            }
        }

        for id in &stage.removed {
            self.domain.owned.remove(id);
        }
        for (point, state) in children {
            let mut child = Group::new(vec![point])?;
            if self.stateful {
                child.states.push(state);
            }
            stage.created.push(point.id);
            frozen.insert(point.id);
            self.domain.owned.insert(point.id, child);
        }
        if rules.pair.is_some() && stage.live != pop.live {
            self.domain.halo(team)?;
        }
        *pop = stage;
        self.switches = observations;
        Ok(frozen)
    }
}
