//! Rank-local bulk, compartment and explicit membrane assemblies. Spatially disjoint contact regions run
//! the serial reaction and rigid-motion kernel independently. A proposed
//! long jump can join two regions, in which case both are replayed from
//! their original poses before either result is published.
mod additions;
mod output;
mod piece;
mod proposals;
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
    pub created: u64,
    pub removed: u64,
    pub associations: u64,
    pub releases: u64,
    pub cross: u64,
    pub migrated: u64,
    pub migrated_linked: u64,
    pub regions: u64,
    pub replays: u64,
}

/// A rank retains only its own connected components between steps.
#[derive(Clone)]
pub struct Assemblies<'a> {
    model: &'a Model,
    // All survivors came from the most recent completed physical step.
    // Several rate files and immediate resaves can precede the next one.
    history_model: &'a Model,
    grid: Grid,
    seed: u32,
    step: u64,
    time_origin: crate::simulation::TimeOrigin,
    next_id: u64,
    batch_starts: Vec<u64>,
    local: Vec<Piece>,
    rank: usize,
    switches: BTreeMap<String, i64>,
    transitions: Transitions,
    changes: Vec<crate::events::BondChange>,
    // A transfer belongs to its committing region, even when it migrates.
    transfers: Vec<(ParticleId, usize, usize)>,
    // Global draw totals by source in declaration order for this step.
    source_counts: Vec<u64>,
    created_ids: Vec<u64>,
    removed_ids: Vec<u64>,
}

type Regions = BTreeMap<u64, Vec<Piece>>;

impl<'a> Assemblies<'a> {
    fn validate_model(model: &Model) -> Result<()> {
        if std::iter::successors(Some(model), |m| m.before_add.as_deref())
            .any(|m| !m.distributed_assembly())
        {
            return Err(
                "distributed rigid steps require soluble bulk, compartment or explicit membrane templates".into(),
            );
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
        Self::from_root(model, shape, team, seed, || Simulation::new(model, seed))
    }

    /// Always join the startup exchange, even if the source failed to load.
    /// The root can then report the original error to its caller.
    pub(crate) fn from_root<E: Exchange + ?Sized>(
        model: &'a Model,
        shape: [usize; 3],
        team: &mut E,
        seed: u32,
        load: impl FnOnce() -> Result<Simulation<'a>>,
    ) -> Result<Self> {
        let first = (team.rank() == 0).then(load).transpose();
        let source = first.as_ref().ok().and_then(Option::as_ref);
        let state = Self::from_simulation(model, shape, team, seed, source);
        drop(first?);
        state
    }

    /// Import current poses, partners and encounter histories from one
    /// source. The distributed substreams start at its absolute iteration.
    /// If the origin matches an earlier declared model, the new owners
    /// apply the remaining edits exactly as for a manifest restart.
    pub fn from_simulation<E: Exchange + ?Sized>(
        model: &'a Model,
        shape: [usize; 3],
        team: &mut E,
        seed: u32,
        first: Option<&Simulation<'_>>,
    ) -> Result<Self> {
        let grid = Grid::new(model.size, shape).and_then(|grid| {
            Self::validate_model(model)?;
            if grid.ranks != team.size() || (team.rank() == 0) != first.is_some() {
                return Err("expected a matching grid and one rigid origin on rank zero".into());
            }
            Ok(grid)
        });
        // One startup collective. Each worker contributes its settings or
        // an empty rejection. Only the root appends the writer and clocks.
        let mut settings = b"NRGI\x03".to_vec();
        put(&mut settings, model.fingerprint);
        put(&mut settings, seed.into());
        for n in shape {
            put(&mut settings, n as u64);
        }
        let mut initial = if grid.is_ok() {
            settings.clone()
        } else {
            vec![]
        };
        if let (Ok(_), Some(s)) = (&grid, first) {
            put(&mut initial, s.model.fingerprint);
            put(&mut initial, s.iteration);
            put(&mut initial, s.next_id);
            if s.model.before_add.is_some() {
                put(
                    &mut initial,
                    s.sites.prior_rates.unwrap_or(s.model.fingerprint),
                );
            }
            for &first in &s.sites.batch_starts {
                put(&mut initial, first);
            }
            for table in s.sites.transitions.0.iter().flatten() {
                put(&mut initial, table.last);
            }
            super::clock::append(&mut initial, s.time_origin);
        }
        let all = team.gather(&initial)?;
        let grid = grid?;
        let (root, peers) = all.split_first().ok_or("missing rigid origin")?;
        if all.len() != team.size() || peers.iter().any(|p| p != &settings) {
            return Err("inconsistent distributed rigid origin settings".into());
        }
        let mut bytes = root
            .strip_prefix(settings.as_slice())
            .ok_or("missing or inconsistent distributed rigid origin")?;
        let (model, pending) = model
            .rigid_prefix(take(&mut bytes)?)
            .map_err(|_| "rigid origin has different rules")?;
        let (step, next_id) = (take(&mut bytes)?, take(&mut bytes)?);
        let history_model = if model.before_add.is_some() {
            Self::rate_source(model, take(&mut bytes)?)?
        } else {
            model
        };
        let batch_starts = (0..model.rigid_batch_count())
            .map(|_| take(&mut bytes))
            .collect::<Result<Vec<_>>>()?;
        let mut transitions = first.map_or_else(
            || Transitions::new(model, 0),
            |s| s.sites.transitions.clone(),
        );
        for table in transitions.0.iter_mut().flatten() {
            table.last = take(&mut bytes)?;
            table.clocks = vec![];
        }
        let time_origin = super::clock::decode(model, step, bytes)?;
        let mut state = Self {
            model,
            history_model,
            grid,
            seed,
            step,
            time_origin,
            next_id,
            batch_starts,
            rank: team.rank(),
            local: vec![],
            transitions,
            switches: first
                .map_or_else(|| Self::empty_switches(model), |s| s.sites.switches.clone()),
            changes: vec![],
            transfers: vec![],
            source_counts: vec![],
            created_ids: vec![],
            removed_ids: vec![],
        };
        let parts = first.map_or_else(Vec::new, Piece::split);
        state.local = state.redistribute(team, parts, step)?;
        state.apply_edits(team, pending)?;
        Ok(state)
    }

    pub fn iteration(&self) -> u64 {
        self.step
    }

    /// Elapsed seconds, including periods before a serial-to-domain handoff.
    pub fn time_seconds(&self) -> f64 {
        crate::simulation::elapsed_seconds(self.model, self.step, self.time_origin)
    }

    pub fn centers(&self) -> impl Iterator<Item = (ParticleId, Vec3)> + '_ {
        self.typed_centers().map(|(id, _, point)| (id, point))
    }

    /// Current IDs, template indices and centers in nm on this owner.
    /// A committed transfer can be reported by a different rank.
    pub fn typed_centers(&self) -> impl Iterator<Item = (ParticleId, usize, Vec3)> + '_ {
        self.local
            .iter()
            .flat_map(|p| &p.particles)
            .map(|p| (p.id, p.kind, p.center))
    }

    /// Site states in template order for the particles currently owned here.
    /// Match IDs with `typed_centers` after each migration or repartition.
    pub fn particle_states(&self) -> impl Iterator<Item = (ParticleId, &[usize])> + '_ {
        self.local
            .iter()
            .flat_map(|p| &p.particles)
            .map(|p| (p.id, p.states.as_slice()))
    }

    /// Transfers committed on this rank in the last step, with source
    /// and destination template indices. A restart begins a new interval.
    pub fn transfers(&self) -> &[(ParticleId, usize, usize)] {
        &self.transfers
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

    fn simulation(&self, seed: u32, parts: &[Piece]) -> Result<Simulation<'a>> {
        let mut sim = simulation(
            self.model,
            self.history_model,
            self.step,
            self.next_id,
            seed,
            parts,
        )?;
        sim.time_origin = self.time_origin;
        Ok(sim)
    }

    fn collect_regions<E: Exchange + ?Sized>(&self, team: &mut E) -> Result<Regions> {
        self.group_pieces(team, true)
    }

    fn group_pieces<E: Exchange + ?Sized>(&self, team: &mut E, motion: bool) -> Result<Regions> {
        let initial: Vec<_> = self
            .local
            .iter()
            .map(|p| p.envelope(self.model, p.id(), motion))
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
        if self.model.bulk_population() {
            let mut next = self.clone();
            let (created, removed) = next.edit_population(team)?;
            let mut events = next.step_regions(team, Some(self.next_id))?;
            events.created = created;
            events.removed = removed;
            *self = next;
            return Ok(events);
        }
        self.step_regions(team, None)
    }

    fn step_regions<E: Exchange + ?Sized>(
        &mut self,
        team: &mut E,
        first_new: Option<u64>,
    ) -> Result<AssemblyEvents> {
        let mut regions = self.collect_regions(team)?;
        let mut phase = 1;
        loop {
            let proposals::Batch {
                mut events,
                checks,
                proposals,
                switches: increments,
                changes,
                transfers,
                delta,
            } = self.propose(&regions, first_new)?;
            events.replays = phase - 1;
            let merged = self.grid.contact_regions(team, &checks)?;
            let retry = merged.iter().any(|(&id, r)| r.id != id);
            if !any(team, retry)? {
                let mut switches = self.switches.clone();
                crate::simulation::population::apply_observations(&mut switches, &increments)?;
                let local = self.redistribute(team, proposals, self.step + 1)?;
                delta.commit(team, &mut self.transitions, self.step + 1)?;
                self.step += 1;
                self.history_model = self.model;
                self.local = local;
                self.switches = switches;
                self.changes = changes;
                self.transfers = transfers;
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
