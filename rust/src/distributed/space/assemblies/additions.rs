//! Append soluble templates without bringing all parent shards to one rank.
//! New IDs are contiguous in file order. Placement draws depend on the
//! absolute step, new ID and trial, independently of the current owner.
mod turnover;

use super::super::dynamics::added_body_seed;
use super::*;
use crate::spatial::distance;

// Placement errors can be local to one owner. Finish the decision before
// starting a migration, including on ranks that received no new members.
fn agreed<T, E: Exchange + ?Sized>(team: &mut E, local: Result<T>) -> Result<T> {
    if any(team, local.is_err())? {
        return Err(local
            .err()
            .unwrap_or_else(|| "rigid placement failed on another owner".into()));
    }
    local
}

impl<'a> Assemblies<'a> {
    fn draw(&self, id: u64, kind: usize, states: &[usize], trial: u64) -> Result<Particle> {
        let seed = added_body_seed(self.seed, self.step, id, trial);
        let mut p = Particle::place(ParticleId(id), kind, self.model, &mut Rng::new(seed))?;
        p.states.copy_from_slice(states);
        Ok(p)
    }

    fn draw_batch(&self, first: usize, clocks: usize, ranks: usize) -> Result<(u64, Vec<Piece>)> {
        let mut next = self.next_id;
        let mut added = Vec::new();
        for (kind, template) in self.model.templates.iter().enumerate().skip(first) {
            let start = next;
            for (count, states) in &template.groups {
                let end = next
                    .checked_add(*count as u64)
                    .ok_or("too many added rigid bodies")?;
                let offset = (self.rank as u64 + ranks as u64 - next % ranks as u64) % ranks as u64;
                for id in (next.saturating_add(offset)..end).step_by(ranks) {
                    let p = self.draw(id, kind, states, 0)?;
                    added.push(Piece::added(p, clocks, self.step));
                }
                next = end;
            }
            if next - start != template.copies as u64 {
                return Err("inconsistent added rigid body count".into());
            }
        }
        Ok((next, added))
    }

    // All old poses and bonds are fixed. A new site can displace only
    // the higher ID. Redraw that member once even if several sites clash.
    fn retry_batch(&self, regions: &mut Regions, first_id: u64, trial: u64) -> Result<bool> {
        let rule = self.model.assembly.as_ref().unwrap();
        let mut changed = false;
        for parts in regions.values_mut() {
            if parts.len() < 2 || parts.last().is_none_or(|p| p.id() < first_id) {
                continue;
            }
            // An encounter's other endpoint can lie beyond this static
            // region. Retain histories in the original pieces unchanged.
            let seed = assembly_seed(self.seed, self.step, parts[0].id());
            let mut sim = piece::configuration(self.model, self.step, self.next_id, seed, parts)?;
            if !self.model.rules.body_births.is_empty() && !sim.complexes.dynamic_bonds.is_empty() {
                sim.preview_body_releases()?;
            }
            let mut redraw = BTreeSet::new();
            for c in sim.assembly_contacts(rule.radius)? {
                let id = c.a.particle.0.max(c.b.particle.0);
                if id < first_id {
                    continue;
                }
                if let Some(product) = rule.lookup(&sim, [c.a, c.b]) {
                    if distance(sim.position(c.a), sim.position(c.b)) < product.radius {
                        redraw.insert(id);
                    }
                }
            }
            for part in parts.iter_mut().filter(|p| redraw.contains(&p.id())) {
                let p = &part.particles[0];
                part.particles[0] = self.draw(p.id.0, p.kind, &p.states, trial)?;
                changed = true;
            }
        }
        Ok(changed)
    }

    // A new free transition can introduce a label even if there are no
    // new templates. Each shard stores a contribution to the global
    // total. Apply a label's initial value once and retain older counts.
    pub(super) fn install_child(&mut self, child: &'a Model) {
        // Only the first transition to separate observation counters
        // needs the per-owner contribution from the old product state.
        if child.tracks_plane_conversions() {
            if let Some((label, count)) = self
                .model
                .plane_observation(self.local.iter().flat_map(|part| &part.particles))
            {
                self.switches.insert(label.to_owned(), count);
            }
        }
        self.model = child;
        for (label, value) in child.initial_switches() {
            self.switches
                .entry(label)
                .or_insert(if self.rank == 0 { value } else { 0 });
        }
    }

    pub(super) fn append_templates<E: Exchange + ?Sized>(
        &mut self,
        team: &mut E,
        child: &'a Model,
    ) -> Result<()> {
        let first_kind = self.model.templates.len();
        let first_id = self.next_id;
        if self.model.bulk_population() {
            self.batch_starts.push(first_id);
        }
        let old_clocks = self.transitions.0.iter().flatten().count();
        // New conditions on a resident product can change the selected
        // rate. Keep the original writer until after the first step.
        if !child.extends_body_rates() && self.history_model.fingerprint == self.model.fingerprint {
            self.history_model = child;
        }
        self.install_child(child);
        for mut entry in Transitions::new(child, 0).0.into_iter().skip(first_kind) {
            if let Some(table) = &mut entry {
                table.last = self.step;
            }
            self.transitions.0.push(entry);
        }
        let clocks = self.transitions.0.iter().flatten().count();
        let batch = self.draw_batch(first_kind, clocks, team.size());
        let (end, added) = agreed(team, batch)?;
        self.next_id = end;
        for p in &mut self.local {
            p.extend_clocks(old_clocks, clocks, self.step);
        }
        self.place_batch(team, added, first_id)
    }

    fn place_batch<E: Exchange + ?Sized>(
        &mut self,
        team: &mut E,
        mut added: Vec<Piece>,
        first_id: u64,
    ) -> Result<()> {
        added.append(&mut self.local);
        self.local = self.redistribute(team, added, self.step)?;
        for trial in 1..=50 {
            let mut regions = self.group_pieces(team, !self.model.rules.body_births.is_empty())?;
            let changed = agreed(team, self.retry_batch(&mut regions, first_id, trial))?;
            if !any(team, changed)? {
                return Ok(());
            }
            let parts = regions.into_values().flatten().collect();
            self.local = self.redistribute(team, parts, self.step)?;
        }
        Err("failed to place non-overlapping distributed rigid sites".into())
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::One;
    use super::*;

    #[test]
    fn conflicting_added_sites_redraw_the_later_member_once_and_preserve_both_old_poses() {
        let model = Model::load("tests/fixtures/sites/replay/model.inp").unwrap();
        let mut source = Simulation::new(&model, 123).unwrap();
        // Align the old c sites and the new q site exactly. The old
        // members are fixed and both ask the same new member to move.
        for (i, p) in source.particles.iter_mut().enumerate() {
            p.center = p.offsets[usize::from(i == 2)].map(|v| -v);
        }
        let state =
            Assemblies::from_simulation(&model, [1; 3], &mut One, 123, Some(&source)).unwrap();
        let mut regions = state.group_pieces(&mut One, false).unwrap();
        assert_eq!(regions.len(), 1);
        let expected = state.draw(2, 0, &source.particles[2].states, 1).unwrap();
        assert!(state.retry_batch(&mut regions, 2, 1).unwrap());
        let pieces = &regions[&0];
        for (old, part) in source.particles.iter().zip(pieces).take(2) {
            assert_eq!(old.center, part.anchor());
            assert_eq!(old.offsets, part.particles[0].offsets);
        }
        assert_eq!(pieces[2].anchor(), expected.center);
        assert_eq!(pieces[2].particles[0].offsets, expected.offsets);
        assert!(!state.retry_batch(&mut regions, 2, 2).unwrap());
    }
}
