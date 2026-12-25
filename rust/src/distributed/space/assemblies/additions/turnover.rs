//! A free rigid body is retired by its owner before the region search.
//! Every rank obtains the same Poisson count. Exactly one rank places
//! each new ID. The count and the poses survive any regional replay.
use super::*;
use crate::distributed::space::dynamics::{body_births, remove_body};
use crate::simulation::population::apply_delta;

impl Assemblies<'_> {
    fn retire_free(&mut self) -> Vec<u64> {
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
            let matches = rules.body_sinks.get(&body.kind).is_none_or(|states| {
                states
                    .iter()
                    .zip(&body.states)
                    .all(|(expected, actual)| expected.is_none_or(|value| value == *actual))
            });
            if matches && remove_body(self.seed, self.step, part.id(), probability) {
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
        let removed = self.retire_free();
        let first = self.next_id;
        let mut end = first;
        let mut added = Vec::new();
        let mut local_counts = vec![0; self.model.templates.len()];
        self.source_counts.clear();
        for (order, &(pattern, mean)) in self.model.rules.sources.iter().enumerate() {
            let count = body_births(self.seed, self.step, order, mean);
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
