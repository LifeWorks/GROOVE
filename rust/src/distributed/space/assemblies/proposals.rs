//! Step independent regions on the local pool. No transport takes place
//! until the workers have finished and the proposal order is restored.
use super::*;
use crate::simulation::population::{apply_observations, Observations};

pub(super) struct Batch {
    pub events: AssemblyEvents,
    pub checks: Vec<Envelope>,
    pub proposals: Vec<Piece>,
    pub switches: Observations,
    pub changes: Vec<crate::events::BondChange>,
    pub transfers: Vec<(ParticleId, usize, usize)>,
    pub delta: Delta,
}

impl Batch {
    fn new(model: &Model) -> Self {
        Self {
            events: AssemblyEvents::default(),
            checks: vec![],
            proposals: vec![],
            switches: Assemblies::empty_switches(model),
            changes: vec![],
            transfers: vec![],
            delta: Delta::new(model),
        }
    }

    fn append(&mut self, other: Self) -> Result<()> {
        self.events.associations += other.events.associations;
        self.events.releases += other.events.releases;
        self.events.cross += other.events.cross;
        self.events.migrated += other.events.migrated;
        self.events.migrated_linked += other.events.migrated_linked;
        self.events.regions += other.events.regions;
        self.checks.extend(other.checks);
        self.proposals.extend(other.proposals);
        apply_observations(&mut self.switches, &other.switches)?;
        self.changes.extend(other.changes);
        self.transfers.extend(other.transfers);
        self.delta.merge(other.delta)
    }
}

impl Assemblies<'_> {
    pub(super) fn propose(&self, regions: &Regions, first_new: Option<u64>) -> Result<Batch> {
        let pool = self
            .model
            .workers
            .as_deref()
            .filter(|p| p.width() > 1 && regions.len() > 1);
        let Some(pool) = pool else {
            let mut batch = Batch::new(self.model);
            for (&id, parts) in regions {
                self.trial(id, parts, &mut batch, false, first_new)?;
            }
            return Ok(batch);
        };

        let ordered: Vec<_> = regions.iter().collect();
        let mut batches: Vec<_> = ordered
            .chunks(ordered.len().div_ceil(pool.width()))
            .map(|group| (group, Batch::new(self.model)))
            .collect();
        crate::workers::chunks(pool, &mut batches, |_, range| {
            for (group, batch) in range {
                for &(&id, parts) in *group {
                    self.trial(id, parts, batch, true, first_new)?;
                }
            }
            Ok(())
        })?;
        let mut iter = batches.into_iter().map(|(_, batch)| batch);
        let mut total = iter.next().unwrap();
        for batch in iter {
            total.append(batch)?;
        }
        Ok(total)
    }

    fn trial(
        &self,
        id: u64,
        parts: &[Piece],
        batch: &mut Batch,
        in_worker: bool,
        first_new: Option<u64>,
    ) -> Result<()> {
        let seed = assembly_seed(self.seed, self.step, id);
        let mut sim = self.simulation(seed, parts)?;
        for (local, total) in sim
            .sites
            .transitions
            .0
            .iter_mut()
            .flatten()
            .zip(self.transitions.0.iter().flatten())
        {
            local.last = total.last;
        }
        let before: BTreeSet<_> = sim.complexes.dynamic_bonds.iter().copied().collect();
        let mut owners = BTreeMap::new();
        for part in parts {
            let rank = self.grid.owner(part.anchor());
            for p in &part.particles {
                owners.insert(p.id, rank);
            }
        }
        sim.sites.switches = Self::empty_switches(self.model);
        // This applies to the initial candidate search and every
        // subsequent geometric retry under the same range task (#279).
        sim.sites.region_worker = in_worker;
        if let Some(boundary) = first_new {
            sim.step_with_placed_bodies(boundary)?;
        } else {
            sim.step()?;
        }
        apply_observations(&mut batch.switches, &sim.sites.switches)?;
        batch.changes.append(&mut sim.bond_changes);
        if let Some(wall) = &self.model.compartment {
            for p in parts.iter().flat_map(|part| &part.particles) {
                let current = &sim.particles[sim.slot(p.id)];
                if !wall.accepts(current.kind, current.center) {
                    return Err("committed rigid member on wrong compartment side".into());
                }
                if p.kind != current.kind {
                    if wall.destination(p.kind) != Some(current.kind)
                        || !wall.active(p.kind)
                        || sim.complexes.linked(p.id)
                    {
                        return Err("inconsistent rigid compartment transfer".into());
                    }
                    batch.transfers.push((p.id, p.kind, current.kind));
                }
            }
        }
        let events = &mut batch.events;
        let formed = sim.association_count();
        let after = &sim.complexes.dynamic_bonds;
        events.regions += 1;
        events.associations += formed;
        events.releases += (before.len() as u64 + formed)
            .checked_sub(after.len() as u64)
            .ok_or("inconsistent rigid association count")?;
        for &(a, b) in after {
            if !before.contains(&(a, b)) && owners[&a.particle] != owners[&b.particle] {
                events.cross += 1;
            }
        }
        let result = Piece::split(&sim);
        batch
            .delta
            .include(sim.sites.transitions, &result, self.step + 1)?;
        for part in &result {
            if self.grid.owner(part.anchor()) != owners[&part.particles[0].id] {
                events.migrated += 1;
                events.migrated_linked += u64::from(!part.edges.is_empty());
            }
        }
        // The proposed pose of an arm can touch a different region's
        // original pose. Include both in the replay decision.
        batch.checks.extend(
            parts
                .iter()
                .chain(&result)
                .map(|p| p.envelope(self.model, id, false)),
        );
        batch.proposals.extend(result);
        Ok(())
    }
}
