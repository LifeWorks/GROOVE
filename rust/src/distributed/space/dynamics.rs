//! Owner-computed point reactions. An edge needs both endpoint votes.
//! A proposal is evaluated once, by the owner of the lower particle ID.
pub(super) mod balance;
mod continuation;
mod origin;
pub(super) mod output;
mod population;
pub(super) mod shards;
mod switches;
mod tracking;
use super::*;
use crate::events::{Action, BondChange};
use crate::transitions::Transitions;
use crate::{math::Rng, pair::Kernel, Model, Simulation};
use continuation::Rates;
use population::Population;
pub(super) use population::{list as id_list, scan as population_scan, select_excess};
use std::path::Path;
use switches::Switches;
use tracking::Changes;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Events {
    pub associations: u64,
    pub releases: u64,
    pub proposals: u64,
    pub cross: u64,
    pub migrated_dimers: u64,
    /// Bonds formed by this owner in bulk, mixed and membrane encounters.
    pub formed: [u64; 3],
    /// Bonds released by this owner, in the same order.
    pub broken: [u64; 3],
}

impl Events {
    /// Optional columns following migrated_dimers for multiple bond classes.
    pub const CLASS_COLUMNS: &'static str =
        "\tformed_3d\tformed_mixed\tformed_2d\tbroken_3d\tbroken_mixed\tbroken_2d";
}

// SplitMix64 substreams are indexed by physical identity, never rank.
struct Stream(u64);
impl Stream {
    fn word(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn new(seed: u32, step: u64, a: u64, b: u64, channel: u64) -> Self {
        let mut state = Self(seed.into());
        for x in [step, a, b, channel] {
            state = Self(state.word() ^ x);
        }
        state
    }
    fn uniform(&mut self) -> f64 {
        (self.word() >> 11) as f64 / 9007199254740992.
    }
    fn displacement(&mut self, d: Vec3, dt: f64) -> Vec3 {
        Rng::scale_normals(d, dt, || loop {
            let x = 2. * self.uniform() - 1.;
            let y = 2. * self.uniform() - 1.;
            let r = x * x + y * y;
            if r > 0. && r < 1. {
                return Rng::normal((x, r));
            }
        })
    }
}

type SiteKey = (usize, usize);

pub(super) fn assembly_seed(seed: u32, step: u64, id: u64) -> u32 {
    Stream::new(seed, step, id, 0, 0x7269676964).word() as u32
}

pub(super) fn added_body_seed(seed: u32, step: u64, id: u64, trial: u64) -> u32 {
    Stream::new(seed, step, id, trial, 0x616464726967).word() as u32
}

pub(super) fn body_births(seed: u32, step: u64, order: usize, mean: f64) -> u64 {
    let mut source = Stream::new(seed, step, order as u64, 0, 0x6269727468);
    Rng::poisson_with(mean, || source.uniform()) as u64
}

pub(super) fn removal_priority(seed: u32, step: u64, id: u64) -> u64 {
    Stream::new(seed, step, id, 0, 0x73696e6b).word()
}

pub(super) fn remove_body(seed: u32, step: u64, id: u64, probability: f64) -> bool {
    Stream::new(seed, step, id, 0, 0x73696e6b).uniform() < probability
}

impl Member {
    fn site(self, model: &Model) -> Vec3 {
        let offset = model.templates[self.kind].sites[0].offset;
        std::array::from_fn(|k| self.position[k] + offset[k])
    }
}
impl Model {
    // The lower-ID owner needs blockers beside the other endpoint too.
    // The kernel still chooses contacts using its original cutoff.
    fn point_halo(&self, cutoff: f64) -> f64 {
        self.point_search_width(cutoff)
            + if self.templates.iter().any(|t| t.check_overlap) {
                self.point_limits.0
            } else {
                0.
            }
    }
}

impl Domain {
    fn point_contacts(&self, model: &Model) -> Result<Vec<Contact>> {
        // Placement checks still need the complete set of blockers.
        self.contacts_at(
            model.workers.as_deref(),
            self.radius,
            |_| true,
            |p| p.site(model),
        )
    }

    fn free_point_contacts(&self, model: &Model, radius: f64) -> Result<Vec<Contact>> {
        self.contacts_at(
            model.workers.as_deref(),
            radius,
            |s| s.free,
            |p| p.site(model),
        )
    }
}

impl Group {
    fn validate_dimer(&self, model: &Model, rules: Option<Reactions<'_>>) -> Result<()> {
        if self.members.len() == 1 {
            return Ok(());
        }
        if !self.history.is_empty()
            || !rules.and_then(|rules| rules.dimer(self)).is_some_and(|r| {
                (spatial::distance(self.members[0].site(model), self.members[1].site(model))
                    - r.kernel.radius())
                .abs()
                    < 1e-8
            })
        {
            return Err("invalid checkpoint dimer".into());
        }
        Ok(())
    }

    fn key(&self, index: usize) -> SiteKey {
        (self.members[index].kind, self.state(index))
    }
}

impl Site {
    fn key(self) -> SiteKey {
        (self.point.kind, self.state)
    }
}

#[derive(Clone, Copy)]
struct Reaction<'a> {
    index: usize,
    order: [usize; 2],
    kernel: &'a Kernel,
    off: f64,
}

// Unordered type and state pairs select an entry in the serial rule table.
// A vote only needs the two endpoint IDs, even across different rules.
#[derive(Clone, Copy)]
struct Reactions<'a>(&'a crate::reaction::PairRules);

impl<'a> Reactions<'a> {
    fn get(self, a: SiteKey, b: SiteKey) -> Option<Reaction<'a>> {
        let i = self.0.state_index(a, b)?;
        let entry = &self.0.entries[i];
        let first = entry.reactants[0];
        Some(Reaction {
            index: i,
            order: if a == (first.kind, first.state.unwrap_or(0)) {
                [0, 1]
            } else {
                [1, 0]
            },
            kernel: &entry.kernel,
            off: entry.off,
        })
    }

    fn contact(self, a: Site, b: Site) -> Option<Reaction<'a>> {
        self.get(a.key(), b.key()).filter(|r| {
            r.kernel
                .supports_positions(a.point.position, b.point.position)
        })
    }

    fn change(self, action: Action, group: &Group) -> Result<BondChange> {
        let reaction = self.dimer(group).ok_or("missing point event rule")?;
        Ok(BondChange::point(
            action,
            reaction.order.map(|i| {
                let p = group.members[i];
                (p.kind, p.id)
            }),
        ))
    }

    // The point source count and the later motion pass must use the
    // same release, including coupled destruction. A keyed stream makes
    // the decision reproducible without moving the bond update earlier.
    fn selected_release(self, g: &Group, seed: u32, step: u64) -> Result<Option<Reaction<'a>>> {
        let rule = self.dimer(g).ok_or("missing distributed release rule")?;
        Ok(
            (Stream::new(seed, step, g.id(), g.members[1].id, 1).uniform() < rule.off)
                .then_some(rule),
        )
    }

    fn dimer(self, g: &Group) -> Option<Reaction<'a>> {
        if g.members.len() != 2 {
            return None;
        }
        self.get(g.key(0), g.key(1)).filter(|r| {
            self.0.entries[r.index].state_product.is_none()
                && r.kernel
                    .supports_positions(g.anchor(), g.members[1].position)
        })
    }

    fn prior(
        self,
        a: SiteKey,
        b: SiteKey,
        kernel: &Kernel,
        previous: Previous,
    ) -> Result<crate::Encounter> {
        let Some(index) = previous.source else {
            return kernel.weighted(previous.distance, previous.weight);
        };
        let entry = self
            .0
            .entries
            .get(index)
            .ok_or("missing previous contact channel")?;
        let product = entry
            .state_product
            .ok_or("unexpected previous bond channel")?;
        let (changed, partner) = if a.0 == product.kind { (a, b) } else { (b, a) };
        if changed
            != (
                product.kind,
                product.state.ok_or("missing contact product")?,
            )
            || !entry
                .reactants
                .iter()
                .any(|p| p.kind != product.kind && (p.kind, p.state.unwrap_or(0)) == partner)
            || entry.kernel.radius() != kernel.radius()
        {
            return Err("incompatible previous contact channel".into());
        }
        entry.kernel.weighted(previous.distance, previous.weight)
    }
}

pub struct Dynamics<'a> {
    model: &'a Model,
    domain: Domain,
    rules: Option<Reactions<'a>>,
    history_rates: Rates<'a>,
    additions: Vec<u64>,
    stateful: bool,
    switches: crate::simulation::population::Observations,
    population: Option<Population>,
    transitions: Transitions,
    seed: u32,
    step: u64,
    time_origin: crate::simulation::TimeOrigin,
}

type Choice = BTreeMap<u64, (u64, u64)>;
fn offer(choices: &mut Choice, a: u64, b: u64, priority: u64) {
    let v = (priority, b);
    choices
        .entry(a)
        .and_modify(|old| *old = (*old).min(v))
        .or_insert(v);
}
fn send(mail: &mut Mail, dst: usize, words: &[u64]) {
    let out = mail.entry(dst).or_default();
    for &v in words {
        put(out, v)
    }
}

impl<'a> Dynamics<'a> {
    fn tracks_states(model: &Model) -> bool {
        model
            .templates
            .iter()
            .any(|t| !t.sites[0].states.is_empty())
    }

    fn initial_counts(model: &Model) -> crate::simulation::population::Observations {
        let mut counts = model.initial_switches();
        for name in model.initial_contacts().into_keys() {
            counts.entry(name).or_default();
        }
        counts
    }

    fn validate(model: &'a Model) -> Result<Option<Reactions<'a>>> {
        if model.compartment.is_some()
            || model.implicit.is_some()
            || model.assembly.is_some()
            || model.cluster_overlap
            || model.templates.iter().any(|t| {
                t.sites.len() != 1
                    || (t.sites[0].offset != [0.; 3] && !(t.fiber && model.rules.pair.is_some()))
                    || t.implicit
            })
        {
            return Err(
                "distributed mode requires centered single-site points in a box or sphere".into(),
            );
        }
        let Some(rules) = &model.rules.pair else {
            return Ok(None);
        };
        if !model.rules.changes.is_empty() {
            return Err("separate point changes cannot accompany spatial pair rules".into());
        }
        Ok(Some(Reactions(rules)))
    }
    /// Use the serial initializer once. After the scatter no rank retains
    /// the full initial population.
    pub fn start(
        model: &'a Model,
        seed: u32,
        coords: Option<&Path>,
        shape: [usize; 3],
        team: &mut dyn Exchange,
    ) -> Result<Self> {
        Self::initialize(model, seed, coords, shape, team, None)
    }

    fn initialize(
        model: &'a Model,
        seed: u32,
        coords: Option<&Path>,
        shape: [usize; 3],
        team: &mut dyn Exchange,
        first: Option<origin::Prepared>,
    ) -> Result<Self> {
        if first.is_none() && (model.before_rates.is_some() || model.before_add.is_some()) {
            return Err("distributed rate and population edits require a restart".into());
        }
        let rules = Self::validate(model)?;
        let grid = Grid::new(model.size, shape)?;
        if grid.ranks != team.size() {
            return Err("grid product differs from team size".into());
        }
        let stateful = Self::tracks_states(model);
        let mut switches = Self::initial_counts(model);
        // A shared baseline contributes once, regardless of initial placement.
        if team.rank() != 0 {
            switches.values_mut().for_each(|c| *c = 0);
        }
        let imported = first.is_some();
        let mut packets = vec![];
        let transitions;
        if let Some(origin) = first {
            transitions = origin.transitions;
            if team.rank() == 0 {
                switches = origin.switches;
                packets = origin.packets;
            }
        } else {
            transitions = Self::tables(model);
        }
        if !imported && team.rank() == 0 {
            packets.resize_with(team.size(), Vec::new);
            let original = match coords {
                Some(path) => Simulation::with_coordinates(model, seed, path)?,
                None => Simulation::new(model, seed)?,
            };
            for p in &original.particles {
                let out = &mut packets[grid.owner(p.center)];
                Member {
                    id: p.id.0,
                    kind: p.kind,
                    position: p.center,
                }
                .pack(out);
                if stateful {
                    put(out, p.states[0] as u64);
                }
            }
        }
        let local = team.scatter_work(packets)?;
        let mut data = &local[..];
        let mut groups = vec![];
        let clocks = transitions.0.iter().flatten().count();
        while !data.is_empty() {
            if imported {
                groups.push(Group::unpack(&mut data)?);
                continue;
            }
            let mut group = Group::new(vec![Member::unpack(&mut data)?])?;
            group.clocks.resize(clocks, 0);
            if stateful {
                group.states.push(take(&mut data)? as usize);
            }
            groups.push(group);
        }
        let mut domain = Domain::new(
            grid,
            team.rank(),
            rules.map_or(1., |r| model.point_halo(r.0.cutoff)),
            groups,
        )?;
        domain.refresh(team)?;
        Ok(Self {
            model,
            domain,
            rules,
            seed,
            step: 0,
            time_origin: None,
            history_rates: Rates::current(model),
            additions: Vec::new(),
            population: Population::start(model),
            transitions,
            stateful,
            switches,
        })
    }
    pub fn domain(&self) -> &Domain {
        &self.domain
    }
    pub fn iteration(&self) -> u64 {
        self.step
    }

    /// Elapsed seconds, including periods before a serial-to-domain handoff.
    pub fn time_seconds(&self) -> f64 {
        crate::simulation::elapsed_seconds(self.model, self.step, self.time_origin)
    }

    fn matches(
        &mut self,
        team: &mut dyn Exchange,
        rules: Reactions<'_>,
        events: &mut Events,
        switches: &Switches<'_>,
        changes: &mut Changes,
    ) -> Result<BTreeMap<u64, u64>> {
        let d = &mut self.domain;
        let contacts = d.free_point_contacts(self.model, d.radius)?;
        let mut next = BTreeMap::new();
        let mut choices = Choice::new();
        let mut offers = Mail::new();
        for c in contacts {
            let (a, b) = (c.a.particle.0, c.b.particle.0);
            let (left, right) = (d.sites[&a], d.sites[&b]);
            if switches.frozen(a) || switches.frozen(b) {
                continue;
            }
            let Some(rule) = rules.contact(left, right) else {
                continue;
            };
            // Both owners see the free pass before voting. A free
            // recovery can immediately make the same contact again.
            let changed = switches.selected(a) || switches.selected(b);
            if changed && rule.kernel.overlaps(c.distance) {
                continue;
            }
            let old = d.owned[&a]
                .history
                .get(&b)
                .map(|prior| -> Result<_> {
                    let x = switches.input(left);
                    let y = switches.input(right);
                    if prior.peer_state != y.1 {
                        return Ok(None);
                    }
                    if changed {
                        // Never reuse a trial from an unrelated free switch
                        // or a different capture radius.
                        let Some(saved) = self.history_rates.rules else {
                            return Ok(None);
                        };
                        if rules.0.recovery_contact(x, y) != Some(rule.index)
                            || saved.0.history_channel(x, y).is_none_or(|i| {
                                saved.0.entries[i].kernel.radius() != rule.kernel.radius()
                            })
                        {
                            return Ok(None);
                        }
                    }
                    self.history_rates.encounter(x, y, *prior).map(Some)
                })
                .transpose()?
                .flatten();
            let Some(event) = rule.kernel.selection_encounter(c.distance, old)? else {
                continue;
            };
            // A certain encounter has no survival weight even when
            // another contact wins the vote or a switch is canceled.
            if event.probability() < 1. {
                next.entry(a).or_insert_with(BTreeMap::new).insert(
                    b,
                    Previous {
                        distance: event.distance(),
                        weight: event.weight(),
                        peer_state: right.state,
                        source: None,
                    },
                );
            }
            let mut stream = Stream::new(self.seed, self.step, a, b, 0);
            if stream.uniform() >= event.probability() {
                continue;
            }
            if rules.0.entries[rule.index].state_product.is_none() {
                let pair =
                    Self::contract(self.model, left.point, right.point, rule.kernel.radius())?;
                let others = d
                    .sites
                    .values()
                    .filter(|s| ![a, b].contains(&s.point.id))
                    .map(|s| (s.point.kind, s.point.position));
                if self
                    .model
                    .point_rejection(
                        [left.point.kind, right.point.kind],
                        [left.point.position, right.point.position],
                        pair.map(|v| v.position),
                        others,
                    )
                    .is_some()
                {
                    continue;
                }
            }
            let priority = stream.word();
            events.proposals += 1;
            offer(&mut choices, a, b, priority);
            if right.rank == d.rank {
                offer(&mut choices, b, a, priority);
            } else {
                send(&mut offers, right.rank, &[b, a, priority]);
            }
        }
        for (&id, g) in &mut d.owned {
            g.history = next.remove(&id).unwrap_or_default();
        }
        self.history_rates = Rates::current(self.model);
        for (src, packet) in team.neighbors(offers.into_iter().collect())? {
            let mut data = &packet[..];
            while !data.is_empty() {
                let (to, from, p) = (take(&mut data)?, take(&mut data)?, take(&mut data)?);
                if !d.owned.contains_key(&to)
                    || !d.sites.get(&from).is_some_and(|s| s.rank == src && s.free)
                {
                    return Err("unrecognized proposal".into());
                }
                offer(&mut choices, to, from, p);
            }
        }
        let mut votes = Mail::new();
        let mut accepted = BTreeMap::new();
        for (&a, &(_, b)) in &choices {
            let peer = d.sites[&b].rank;
            if peer == d.rank {
                if choices.get(&b).is_some_and(|v| v.1 == a) {
                    accepted.insert(a, b);
                }
            } else {
                send(&mut votes, peer, &[b, a]);
                // The lower ID will own the new group. Piggyback the
                // remote clock list on the higher endpoint's vote.
                if a > b && !d.owned[&a].clocks.is_empty() {
                    send(&mut votes, peer, &d.owned[&a].clocks);
                }
            }
        }
        for (src, packet) in team.neighbors(votes.into_iter().collect())? {
            let mut data = &packet[..];
            while !data.is_empty() {
                let (to, from) = (take(&mut data)?, take(&mut data)?);
                let paired =
                    choices.get(&to).is_some_and(|v| v.1 == from) && d.sites[&from].rank == src;
                if from > to && !self.transitions.0.is_empty() {
                    changes.receive(from, paired, &self.transitions, &mut data)?;
                }
                if paired {
                    accepted.insert(to, from);
                }
            }
        }
        Ok(accepted)
    }

    fn contract(model: &Model, mut a: Member, mut b: Member, sigma: f64) -> Result<[Member; 2]> {
        let (x, y) = (a.site(model), b.site(model));
        let r = spatial::distance(x, y);
        if r < sigma * (1. - 1e-10) {
            return Err("overlap before capture".into());
        }
        for i in 0..3 {
            let da = model.templates[a.kind].d[i];
            let db = model.templates[b.kind].d[i];
            if da + db == 0. {
                continue;
            }
            let delta = (y[i] - x[i]) * (1. - sigma / r);
            a.position[i] += delta * (da / (da + db));
            b.position[i] -= delta * (db / (da + db));
        }
        Ok([a, b])
    }

    fn bind(model: &Model, a: Member, b: Member, sigma: f64) -> Result<Group> {
        Group::new(Self::contract(model, a, b, sigma)?.to_vec())
    }

    fn diffuse(model: &Model, seed: u32, step: u64, group: &mut Group, retry: u64) -> Result<()> {
        let mut stream = Stream::new(seed, step, group.id(), retry, 2);
        let mut body = rigid::Body::properties(group.members().iter().map(|p| {
            let t = &model.templates[p.kind];
            (p.position, t.mass, t.d, t.dr)
        }))?;
        // Free points use their template diffusion. Only the drag of
        // a bound complex is rounded to the planar diffusion grid.
        if group.members().len() > 1
            && group
                .members()
                .iter()
                .any(|p| model.templates[p.kind].planar)
        {
            body.constrain_to_plane();
        }
        // A fiber member gives the group zero transverse mobility and
        // zero rotation. A zero pivot on those axes preserves the track
        // coordinates exactly even for unequal-mass mixed dimers.
        if group
            .members()
            .iter()
            .any(|p| model.templates[p.kind].fiber)
        {
            body.center[1..].fill(0.);
        }
        let delta = stream.displacement(body.d, model.dt);
        let angles = stream.displacement(body.dr, model.dt);
        group.transform_in(model.size, Some(model), body.center, delta, angles)
    }

    /// Keep trial poses on their original owners until all free pairs
    /// satisfy the contact constraint. A failed release is canceled at
    /// its original owner, which still has both endpoints.
    fn resolve(
        &mut self,
        team: &mut dyn Exchange,
        rules: Reactions<'_>,
        original: &BTreeMap<u64, Group>,
        splits: &mut BTreeMap<u64, u64>,
        switches: &mut Switches<'_>,
        votes: &BTreeMap<u64, u64>,
    ) -> Result<()> {
        let d = &mut self.domain;
        // Only physical overlaps trigger a retry. The larger reaction cutoff
        // remains in force for encounter history, halos and ownership.
        let radius = if rules.0.max_radius > 0. {
            rules.0.max_radius.min(d.radius)
        } else {
            d.radius
        };
        // Switch, population and transition commits can still inspect
        // trial sites. Keep the complete halo for those paths. Otherwise
        // only free conflicts consume it before the migration refresh.
        let trial = (rules.0.free_changes.is_empty()
            && !rules.0.contact_switches()
            && rules.0.entries.iter().all(|entry| entry.coupling.is_none())
            && self.population.is_none()
            && self.transitions.0.is_empty())
        .then(|| {
            let lever = self
                .model
                .templates
                .iter()
                .flat_map(|t| t.sites[0].offset)
                .map(f64::abs)
                .fold(0., f64::max);
            (radius + 2. * lever).min(d.radius)
        });
        let mut restored = BTreeSet::new();
        let mut occupied = BTreeSet::new();
        for retry in
            1..=12 + team.size() + self.model.templates.iter().map(|t| t.copies).sum::<usize>()
        {
            if retry == 1 {
                occupied = d.halo_with_votes(team, votes.keys().copied(), trial)?;
            } else {
                d.halo_with_votes(team, std::iter::empty(), trial)?;
            }
            let mut conflicts = BTreeSet::new();
            let mut mail = Mail::new();
            for c in d.free_point_contacts(self.model, radius)? {
                let a = d.sites[&c.a.particle.0];
                let b = d.sites[&c.b.particle.0];
                let Some(rule) = rules.contact(a, b) else {
                    continue;
                };
                if !rule.kernel.overlaps(c.distance) {
                    continue;
                }
                for x in [a, b] {
                    if x.rank == d.rank {
                        conflicts.insert(x.point.id);
                    } else {
                        send(&mut mail, x.rank, &[x.point.id]);
                    }
                }
            }
            for (_, packet) in team.neighbors(mail.into_iter().collect())? {
                let mut data = &packet[..];
                while !data.is_empty() {
                    conflicts.insert(take(&mut data)?);
                }
            }
            // Only a one-byte termination flag crosses the whole team.
            if team
                .gather(&[u8::from(!conflicts.is_empty())])?
                .iter()
                .all(|v| v == &[0])
            {
                // A retry may have restored a pre-move group, so prune
                // after convergence and before reassigning any owners.
                if !occupied.is_empty() {
                    for (id, g) in &mut d.owned {
                        g.history.retain(|peer, _| match votes.get(id) {
                            // A contact change can retain its own pair.
                            Some(chosen) => chosen == peer,
                            None => !occupied.contains(peer),
                        });
                    }
                }
                return Ok(());
            }
            if rules.0.contact_switches() {
                switches.cancel_contacts(team, &mut conflicts)?;
            }
            for id in conflicts {
                if let Some(&key) = splits.get(&id) {
                    let g = &original[&key];
                    for p in &g.members {
                        d.owned.remove(&p.id);
                    }
                    d.owned.insert(key, g.clone());
                    restored.insert(key);
                } else if !restored.contains(&id) {
                    let mut g = original.get(&id).ok_or("missing proposal owner")?.clone();
                    if retry <= 10 && !switches.selected(id) && !switches.touched(id) {
                        Self::diffuse(self.model, self.seed, self.step, &mut g, retry as u64)?;
                    } else {
                        restored.insert(id);
                    }
                    d.owned.insert(id, g);
                }
            }
            splits.retain(|_, key| !restored.contains(key));
        }
        Err("unresolved distributed point overlaps".into())
    }

    pub fn advance(&mut self, team: &mut dyn Exchange) -> Result<Events> {
        self.advance_inner(team, None)
    }

    fn advance_inner(
        &mut self,
        team: &mut dyn Exchange,
        log: Option<&mut Vec<BondChange>>,
    ) -> Result<Events> {
        if self.step >= self.model.last_iteration() {
            return Err("distributed run reached its final step".into());
        }
        self.step += 1;
        let mut events = Events::default();
        let mut changes = Changes::default();
        let pop = crate::phases::measure("domain_population");
        let mut switches = match self.edit_population(team, &mut changes) {
            Ok(frozen) => Switches::with_frozen(frozen),
            Err(e) => {
                self.step -= 1;
                return Err(e);
            }
        };
        drop(pop);
        let proposing = crate::phases::measure("domain_proposals");
        let votes = match self.rules {
            Some(rules) => {
                switches.select(rules, &mut self.domain, self.seed, self.step)?;
                self.matches(team, rules, &mut events, &switches, &mut changes)?
            }
            None => BTreeMap::new(),
        };
        let d = &mut self.domain;
        drop(proposing);
        let reacting = crate::phases::measure("domain_reactions");
        let original = std::mem::take(&mut d.owned);
        let mut splits = BTreeMap::new();
        let mut mobile = vec![];
        for (&id, g) in &original {
            if switches.frozen(id) {
                d.owned.insert(id, g.clone());
                continue;
            }
            if let Some(rules) = self.rules {
                if let Some(&peer) = votes.get(&id) {
                    let own = d.sites[&id];
                    let other = d.sites[&peer];
                    let rule = rules
                        .get(own.key(), other.key())
                        .ok_or("missing distributed pair rule")?;
                    if rules.0.entries[rule.index].state_product.is_some() {
                        let moved = switches.contact(self.model, rules, g, other, rule)?;
                        d.owned.insert(id, moved);
                    } else if peer > id {
                        let mut joined = Self::bind(
                            self.model,
                            g.members[0],
                            other.point,
                            rule.kernel.radius(),
                        )?;
                        if self.stateful {
                            joined.states = vec![own.state, other.state];
                        }
                        d.owned.insert(id, joined);
                        events.associations += 1;
                        let class = rules.0.entries[rule.index].dimer_class(&self.model.templates);
                        events.formed[class] += 1;
                        events.cross += u64::from(other.rank != d.rank);
                    }
                    continue;
                }
                if switches.selected(id) {
                    let mut changed = g.clone();
                    switches.apply(&mut changed);
                    d.owned.insert(id, changed);
                    continue;
                }
                if g.members.len() == 2 {
                    let Some(rule) = rules.selected_release(g, self.seed, self.step)? else {
                        mobile.push(g.clone());
                        continue;
                    };
                    switches.release(rules, g, rule, self.seed, self.step)?;
                    for (i, &p) in g.members.iter().enumerate() {
                        splits.insert(p.id, id);
                        if switches.removals.contains_key(&p.id) {
                            continue;
                        }
                        let mut released = Group::new(vec![p])?;
                        if self.stateful {
                            released.states.push(g.state(i));
                            switches.apply(&mut released);
                        }
                        d.owned.insert(p.id, released);
                    }
                    continue;
                }
            }
            let mut group = g.clone();
            if !self.model.rules.changes.is_empty() {
                let mut rng = Stream::new(self.seed, self.step, id, 0, 3);
                if let Some(change) = self.model.selected_change(
                    group.members[0].kind,
                    &mut group.states,
                    || rng.uniform(),
                    |_| true,
                ) {
                    if let Some(label) = &change.observable {
                        crate::simulation::population::apply_delta(&mut self.switches, label, 1)?;
                    }
                    // A successful state update consumes this point's step.
                    d.owned.insert(id, group);
                    continue;
                }
            }
            mobile.push(group);
        }
        drop(reacting);
        let moving = crate::phases::measure("domain_diffusion");
        let work = |_: usize, groups: &mut [Group]| {
            for g in groups {
                Self::diffuse(self.model, self.seed, self.step, g, 0)?;
            }
            Ok(())
        };
        if let Some(pool) = self.model.workers.as_deref() {
            crate::workers::chunks(pool, &mut mobile, work)?;
        } else {
            work(0, &mut mobile)?;
        }
        for g in mobile {
            d.owned.insert(g.id(), g);
        }
        drop(moving);
        if let Some(rules) = self.rules {
            let checking = crate::phases::measure("domain_resolve");
            self.resolve(team, rules, &original, &mut splits, &mut switches, &votes)?;
            drop(checking);
            if self.population.is_some()
                && rules.0.entries.iter().any(|entry| {
                    entry
                        .coupling
                        .as_ref()
                        .is_some_and(|c| matches!(c.action, crate::reaction::ReleaseAction::Remove))
                })
            {
                self.commit_removals(team, &splits, &switches.removals)?;
            }
            switches.commit(&mut self.domain, rules, &mut self.switches, &votes)?;
            if !self.transitions.0.is_empty() {
                changes.commit(team, self, rules, &original, &votes, &splits)?;
            }
            // After conflict resolution only committed splits remain. The lower
            // endpoint owns each new dimer until the next migration.
            let mut log = log;
            if let Some(log) = log.as_deref_mut() {
                for (&id, &peer) in &votes {
                    if id < peer && self.domain.owned[&id].members.len() == 2 {
                        log.push(rules.change(Action::Bond, &self.domain.owned[&id])?);
                    }
                }
            }
            // Classify each surviving split from the original endpoints.
            // A canceled release must leave both the log and all bins unchanged.
            for (&id, &anchor) in &splits {
                if id != anchor {
                    continue;
                }
                let group = &original[&id];
                let class = group
                    .members
                    .iter()
                    .filter(|p| self.model.templates[p.kind].planar)
                    .count();
                events.broken[class] += 1;
                events.releases += 1;
                if let Some(log) = log.as_deref_mut() {
                    log.push(rules.change(Action::Break, group)?);
                }
            }
        }
        let d = &mut self.domain;
        events.migrated_dimers = d
            .owned()
            .filter(|g| g.members.len() == 2 && d.grid.owner(g.anchor()) != d.rank)
            .count() as u64;
        d.refresh(team)?;
        Ok(events)
    }
}

impl Dynamics<'_> {
    /// Write a rank-local trajectory with reciprocal partner IDs and a
    /// separate event table, including empty steps. Refuse to overwrite.
    pub(crate) fn run(
        &mut self,
        team: &mut dyn Exchange,
        end: u64,
        dir: &Path,
        rebalance: Option<crate::distributed::space::Rebalance>,
        profiling: crate::distributed::space::RunProfile,
        rank_output: bool,
    ) -> Result<()> {
        use std::{
            fs::{self, File},
            io::{BufWriter, Write},
        };
        if end < self.step {
            return Err("final step precedes distributed checkpoint".into());
        }
        let first = self.step;
        let profile_exchange = profiling.exchange;
        let mut startup = profiling.begin(team)?;
        let classified = self.rules.is_some_and(|r| r.0.multiple_dimer_classes());
        let io = || -> std::io::Result<_> {
            fs::create_dir_all(dir)?;
            let file = |name: &str| {
                File::create_new(dir.join(format!("{name}-{}.tsv", team.rank())))
                    .map(BufWriter::new)
            };
            let mut poses = (self.model.traj_write > 0)
                .then(|| file("particles"))
                .transpose()?;
            let mut counts = file("events")?;
            let states = if self.stateful { "\tstate" } else { "" };
            if let Some(writer) = &mut poses {
                writeln!(writer, "step\tid\tkind\tx\ty\tz\tpartner{states}")?;
            }
            let edits = if self.population.is_some() {
                "\tallocated\tcreated_ids\tremoved_ids"
            } else {
                ""
            };
            let classes = if classified {
                Events::CLASS_COLUMNS
            } else {
                ""
            };
            writeln!(counts,"step\tparticles\tdimers\tghosts\tproposals\tassociations\tcross\treleases\tmigrated_dimers{classes}{edits}")?;
            let mut trace = file("traffic")?;
            writeln!(trace,"step\trounds\tmessages\tbytes\tflags\tcommunication_ns\tstep_ns\tbefore\tafter\tpartition_ns")?;
            let exchange = if profile_exchange {
                let mut out = file("exchange")?;
                writeln!(out, "step\talltoall_calls\tallgather_calls\tidle_routes\tpack_ns\tpost_ns\twait_ns\tunpack_ns")?;
                Some(out)
            } else {
                None
            };
            Ok((poses, counts, trace, exchange))
        };
        let (mut poses, mut counts, mut trace, mut exchange) = io().map_err(|e| e.to_string())?;
        let mut outputs = output::RankOutput::start(self.model, dir, team.rank(), rank_output)
            .map_err(|e| e.to_string())?;
        let mut transitions = (team.rank() == 0 && self.model.transition_write.is_some())
            .then(|| File::create_new(dir.join("transition_matrix_time.dat")))
            .transpose()
            .map_err(|e| e.to_string())?;
        if let Some(timer) = &mut startup {
            timer.opened();
        }
        let mut e = Events::default();
        loop {
            let writing = crate::phases::measure("output");
            let t = self.step;
            if self
                .model
                .transition_write
                .is_some_and(|n| crate::Model::transition_due(t, first, end, n))
            {
                if let Some(report) = self.transition_report(team)? {
                    transitions
                        .as_mut()
                        .unwrap()
                        .write_all(&report)
                        .map_err(|e| e.to_string())?;
                }
            }
            if self.model.bonded_due(t, t == first, t == end) {
                super::groups::write(team, dir, t, self.model.optimized, |frame| {
                    self.write_groups(frame)
                })?;
            }
            outputs
                .record(self, dir, t == first, t == end)
                .map_err(|e| e.to_string())?;
            let mut count = 0;
            let mut dimers = 0;
            for g in self.domain.owned() {
                count += g.members.len();
                dimers += usize::from(g.members.len() == 2);
                let Some(poses) = poses
                    .as_mut()
                    .filter(|_| self.model.frame_due(t, first, end))
                else {
                    continue;
                };
                for (member, p) in g.members.iter().enumerate() {
                    let partner = g
                        .members
                        .iter()
                        .find(|q| q.id != p.id)
                        .map_or_else(|| "-".to_string(), |q| q.id.to_string());
                    let [x, y, z] = p.position;
                    write!(poses, "{t}\t{}\t{}\t{x}\t{y}\t{z}\t{partner}", p.id, p.kind)
                        .map_err(|e| e.to_string())?;
                    if self.stateful {
                        write!(poses, "\t{}", g.state(member)).map_err(|e| e.to_string())?;
                    }
                    writeln!(poses).map_err(|e| e.to_string())?;
                }
            }
            write!(
                counts,
                "{t}\t{count}\t{dimers}\t{}\t{}\t{}\t{}\t{}\t{}",
                self.domain.ghost_ids().count(),
                e.proposals,
                e.associations,
                e.cross,
                e.releases,
                e.migrated_dimers
            )
            .map_err(|e| e.to_string())?;
            if classified {
                for n in e.formed.into_iter().chain(e.broken) {
                    write!(counts, "\t{n}").map_err(|e| e.to_string())?;
                }
            }
            writeln!(
                counts,
                "{}",
                self.population
                    .as_ref()
                    .map_or_else(String::new, Population::row)
            )
            .map_err(|e| e.to_string())?;
            // The manifest and shards contain all keys for the next step.
            // Coincident restart and stream schedules publish one checkpoint.
            if t == end
                || (t > first && t.is_multiple_of(self.model.restart_write))
                || ((self.model.rng_write || self.model.checkpoint.is_some())
                    && self.model.archive_due(t, first))
            {
                outputs
                    .flush()
                    .and_then(|_| poses.as_mut().map_or(Ok(()), Write::flush))
                    .and_then(|_| counts.flush())
                    .map_err(|e| e.to_string())?;
                let _saving = crate::phases::measure("checkpoint");
                self.save(team, &dir.join(format!("restart-{t}")))?;
            }
            if t == first {
                if let Some(timer) = &mut startup {
                    timer.ready(team)?;
                }
            }
            drop(writing);
            if self.step == end {
                break;
            }
            if profile_exchange {
                team.begin_exchange_profile()?;
            }
            let mut meter = balance::Trace::new(team);
            let started = std::time::Instant::now();
            let next = self.advance_inner(&mut meter, outputs.pending());
            let elapsed = started.elapsed().as_nanos();
            let timing = profile_exchange
                .then(|| meter.team.finish_exchange_profile())
                .transpose()?;
            e = next?;
            if let (Some(out), Some(timing)) = (exchange.as_mut(), timing) {
                writeln!(
                    out,
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    self.step,
                    timing.alltoall_calls,
                    timing.allgather_calls,
                    timing.idle_routes,
                    timing.pack_ns,
                    timing.post_ns,
                    timing.wait_ns,
                    timing.unpack_ns,
                )
                .map_err(|e| e.to_string())?;
            }
            let load = |d: &Domain| d.owned().map(|g| g.members.len()).sum::<usize>();
            let before = load(&self.domain);
            let mut partition = 0;
            if let Some(mode) = rebalance.filter(|m| self.step.is_multiple_of(m.every)) {
                let start = std::time::Instant::now();
                self.repartition(meter.team, mode.hierarchical)?;
                partition = start.elapsed().as_nanos();
            }
            writeln!(
                trace,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{before}\t{}\t{partition}",
                self.step,
                meter.rounds,
                meter.messages,
                meter.bytes,
                meter.flags,
                meter.nanos,
                elapsed,
                load(&self.domain)
            )
            .map_err(|e| e.to_string())?;
        }
        if let Some(timer) = startup {
            timer.save(dir, first)?;
        }
        outputs.flush().map_err(|e| e.to_string())?;
        if let Some(mut out) = exchange {
            out.flush().map_err(|e| e.to_string())?;
        }
        poses
            .as_mut()
            .map_or(Ok(()), Write::flush)
            .and_then(|_| counts.flush())
            .and_then(|_| trace.flush())
            .map_err(|e| e.to_string())
    }
}
