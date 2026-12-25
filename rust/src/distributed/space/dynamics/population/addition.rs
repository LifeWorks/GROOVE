//! Add one consecutive block of template IDs between spatial updates.
//! No process needs a copy of the full population or draws of other ranks.
use super::*;

impl<'a> Dynamics<'a> {
    // A new axial pair can link two old kinds on different owners.
    // A spatial halo misses lines that are far apart along x. Send only
    // the distinct transverse coordinates of the second reactant, one
    // peer per round. The exchange occurs once at activation.
    fn check_resident_tracks(
        &self,
        model: &Model,
        added: &[crate::reaction::PairRule],
        team: &mut dyn Exchange,
    ) -> Result<()> {
        use crate::binding::{check_tracks, track_lines};
        let partners: BTreeSet<_> = added
            .iter()
            .filter_map(|rule| rule.track_range(model).map(|([_, b], _)| b))
            .collect();
        if partners.is_empty() {
            return Ok(());
        }
        let local = track_lines(
            model,
            self.domain
                .owned
                .values()
                .flat_map(|g| &g.members)
                .map(|p| (p.kind, p.position)),
        );
        let mut close = check_tracks(model, added, &local, &local).is_err();
        let mut packet = Vec::new();
        for k in partners {
            for &[y, z] in &local[k] {
                put(&mut packet, k as u64);
                put(&mut packet, y.to_bits());
                put(&mut packet, z.to_bits());
            }
        }
        let (rank, n) = (team.rank(), team.size());
        for offset in 1..n {
            let mut outgoing = Vec::new();
            if !packet.is_empty() {
                outgoing.push(((rank + offset) % n, packet.clone()));
            }
            for (_, bytes) in team.neighbors(outgoing)? {
                let mut data = bytes.as_slice();
                let mut remote = vec![Vec::new(); local.len()];
                // The sender has already sorted each list by y then z.
                while !data.is_empty() {
                    let k = take(&mut data)? as usize;
                    let y = f64::from_bits(take(&mut data)?);
                    let z = f64::from_bits(take(&mut data)?);
                    remote.get_mut(k).ok_or("unknown fiber kind")?.push([y, z]);
                }
                close |= check_tracks(model, added, &local, &remote).is_err();
            }
        }
        if team.gather(&[u8::from(close)])?.iter().any(|v| v == &[1]) {
            return Err("distinct fiber lines too close after addition, use --independent-fibers for separate tracks".into());
        }
        Ok(())
    }

    pub(in super::super) fn extend(
        mut self,
        model: &'a Model,
        team: &mut dyn Exchange,
    ) -> Result<Self> {
        let Some(rules) = Self::validate(model)? else {
            return Err("distributed additions require point pair rules".into());
        };
        let first_kind = self.model.templates.len();
        let extra = &model.templates[first_kind..];
        if !model.independent_fibers && extra.is_empty() {
            let existing = self.model.rules.pair.as_ref().unwrap().entries.len();
            self.check_resident_tracks(model, &rules.0.entries[existing..], team)?;
        }
        if !model.independent_fibers && extra.iter().any(|t| t.fiber) {
            // Appended promoters start on y=z=0. The parent already
            // checked all previous tracks. Only old-to-new axial rules
            // can introduce another nearby line in the legacy search.
            let mut cutoffs = vec![0_f64; first_kind];
            for rule in &rules.0.entries {
                if let Some(([a, b], cutoff)) = rule.track_range(model) {
                    if a.min(b) < first_kind && a.max(b) >= first_kind {
                        let limit = &mut cutoffs[a.min(b)];
                        *limit = limit.max(cutoff);
                    }
                }
            }
            let close = self
                .domain
                .owned
                .values()
                .flat_map(|g| &g.members)
                .any(|p| {
                    let [_, y, z] = p.position;
                    (y != 0. || z != 0.) && y.hypot(z) <= cutoffs[p.kind]
                });
            if team
                .gather(&[u8::from(close)])?
                .iter()
                .any(|flag| flag == &[1])
            {
                return Err("distinct fiber lines too close after addition, use --independent-fibers for separate tracks".into());
            }
        }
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
        if !extra.is_empty() {
            self.additions.push(first);
        }
        self.history_rates = self.history_rates.extend(self.model, model)?;
        let mut clocks = 0;
        if model.point_transitions() {
            let mut next = Self::tables(model);
            for table in next.0.iter_mut().skip(first_kind).flatten() {
                table.last = self.step;
            }
            for (dest, src) in next.0.iter_mut().zip(self.transitions.0.drain(..)) {
                *dest = src;
            }
            clocks = next.0.iter().flatten().count();
            let old_clocks = next.0[..first_kind].iter().flatten().count();
            for g in self.domain.owned.values_mut() {
                // An independent parent can first acquire a pair rule
                // during this addition. Its existing clocks start at 0.
                g.clocks.resize(old_clocks, 0);
                g.clocks.resize(clocks, self.step);
            }
            self.transitions = next;
        }
        self.model = model;
        self.rules = Some(rules);
        for (label, initial) in Self::initial_counts(model) {
            // Only one owner contributes a new label's copy baseline.
            let count = if team.rank() == 0 { initial } else { 0 };
            self.switches.entry(label).or_insert(count);
        }
        let domain = &mut self.domain;
        domain.radius = rules.0.cutoff;
        if !self.stateful && Self::tracks_states(model) {
            self.stateful = true;
            for g in domain.owned.values_mut() {
                g.states.resize(g.members.len(), 0);
            }
        }

        if extra.is_empty() {
            // A new product can enlarge the halo. No particle is placed
            // or moved. Like the serial reader, reject an already
            // overlapping pair of free sites under the new rules.
            domain.refresh(team)?;
            let conflict = domain
                .contacts(model.workers.as_deref())?
                .into_iter()
                .any(|c| {
                    let a = domain.sites[&c.a.particle.0];
                    let b = domain.sites[&c.b.particle.0];
                    a.free
                        && b.free
                        && rules
                            .contact(a, b)
                            .is_some_and(|r| r.kernel.overlaps(c.distance))
                });
            if team
                .gather(&[u8::from(conflict)])?
                .iter()
                .any(|flag| flag == &[1])
            {
                return Err("overlapping free pair".into());
            }
            return Ok(self);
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
                    let position = sample_position(model, kind, &mut rng);
                    let mut g = Group::new(vec![Member { id, kind, position }])?;
                    g.clocks.resize(clocks, self.step);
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
