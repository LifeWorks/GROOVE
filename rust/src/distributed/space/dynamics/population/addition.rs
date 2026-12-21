//! Add one consecutive block of template IDs between spatial updates.
//! No process needs a copy of the full population or draws of other ranks.
use super::*;

impl<'a> Dynamics<'a> {
    pub(in super::super) fn extend(
        mut self,
        model: &'a Model,
        team: &mut dyn Exchange,
    ) -> Result<Self> {
        let Some(rules) = Self::validate(model)? else {
            return Err("distributed additions require bulk pair rules".into());
        };
        let first_kind = self.model.templates.len();
        let extra = &model.templates[first_kind..];
        let n = extra.iter().try_fold(0u64, |count, t| {
            count
                .checked_add(t.copies as u64)
                .ok_or("too many added points")
        })?;
        let first = if let Some(pop) = &mut self.population {
            pop.allocate(n)?
        } else {
            self.model.templates.iter().map(|t| t.copies as u64).sum()
        };
        let end = first.checked_add(n).ok_or("point ID exhaustion")?;
        self.additions.push(first);
        self.history_rates = self.history_rates.extend(self.model, model)?;
        self.model = model;
        self.rules = Some(rules);
        for label in Self::initial_counts(model).into_keys() {
            self.switches.entry(label).or_default();
        }
        let domain = &mut self.domain;
        domain.radius = rules.0.cutoff;
        if !self.stateful && Self::tracks_states(model) {
            self.stateful = true;
            for g in domain.owned.values_mut() {
                g.states.resize(g.members.len(), 0);
            }
        }

        // Each template group starts with its prescribed state. Assign
        // trials cyclically, then migrate accepted positions by grid cell.
        let mut draws = BTreeMap::new();
        let mut next = first;
        let size = team.size() as u64;
        for (kind, t) in model.templates.iter().enumerate().skip(first_kind) {
            for (copies, states) in &t.groups {
                let last = next + *copies as u64;
                let offset = (team.rank() as u64 + size - next % size) % size;
                for id in (next.saturating_add(offset)..last).step_by(team.size()) {
                    let mut rng = Stream::new(self.seed, self.step, id, kind as u64, 10);
                    let position = model.size.map(|s| s * rng.uniform() - s / 2.);
                    let mut g = Group::new(vec![Member { id, kind, position }])?;
                    if self.stateful {
                        g.states.push(states[0]);
                    }
                    domain.owned.insert(id, g);
                    draws.insert(id, rng);
                }
                next = last;
            }
        }
        if next != end {
            return Err("inconsistent added point count".into());
        }
        let mut placement = Placement {
            model,
            domain,
            rules,
            first,
            trials: Trials::Addition(draws),
        };
        placement.resolve(team)?;
        self.domain.refresh(team)?;
        Ok(self)
    }
}
