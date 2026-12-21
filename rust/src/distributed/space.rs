//! Rank-local, single-site point complexes in a reflecting rectangular box.
//! Motion follows the lowest ID. Contact work follows the spatial cell of
//! the smaller endpoint, even when a distant member belongs to a long body.
mod dynamics;
use super::{put, take, Exchange};
use crate::{
    input::Vec3, rigid, simulation::Particle, spatial, workers::Workers, ComplexId, Contact,
    Endpoint, ParticleId, Result,
};
pub use dynamics::{Dynamics, Events};
use std::collections::{BTreeMap, BTreeSet};

/// Cartesian cells numbered with x changing fastest. Interior faces
/// belong to the cell on their positive side.
#[derive(Clone, Debug)]
pub struct Grid {
    size: Vec3,
    cuts: [Vec<f64>; 3],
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
            (1..shape[d])
                .map(|i| size[d] * (i as f64 / shape[d] as f64 - 0.5))
                .collect()
        });
        Ok(Self { size, cuts, ranks })
    }
    fn cell(&self, p: Vec3) -> [usize; 3] {
        std::array::from_fn(|d| self.cuts[d].partition_point(|&v| v <= p[d]))
    }
    fn rank(&self, [x, y, z]: [usize; 3]) -> usize {
        x + (1 + self.cuts[0].len()) * (y + (1 + self.cuts[1].len()) * z)
    }
    pub fn owner(&self, p: Vec3) -> usize {
        self.rank(self.cell(p))
    }
    fn visit(&self, p: Vec3, r: f64, mut send: impl FnMut(usize)) {
        // Include exact ties even if a subtraction rounded onto the face.
        let lo = self.cell(p.map(|v| (v - r).next_down()));
        let hi = self.cell(p.map(|v| (v + r).next_up()));
        for z in lo[2]..=hi[2] {
            for y in lo[1]..=hi[1] {
                for x in lo[0]..=hi[0] {
                    send(self.rank([x, y, z]));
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

#[derive(Debug, Clone, PartialEq)]
pub struct Group(Vec<Member>, BTreeMap<u64, [f64; 2]>);
impl Group {
    pub fn new(mut members: Vec<Member>) -> Result<Self> {
        members.sort_by_key(|p| p.id);
        if members.is_empty() || members.windows(2).any(|w| w[0].id == w[1].id) {
            return Err("empty body or repeated member".into());
        }
        Ok(Self(members, BTreeMap::new()))
    }
    pub fn members(&self) -> &[Member] {
        &self.0
    }
    pub fn id(&self) -> u64 {
        self.0[0].id
    }
    pub fn anchor(&self) -> Vec3 {
        self.0[0].position
    }
    /// Apply a serial rigid-body proposal around the supplied pivot.
    pub fn transform(
        &mut self,
        size: Vec3,
        pivot: Vec3,
        translation: Vec3,
        angles: Vec3,
    ) -> Result<()> {
        let mut points: Vec<_> = self
            .0
            .iter()
            .map(|p| Particle {
                id: ParticleId(p.id),
                kind: p.kind,
                center: p.position,
                offsets: vec![],
                states: vec![],
            })
            .collect();
        let slots: Vec<_> = (0..points.len()).collect();
        if rigid::apply(&mut points, &slots, pivot, size, translation, angles)? {
            for (p, q) in self.0.iter_mut().zip(points) {
                p.position = q.center;
            }
        }
        Ok(())
    }
    fn pack(&self, out: &mut Vec<u8>) {
        put(out, self.0.len() as u64);
        for p in &self.0 {
            p.pack(out)
        }
        put(out, self.1.len() as u64);
        for (&peer, &[distance, weight]) in &self.1 {
            put(out, peer);
            put(out, distance.to_bits());
            put(out, weight.to_bits());
        }
    }
    fn unpack(data: &mut &[u8]) -> Result<Self> {
        let n = take(data)?;
        let mut members = Vec::new();
        for _ in 0..n {
            members.push(Member::unpack(data)?);
        }
        let mut group = Self::new(members)?;
        for _ in 0..take(data)? {
            let peer = take(data)?;
            let values = [f64::from_bits(take(data)?), f64::from_bits(take(data)?)];
            if peer <= group.id()
                || !values.iter().all(|v| v.is_finite() && *v > 0.)
                || group.1.insert(peer, values).is_some()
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
            || g.0.iter().any(|p| {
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
        self.halo(team)
    }
    fn halo(&mut self, team: &mut dyn Exchange) -> Result<()> {
        self.sites.clear();
        let mut mail = Mail::new();
        let mut ids = BTreeSet::new();
        for g in self.owned.values() {
            for &point in &g.0 {
                if !ids.insert(point.id) {
                    return Err("repeated owned ID".into());
                }
                self.grid.visit(point.position, self.radius, |dst| {
                    if dst == self.rank {
                        self.sites.insert(
                            point.id,
                            Site {
                                body: g.id(),
                                free: g.0.len() == 1,
                                rank: self.rank,
                                point,
                            },
                        );
                    } else {
                        let out = mail.entry(dst).or_default();
                        put(out, g.id());
                        out.push(u8::from(g.0.len() == 1));
                        point.pack(out);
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
                let free = flag == 1;
                let point = Member::unpack(&mut data)?;
                if ids.contains(&point.id)
                    || self
                        .sites
                        .insert(
                            point.id,
                            Site {
                                body,
                                free,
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
        Ok(())
    }
    pub fn contacts(&self, pool: Option<&dyn Workers>) -> Result<Vec<Contact>> {
        if !self.current {
            return Err("contact search requires fresh ghosts".into());
        }
        let sites = self.sites.values().map(|s| spatial::Point {
            key: Endpoint::new(s.point.id, 0),
            owner: ComplexId(ParticleId(s.body)),
            position: s.point.position,
        });
        let mut hits = spatial::collect_region(sites, self.radius, 0, None, pool, |c| {
            self.grid.owner(self.sites[&c.a.particle.0].point.position) == self.rank
        })?;
        hits.sort_by_key(|c| (c.a, c.b));
        Ok(hits)
    }
}
