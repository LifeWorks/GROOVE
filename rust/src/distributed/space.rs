//! Rank-local points and rigid complexes in boxes and spherical containers.
//! Motion follows the lowest ID. Contact work follows the spatial cell of
//! the smaller endpoint, even when a distant member belongs to a long body.
mod assemblies;
mod clock;
mod dynamics;
mod groups;
mod regions;
mod statistics;
mod timing;
pub(crate) use timing::{RunProfile, StartupMode};
#[cfg(test)]
mod tests;
use super::{put, take, Exchange};
use crate::{
    input::Vec3, rigid, simulation::Particle, spatial, workers::Workers, ComplexId, Contact,
    Endpoint, ParticleId, Result,
};
pub use assemblies::{Assemblies, AssemblyEvents};
pub use dynamics::{Dynamics, Events};
pub use regions::{Envelope, Region};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
pub(crate) struct Rebalance {
    pub every: u64,
    pub hierarchical: bool,
}

/// Cartesian cells numbered with x changing fastest. Interior faces
/// belong to the cell on their positive side.
#[derive(Clone, Debug)]
pub struct Grid {
    size: Vec3,
    shape: [usize; 3],
    cuts: [Vec<Vec<f64>>; 3],
    ranks: usize,
}
impl Grid {
    pub fn new(size: Vec3, shape: [usize; 3]) -> Result<Self> {
        if shape.contains(&0) || size.iter().any(|s| !s.is_finite() || *s <= 0.) {
            return Err("invalid domain dimensions".into());
        }
        let ranks = shape
            .into_iter()
            .try_fold(1usize, usize::checked_mul)
            .ok_or("invalid domain count")?;
        let cuts = std::array::from_fn(|d| {
            vec![(1..shape[d])
                .map(|i| size[d] * (i as f64 / shape[d] as f64 - 0.5))
                .collect()]
        });
        Ok(Self {
            size,
            shape,
            cuts,
            ranks,
        })
    }
    // For hierarchical grids, boundaries depend on all preceding
    // coordinates. The common one-entry case is the Cartesian grid.
    fn boundaries(&self, axis: usize, parent: usize) -> &[f64] {
        let sets = &self.cuts[axis];
        &sets[if sets.len() == 1 { 0 } else { parent }]
    }

    fn component(&self, axis: usize, parent: usize, position: f64) -> usize {
        self.boundaries(axis, parent)
            .partition_point(|&cut| cut <= position)
    }

    fn prefix(&self, p: Vec3, axes: usize) -> usize {
        let mut parent = 0;
        let mut stride = 1;
        for (axis, &position) in p.iter().take(axes).enumerate() {
            parent += stride * self.component(axis, parent, position);
            stride *= self.shape[axis];
        }
        parent
    }

    pub fn owner(&self, p: Vec3) -> usize {
        self.prefix(p, 3)
    }

    fn visit(&self, p: Vec3, r: f64, mut send: impl FnMut(usize)) {
        // Each intersected x slab may have its own y cuts, and each
        // column its own z cuts. Include exact ties on either side.
        let range = |axis: usize, parent| {
            let lo = self.component(axis, parent, (p[axis] - r).next_down());
            let hi = self.component(axis, parent, (p[axis] + r).next_up());
            lo..=hi
        };
        let [nx, ny, _] = self.shape;
        if self.cuts[1].len() == 1 && self.cuts[2].len() == 1 {
            let xs = range(0, 0);
            let ys = range(1, 0);
            for z in range(2, 0) {
                for y in ys.clone() {
                    for x in xs.clone() {
                        send(x + nx * (y + ny * z));
                    }
                }
            }
        } else {
            for x in range(0, 0) {
                for y in range(1, x) {
                    let xy = x + nx * y;
                    for z in range(2, xy) {
                        send(xy + nx * ny * z);
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Member {
    pub id: u64,
    pub kind: usize,
    pub position: Vec3,
}
impl Member {
    fn pack(self, out: &mut Vec<u8>) {
        put(out, self.id);
        put(out, self.kind as u64);
        for x in self.position {
            put(out, x.to_bits())
        }
    }
    fn unpack(data: &mut &[u8]) -> Result<Self> {
        let id = take(data)?;
        let kind = take(data)? as usize;
        let mut position = [0.; 3];
        for x in &mut position {
            *x = f64::from_bits(take(data)?);
        }
        Ok(Self { id, kind, position })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Previous {
    distance: f64,
    weight: f64,
    // A past partner may have left the halo before checkpointing.
    peer_state: usize,
    // After a contact transition, use the previous channel for survival.
    source: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    members: Vec<Member>,
    history: BTreeMap<u64, Previous>,
    // Empty in the original point protocol. Stateful groups have one
    // single-site index per member, in stable ID order.
    states: Vec<usize>,
    // Reaction order selects the retained clock. The migrating owner
    // carries one clock per tracked kind, including absent kinds.
    clocks: Vec<u64>,
}
impl Group {
    pub fn new(mut members: Vec<Member>) -> Result<Self> {
        members.sort_by_key(|p| p.id);
        if members.is_empty() || members.windows(2).any(|w| w[0].id == w[1].id) {
            return Err("empty body or repeated member".into());
        }
        Ok(Self {
            members,
            history: BTreeMap::new(),
            states: vec![],
            clocks: vec![],
        })
    }
    /// State indices parallel to members, or an empty slice for stateless points.
    pub fn states(&self) -> &[usize] {
        &self.states
    }
    fn state(&self, index: usize) -> usize {
        self.states.get(index).copied().unwrap_or(0)
    }
    pub fn members(&self) -> &[Member] {
        &self.members
    }
    pub fn id(&self) -> u64 {
        self.members[0].id
    }
    pub fn anchor(&self) -> Vec3 {
        self.members[0].position
    }
    /// Apply a serial rigid-body proposal around the supplied pivot.
    pub fn transform(
        &mut self,
        size: Vec3,
        pivot: Vec3,
        translation: Vec3,
        angles: Vec3,
    ) -> Result<()> {
        self.transform_in(size, None, pivot, translation, angles)
    }

    fn transform_in(
        &mut self,
        size: Vec3,
        model: Option<&crate::Model>,
        pivot: Vec3,
        translation: Vec3,
        angles: Vec3,
    ) -> Result<()> {
        let mut points: Vec<_> = self
            .members
            .iter()
            .map(|p| Particle {
                id: ParticleId(p.id),
                kind: p.kind,
                center: p.position,
                offsets: model
                    .filter(|m| {
                        m.templates[p.kind].fiber && m.templates[p.kind].sites[0].offset[0] != 0.
                    })
                    .map_or_else(Vec::new, |m| vec![m.templates[p.kind].sites[0].offset]),
                states: vec![],
            })
            .collect();
        if let Some(r) = model.and_then(crate::Model::sphere_radius) {
            crate::sphere::rotate_group(&mut points, pivot, angles);
            crate::sphere::reflect_group(&mut points, translation, r)?;
        } else {
            let slots: Vec<_> = (0..points.len()).collect();
            if !rigid::apply(&mut points, &slots, pivot, size, translation, angles)? {
                return Ok(());
            }
        }
        for (p, q) in self.members.iter_mut().zip(points) {
            p.position = q.center;
        }
        Ok(())
    }
    fn pack(&self, out: &mut Vec<u8>) {
        // A group always contains at least one point. A zero prefix
        // introduces a stateful group on the wire and in v2 shards.
        if !self.clocks.is_empty() {
            // A third zero introduces clocks before the ordinary header.
            for n in [0, 0, 0, self.clocks.len() as u64] {
                put(out, n);
            }
            for &time in &self.clocks {
                put(out, time);
            }
        }
        let sourced = self.history.values().any(|p| p.source.is_some());
        if !self.states.is_empty() {
            put(out, 0);
            if sourced {
                // A second zero marks histories with a source rule in v3.
                put(out, 0);
            }
        }
        put(out, self.members.len() as u64);
        for (i, p) in self.members.iter().enumerate() {
            p.pack(out);
            if !self.states.is_empty() {
                put(out, self.states[i] as u64);
            }
        }
        put(out, self.history.len() as u64);
        for (&peer, prior) in &self.history {
            put(out, peer);
            put(out, prior.distance.to_bits());
            put(out, prior.weight.to_bits());
            if !self.states.is_empty() {
                put(out, prior.peer_state as u64);
                if sourced {
                    put(out, prior.source.map_or(0, |index| index as u64 + 1));
                }
            }
        }
    }
    fn header(data: &mut &[u8]) -> Result<(u64, bool, u64)> {
        let tag = take(data)?;
        let n = if tag == 0 { take(data)? } else { tag };
        let sourced = n == 0;
        let n = if sourced { take(data)? } else { n };
        Ok((tag, sourced, n))
    }

    fn unpack(data: &mut &[u8]) -> Result<Self> {
        let mut header = Self::header(data)?;
        let mut clocks = vec![];
        if header.2 == 0 {
            for _ in 0..take(data)? {
                clocks.push(take(data)?);
            }
            if clocks.is_empty() {
                return Err("empty point clock list".into());
            }
            header = Self::header(data)?;
        }
        let (tag, sourced, n) = header;
        let mut members = Vec::new();
        let mut states = Vec::new();
        for _ in 0..n {
            members.push(Member::unpack(data)?);
            if tag == 0 {
                states.push(take(data)? as usize);
            }
        }
        if tag == 0 && !members.windows(2).all(|p| p[0].id < p[1].id) {
            return Err("unordered stateful group".into());
        }
        let mut group = Self::new(members)?;
        group.states = states;
        group.clocks = clocks;
        for _ in 0..take(data)? {
            let peer = take(data)?;
            let values = [f64::from_bits(take(data)?), f64::from_bits(take(data)?)];
            let prior = Previous {
                distance: values[0],
                weight: values[1],
                peer_state: if tag == 0 { take(data)? as usize } else { 0 },
                source: if sourced {
                    (take(data)? as usize).checked_sub(1)
                } else {
                    None
                },
            };
            if peer <= group.id()
                || !values.iter().all(|v| v.is_finite() && *v > 0.)
                || group.history.insert(peer, prior).is_some()
            {
                return Err("invalid encounter record".into());
            }
        }
        Ok(group)
    }
}

type Mail = BTreeMap<usize, Vec<u8>>;
#[derive(Clone, Copy)]
struct Site {
    body: u64,
    free: bool,
    state: usize,
    rank: usize,
    point: Member,
}

/// An owner keeps entire bodies. The search index contains local sites
/// and transient copies of individual remote sites, never remote bodies.
pub struct Domain {
    grid: Grid,
    rank: usize,
    radius: f64,
    owned: BTreeMap<u64, Group>,
    sites: BTreeMap<u64, Site>,
    current: bool,
}
impl Domain {
    pub fn new(
        grid: Grid,
        rank: usize,
        radius: f64,
        initial: impl IntoIterator<Item = Group>,
    ) -> Result<Self> {
        if rank >= grid.ranks || !radius.is_finite() || radius <= 0. {
            return Err("invalid domain or radius".into());
        }
        let mut s = Self {
            grid,
            rank,
            radius,
            owned: BTreeMap::new(),
            sites: BTreeMap::new(),
            current: false,
        };
        for g in initial {
            s.insert(g)?;
        }
        Ok(s)
    }
    fn insert(&mut self, g: Group) -> Result<()> {
        if self.grid.owner(g.anchor()) != self.rank
            || self.owned.contains_key(&g.id())
            || g.members.iter().any(|p| {
                p.position
                    .iter()
                    .enumerate()
                    .any(|(d, x)| !x.is_finite() || x.abs() > self.grid.size[d] * 0.5 + 1e-10)
            })
        {
            return Err("inconsistent owner or position".into());
        }
        self.owned.insert(g.id(), g);
        Ok(())
    }
    pub fn owned(&self) -> impl Iterator<Item = &Group> {
        self.owned.values()
    }
    /// Current local or ghost site state. Unlabeled point sites have index zero.
    pub fn site_state(&self, id: u64) -> Option<usize> {
        self.sites.get(&id).map(|s| s.state)
    }
    pub fn ghost_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.sites
            .values()
            .filter(|s| s.rank != self.rank)
            .map(|s| s.point.id)
    }
    pub fn advance(
        &mut self,
        team: &mut dyn Exchange,
        mut motion: impl FnMut(&mut Group) -> Result<()>,
    ) -> Result<()> {
        self.current = false;
        for group in self.owned.values_mut() {
            motion(group)?;
        }
        self.refresh(team)
    }
    /// Route directly to the new owner, then build a fresh halo. Empty
    /// owners participate in both rounds and may receive new bodies.
    pub fn refresh(&mut self, team: &mut dyn Exchange) -> Result<()> {
        let migration = crate::phases::measure("migration");
        if (team.rank(), team.size()) != (self.rank, self.grid.ranks) {
            return Err("wrong domain team".into());
        }
        self.current = false;
        self.sites.clear();
        let mut mail = Mail::new();
        for (_, g) in std::mem::take(&mut self.owned) {
            let dst = self.grid.owner(g.anchor());
            if dst == self.rank {
                self.insert(g)?;
            } else {
                g.pack(mail.entry(dst).or_default());
            }
        }
        for (_, packet) in team.neighbors(mail.into_iter().collect())? {
            let mut data = &packet[..];
            while !data.is_empty() {
                self.insert(Group::unpack(&mut data)?)?;
            }
        }
        drop(migration);
        self.halo(team)
    }
    fn halo(&mut self, team: &mut dyn Exchange) -> Result<()> {
        self.halo_with_votes(team, std::iter::empty(), None)
            .map(drop)
    }

    // On the first trial, report each mutually selected endpoint to
    // the ranks that saw it *before* motion. Its new position may lie
    // outside their halos, or its new owner may be on another rank.
    fn halo_with_votes(
        &mut self,
        team: &mut dyn Exchange,
        selected: impl Iterator<Item = u64>,
        free_trial_radius: Option<f64>,
    ) -> Result<BTreeSet<u64>> {
        // A regular site uses bits 0 (free) and 1 (state). A selection
        // is just an ID and this tag, in the same neighbor exchange.
        let _timer = crate::phases::measure("halo");
        const SELECTED: u8 = 4;
        let mut occupied = BTreeSet::new();
        let mut mail = Mail::new();
        for id in selected {
            occupied.insert(id);
            self.grid
                .visit(self.sites[&id].point.position, self.radius, |dst| {
                    if dst != self.rank {
                        let out = mail.entry(dst).or_default();
                        put(out, id);
                        out.push(SELECTED);
                    }
                });
        }
        // Old votes use the full previous halo above. A plain overlap
        // trial needs only free endpoints close to the new owner of a
        // potential conflict. Refresh always rebuilds the full halo.
        let radius = free_trial_radius.unwrap_or(self.radius);
        self.sites.clear();
        let mut ids = BTreeSet::new();
        for g in self.owned.values() {
            for (index, &point) in g.members.iter().enumerate() {
                if !ids.insert(point.id) {
                    return Err("repeated owned ID".into());
                }
                if free_trial_radius.is_some() && g.members.len() != 1 {
                    continue;
                }
                self.grid.visit(point.position, radius, |dst| {
                    if dst == self.rank {
                        self.sites.insert(
                            point.id,
                            Site {
                                body: g.id(),
                                free: g.members.len() == 1,
                                state: g.state(index),
                                rank: self.rank,
                                point,
                            },
                        );
                    } else {
                        let out = mail.entry(dst).or_default();
                        put(out, g.id());
                        let tagged = !g.states.is_empty();
                        out.push(u8::from(g.members.len() == 1) | (u8::from(tagged) << 1));
                        point.pack(out);
                        if tagged {
                            put(out, g.state(index) as u64);
                        }
                    }
                });
            }
        }
        for (rank, packet) in team.neighbors(mail.into_iter().collect())? {
            let mut data = &packet[..];
            while !data.is_empty() {
                let body = take(&mut data)?;
                let (&flag, tail) = data.split_first().ok_or("missing occupancy")?;
                data = tail;
                if flag == SELECTED {
                    occupied.insert(body);
                    continue;
                }
                let free = flag & 1 == 1;
                let point = Member::unpack(&mut data)?;
                let state = if flag & 2 == 0 {
                    0
                } else {
                    take(&mut data)? as usize
                };
                if ids.contains(&point.id)
                    || self
                        .sites
                        .insert(
                            point.id,
                            Site {
                                body,
                                free,
                                state,
                                rank,
                                point,
                            },
                        )
                        .is_some()
                {
                    return Err("multiple owners for site".into());
                }
            }
        }
        self.current = true;
        Ok(occupied)
    }
    pub fn contacts(&self, pool: Option<&dyn Workers>) -> Result<Vec<Contact>> {
        self.contacts_at(pool, self.radius, |_| true, |point| point.position)
    }
    // Ownership follows centers, even if the interface is across a slab.
    fn contacts_at(
        &self,
        pool: Option<&dyn Workers>,
        radius: f64,
        include: impl Fn(&Site) -> bool,
        position: impl Fn(Member) -> Vec3,
    ) -> Result<Vec<Contact>> {
        if !self.current {
            return Err("contact search requires fresh ghosts".into());
        }
        let sites = self
            .sites
            .values()
            .filter(|s| include(s))
            .map(|s| spatial::Point {
                key: Endpoint::new(s.point.id, 0),
                owner: ComplexId(ParticleId(s.body)),
                position: position(s.point),
            });
        let mut hits = spatial::collect_region(sites, radius, 0, None, pool, |c| {
            self.grid.owner(self.sites[&c.a.particle.0].point.position) == self.rank
        })?;
        hits.sort_by_key(|c| (c.a, c.b));
        Ok(hits)
    }
}
