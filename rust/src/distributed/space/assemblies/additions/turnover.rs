//! A free rigid body is retired by its owner before the region search.
//! Every rank obtains the same Poisson count. Exactly one rank places
//! each new ID. The count and the poses survive any regional replay.
use super::*;
use crate::distributed::space::dynamics::{
    body_births, population_scan, removal_priority, remove_body,
};
use crate::simulation::population::apply_delta;

impl Assemblies<'_> {
    fn eligible(rules: &crate::reaction::Rules, piece: &Piece, kind: usize) -> bool {
        let body = &piece.particles[0];
        piece.edges.is_empty()
            && body.kind == kind
            && rules.body_sinks.get(&kind).is_none_or(|states| {
                states
                    .iter()
                    .zip(&body.states)
                    .all(|(expected, actual)| expected.is_none_or(|v| v == *actual))
            })
    }

    // A target belongs to the entire model. Choose excess free IDs in a
    // stable random order shared by all owners, before changing any shard.
    fn excess<E: Exchange + ?Sized>(&self, team: &mut E) -> Result<BTreeSet<u64>> {
        let mut retired = BTreeSet::new();
        for &kind in &self.model.rules.target_sinks {
            // Partition by disjoint intervals of the random key. Each ID
            // has one decision owner and a tie is broken by its stable ID.
            let mut requests = Mail::new();
            for piece in &self.local {
                if Self::eligible(&self.model.rules, piece, kind) {
                    let key = removal_priority(self.seed, self.step, piece.id());
                    let owner = ((key as u128 * team.size() as u128) >> 64) as usize;
                    put(requests.entry(owner).or_default(), piece.id());
                }
            }
            let mut pool = Vec::new();
            for (origin, batch) in exchange(team, requests)? {
                let mut ids = batch.as_slice();
                while !ids.is_empty() {
                    let id = take(&mut ids)?;
                    pool.push((removal_priority(self.seed, self.step, id), id, origin));
                }
            }
            let (prefix, total, _) = population_scan(team, [pool.len() as u64, 0], false)?;
            let excess = total.saturating_sub(self.model.templates[kind].copies as u64);
            if excess == 0 {
                continue;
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
        }
        Ok(retired)
    }

    fn deficit<E: Exchange + ?Sized>(&self, team: &mut E, kind: usize) -> Result<u64> {
        let local = self
            .local
            .iter()
            .filter(|p| p.edges.is_empty() && p.particles[0].kind == kind)
            .count() as u64;
        let (_, total, _) = population_scan(team, [local, 0], false)?;
        Ok((self.model.templates[kind].copies as u64).saturating_sub(total))
    }

    fn retire_free(&mut self, excess: &BTreeSet<u64>) -> Vec<u64> {
        let rules = &self.model.rules;
        if rules.removal.is_empty() {
            return Vec::new();
        }
        let mut retired = vec![0; self.model.templates.len()];
        self.local.retain(|part| {
            if !part.edges.is_empty() {
                return true;
            }
            let body = &part.particles[0];
            let Some(&(_, probability)) =
                rules.removal.iter().find(|(pat, _)| pat.kind == body.kind)
            else {
                return true;
            };
            let retire = if rules.target_sinks.contains(&body.kind) {
                excess.contains(&part.id())
            } else {
                Self::eligible(rules, part, body.kind)
                    && remove_body(self.seed, self.step, part.id(), probability)
            };
            if retire {
                self.removed_ids.push(part.id());
                retired[body.kind] += 1;
                false
            } else {
                true
            }
        });
        retired
    }

    fn birth_trials(&self, ranks: usize, kind: usize, first: u64, end: u64) -> Result<Vec<Piece>> {
        let states = self
            .model
            .rules
            .body_births
            .get(&kind)
            .cloned()
            .unwrap_or_else(|| vec![0; self.model.templates[kind].sites.len()]);
        let offset = (self.rank as u64 + ranks as u64 - first % ranks as u64) % ranks as u64;
        (first.saturating_add(offset)..end)
            .step_by(ranks)
            .map(|id| {
                let body = self.draw(id, kind, &states, 0)?;
                Ok(Piece::added(body, 0, self.step))
            })
            .collect()
    }

    pub(in crate::distributed::space::assemblies) fn edit_population<E: Exchange + ?Sized>(
        &mut self,
        team: &mut E,
    ) -> Result<(u64, u64)> {
        self.created_ids.clear();
        self.removed_ids.clear();
        let excess = self.excess(team)?;
        let removed = self.retire_free(&excess);
        let first = self.next_id;
        let mut end = first;
        let mut added = Vec::new();
        let mut local_counts = vec![0; self.model.templates.len()];
        self.source_counts.clear();
        for (order, &(pattern, mean)) in self.model.rules.sources.iter().enumerate() {
            let count = if self.model.rules.target_sources.contains(&pattern.kind) {
                self.deficit(team, pattern.kind)?
            } else {
                body_births(self.seed, self.step, order, mean)
            };
            self.source_counts.push(count);
            if count == 0 {
                continue;
            }
            let start = end;
            end = start
                .checked_add(count)
                .ok_or("rigid source ID exhaustion")?;
            let trials = self.birth_trials(team.size(), pattern.kind, start, end);
            let members = agreed(team, trials)?;
            local_counts[pattern.kind] = members.len() as i64;
            added.extend(members);
        }
        let created = added.len() as u64;
        if first != end {
            self.next_id = end;
            self.created_ids.extend(added.iter().map(Piece::id));
            self.place_batch(team, added, first)?;
        }
        for (_, label, kind, birth) in self.model.rules.population_observations() {
            let delta = if birth {
                local_counts[kind]
            } else {
                -(removed[kind] as i64)
            };
            apply_delta(&mut self.switches, label, delta)?;
        }
        Ok((created, removed.into_iter().sum()))
    }
}
