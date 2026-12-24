//! Rank-local bulk assemblies. Spatially disjoint contact regions run
//! the serial reaction and rigid-motion kernel independently. A proposed
//! long jump can join two regions, in which case both are replayed from
//! their original poses before either result is published.
mod output;
mod piece;
mod shards;
mod statistics;
#[cfg(test)]
mod tests;
use super::{
    dynamics::assembly_seed,
    put,
    regions::{any, exchange, Mail},
    take, Envelope, Exchange, Grid, Particle, ParticleId, Region, Result, Vec3,
};
use crate::{
    assembly::{Key, SiteState},
    complex::Complexes,
    distributed::seal,
    math::Rng,
    transitions::Transitions,
    Endpoint, Model, Simulation,
};
use piece::{simulation, Piece};
use statistics::Delta;
use std::collections::{BTreeMap, BTreeSet};

/// Local activity at this step. Each event belongs to a single region.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AssemblyEvents {
    pub associations: u64,
    pub releases: u64,
    pub cross: u64,
    pub migrated: u64,
    pub migrated_linked: u64,
    pub regions: u64,
    pub replays: u64,
}

/// A rank retains only its own connected components between steps.
pub struct Assemblies<'a> {
    model: &'a Model,
    // All survivors came from the most recent completed physical step.
    // Several rate files and immediate resaves can precede the next one.
    history_model: &'a Model,
    grid: Grid,
    seed: u32,
    step: u64,
    next_id: u64,
    local: Vec<Piece>,
    rank: usize,
    switches: BTreeMap<String, i64>,
    transitions: Transitions,
    changes: Vec<crate::events::BondChange>,
}

type Regions = BTreeMap<u64, Vec<Piece>>;

impl<'a> Assemblies<'a> {
    fn validate_model(model: &Model) -> Result<()> {
        if std::iter::successors(Some(model), |m| m.before_add.as_deref())
            .any(|m| !m.fixed_bulk_assembly() || m.templates.len() != model.templates.len())
        {
            return Err("distributed rigid steps require fixed bulk templates".into());
        }
        Ok(())
    }

    fn rate_source(model: &'a Model, fingerprint: u64) -> Result<&'a Model> {
        std::iter::once(model)
            .chain(model.body_rate_sources())
            .find(|m| m.fingerprint == fingerprint)
            .ok_or_else(|| "incompatible rigid rate prefix".into())
    }

    fn empty_switches(model: &Model) -> BTreeMap<String, i64> {
        let mut values = model.initial_switches();
        for n in values.values_mut() {
            *n = 0;
        }
        values
    }

    /// Start from a common seed. Rank zero performs initial placement once.
    pub fn new<E: Exchange + ?Sized>(
        model: &'a Model,
        shape: [usize; 3],
        team: &mut E,
        seed: u32,
    ) -> Result<Self> {
        let first = (team.rank() == 0)
            .then(|| Simulation::new(model, seed))
            .transpose()?;
        Self::from_simulation(model, shape, team, seed, first.as_ref())
    }

    /// Import current poses, partners and encounter histories from one
    /// source. The distributed substreams start at its absolute iteration.
    pub fn from_simulation<E: Exchange + ?Sized>(
        model: &'a Model,
        shape: [usize; 3],
        team: &mut E,
        seed: u32,
        first: Option<&Simulation<'_>>,
    ) -> Result<Self> {
        let grid = Grid::new(model.size, shape)?;
        Self::validate_model(model)?;
        if grid.ranks != team.size() || (team.rank() == 0) != first.is_some() {
            return Err("wrong grid or rigid placement source".into());
        }
        let mut initial = vec![];
        let mut parts = vec![];
        let mut transitions = Transitions::new(model, 0);
        if let Some(s) = first {
            if s.model.fingerprint != model.fingerprint {
                return Err("rigid placement source has different rules".into());
            }
            initial.extend_from_slice(b"NRGI\x01");
            put(&mut initial, s.iteration);
            put(&mut initial, s.next_id);
            put(&mut initial, model.fingerprint);
            put(&mut initial, seed as u64);
            if model.before_add.is_some() {
                put(
                    &mut initial,
                    s.sites.prior_rates.unwrap_or(model.fingerprint),
                );
            }
            parts = Piece::split(s);
            transitions.clone_from(&s.sites.transitions);
            for table in transitions.0.iter_mut().flatten() {
                put(&mut initial, table.last);
                table.clocks = vec![];
            }
        }
        let packet = team.broadcast_from(0, initial)?;
        let mut bytes = packet
            .strip_prefix(b"NRGI\x01")
            .ok_or("missing rigid initialization")?;
        let (step, next_id) = (take(&mut bytes)?, take(&mut bytes)?);
        if take(&mut bytes)? != model.fingerprint || take(&mut bytes)? != seed as u64 {
            return Err("inconsistent distributed rigid settings".into());
        }
        let history_model = if model.before_add.is_some() {
            Self::rate_source(model, take(&mut bytes)?)?
        } else {
            model
        };
        for table in transitions.0.iter_mut().flatten() {
            table.last = take(&mut bytes)?;
        }
        if !bytes.is_empty() {
            return Err("unexpected distributed rigid settings".into());
        }
        let mut state = Self {
            model,
            history_model,
            grid,
            seed,
            step,
            next_id,
            rank: team.rank(),
            local: vec![],
            transitions,
            switches: first
                .map_or_else(|| Self::empty_switches(model), |s| s.sites.switches.clone()),
            changes: vec![],
        };
        state.local = state.redistribute(team, parts, step)?;
        Ok(state)
    }

    pub fn iteration(&self) -> u64 {
        self.step
    }

    pub fn centers(&self) -> impl Iterator<Item = (ParticleId, Vec3)> + '_ {
        self.local
            .iter()
            .flat_map(|p| &p.particles)
            .map(|p| (p.id, p.center))
    }

    pub fn bonds(&self) -> impl Iterator<Item = (Endpoint, Endpoint)> + '_ {
        self.local.iter().flat_map(|p| p.edges.iter().copied())
    }

    /// Stable per-complex records for distributed comparisons and shards.
    pub fn records(&self) -> impl Iterator<Item = (u64, Vec<u8>)> + '_ {
        self.local.iter().map(|part| {
            let mut record = vec![];
            part.write(&mut record);
            (part.id(), record)
        })
    }

    fn header(&self, step: u64, src: usize, dst: usize, phase: u64) -> Vec<u8> {
        let mut data = b"NRAG\x01".to_vec();
        for v in [
            self.model.fingerprint,
            self.seed as u64,
            step,
            src as u64,
            dst as u64,
            phase,
        ] {
            put(&mut data, v);
        }
        data
    }

    fn send<E: Exchange + ?Sized>(
        &self,
        team: &mut E,
        items: impl IntoIterator<Item = (Region, Piece)>,
        step: u64,
        phase: u64,
    ) -> Result<Regions> {
        let mut mail = Mail::new();
        let mut groups = Regions::new();
        for (region, part) in items {
            if region.owner == self.rank {
                groups.entry(region.id).or_default().push(part);
            } else {
                let packet = mail
                    .entry(region.owner)
                    .or_insert_with(|| self.header(step, self.rank, region.owner, phase));
                put(packet, region.id);
                part.write(packet);
            }
        }
        for packet in mail.values_mut() {
            seal(packet);
        }
        for (src, packet) in exchange(team, mail)? {
            let (body, digest) = packet
                .split_last_chunk::<8>()
                .ok_or("missing rigid packet checksum")?;
            if crate::checksum(body) != u64::from_le_bytes(*digest) {
                return Err("wrong rigid packet checksum".into());
            }
            let mut bytes = body
                .strip_prefix(self.header(step, src, self.rank, phase).as_slice())
                .ok_or("incorrect rigid packet header")?;
            while !bytes.is_empty() {
                let id = take(&mut bytes)?;
                groups
                    .entry(id)
                    .or_default()
                    .push(Piece::read(self.model, &mut bytes)?);
            }
        }
        for (&leader, parts) in &mut groups {
            parts.sort_unstable_by_key(Piece::id);
            if leader != parts[0].id() || parts.windows(2).any(|w| w[0].id() == w[1].id()) {
                return Err("inconsistent rigid region leadership".into());
            }
        }
        Ok(groups)
    }

    fn redistribute<E: Exchange + ?Sized>(
        &self,
        team: &mut E,
        parts: Vec<Piece>,
        step: u64,
    ) -> Result<Vec<Piece>> {
        let moves = parts.into_iter().map(|p| {
            (
                Region {
                    id: p.id(),
                    owner: self.grid.owner(p.anchor()),
                },
                p,
            )
        });
        let groups = self.send(team, moves, step, 0)?;
        groups
            .into_values()
            .map(|mut parts| {
                if parts.len() != 1 || self.grid.owner(parts[0].anchor()) != self.rank {
                    return Err("misdirected rigid complex".into());
                }
                Ok(parts.remove(0))
            })
            .collect()
    }

    fn trial(
        &self,
        id: u64,
        parts: &[Piece],
        events: &mut AssemblyEvents,
        switches: &mut BTreeMap<String, i64>,
        changes: &mut Vec<crate::events::BondChange>,
        delta: &mut Delta,
    ) -> Result<Vec<Piece>> {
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
        sim.step()?;
        for (label, &value) in &sim.sites.switches {
            crate::simulation::population::apply_delta(switches, label, value)?;
        }
        changes.append(&mut sim.bond_changes);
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
        delta.include(sim.sites.transitions, &result, self.step + 1)?;
        for part in &result {
            if self.grid.owner(part.anchor()) != owners[&part.particles[0].id] {
                events.migrated += 1;
                events.migrated_linked += u64::from(!part.edges.is_empty());
            }
        }
        Ok(result)
    }

    fn simulation(&self, seed: u32, parts: &[Piece]) -> Result<Simulation<'a>> {
        simulation(
            self.model,
            self.history_model,
            self.step,
            self.next_id,
            seed,
            parts,
        )
    }

    fn collect_regions<E: Exchange + ?Sized>(&self, team: &mut E) -> Result<Regions> {
        let initial: Vec<_> = self
            .local
            .iter()
            .map(|p| p.envelope(self.model, p.id(), true))
            .collect();
        let labels = self.grid.contact_regions(team, &initial)?;
        self.send(
            team,
            self.local.iter().cloned().map(|p| (labels[&p.id()], p)),
            self.step,
            1,
        )
    }

    /// Coordinate only overlapping regions, then migrate the committed
    /// components by their lowest member. Seed and time are independent
    /// of rank, so repartitioning does not change the next proposal.
    pub fn step<E: Exchange + ?Sized>(&mut self, team: &mut E) -> Result<AssemblyEvents> {
        if self.step >= self.model.last_iteration() {
            return Err("already at final iteration".into());
        }
        if self.rank != team.rank() || self.grid.ranks != team.size() {
            return Err("rigid exchange changed without repartition".into());
        }
        let mut regions = self.collect_regions(team)?;
        let mut phase = 1;
        loop {
            let mut events = AssemblyEvents {
                replays: phase - 1,
                ..Default::default()
            };
            let mut checks = vec![];
            let mut proposals = vec![];
            let mut switches = self.switches.clone();
            let mut changes = vec![];
            let mut delta = Delta::new(self.model);
            for (&id, parts) in &regions {
                let result = self.trial(
                    id,
                    parts,
                    &mut events,
                    &mut switches,
                    &mut changes,
                    &mut delta,
                )?;
                // Include old poses too. A new join can move a whole arm
                // into a different region before that neighbor moves.
                checks.extend(
                    parts
                        .iter()
                        .chain(&result)
                        .map(|p| p.envelope(self.model, id, false)),
                );
                proposals.extend(result);
            }
            let merged = self.grid.contact_regions(team, &checks)?;
            let retry = merged.iter().any(|(&id, r)| r.id != id);
            if !any(team, retry)? {
                let local = self.redistribute(team, proposals, self.step + 1)?;
                delta.commit(team, &mut self.transitions, self.step + 1)?;
                self.step += 1;
                self.history_model = self.model;
                self.local = local;
                self.switches = switches;
                self.changes = changes;
                return Ok(events);
            }
            // Each retry strictly reduces the number of regions globally.
            // Only the original pieces are ever fed to the replay.
            phase += 1;
            let moves = regions.into_iter().flat_map(|(id, parts)| {
                let target = merged[&id];
                parts.into_iter().map(move |p| (target, p))
            });
            regions = self.send(team, moves, self.step, phase)?;
        }
    }
}
