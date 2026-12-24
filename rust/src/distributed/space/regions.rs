//! Distributed broad phase for rigid complexes. A cell sees only the
//! spherical bounds intersecting it. Whole complexes stay with their
//! original owners while cells propagate minima over shared bounds.
use super::{put, take, Exchange, Grid, Result, Vec3};
use std::collections::{BTreeMap, BTreeSet};

/// A conservative bound around a complex or a proposed configuration.
/// A region may have several bounds on one owner, e.g. after a split.
#[derive(Debug, Clone, Copy)]
pub struct Envelope {
    pub id: u64,
    pub center: Vec3,
    pub radius: f64,
}

/// The smallest stable ID in a connected region and its current owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Region {
    pub id: u64,
    pub owner: usize,
}

pub(super) type Mail = BTreeMap<usize, Vec<u8>>;

/// Keep same-rank contributions local even on a single-cell grid.
pub(super) fn exchange<E: Exchange + ?Sized>(
    team: &mut E,
    mut mail: Mail,
) -> Result<Vec<(usize, Vec<u8>)>> {
    let local = mail.remove(&team.rank());
    let mut messages = team.neighbors(mail.into_iter().collect())?;
    if let Some(bytes) = local {
        messages.push((team.rank(), bytes));
    }
    Ok(messages)
}

pub(super) fn any<E: Exchange + ?Sized>(team: &mut E, changed: bool) -> Result<bool> {
    let flags = team.gather(&[u8::from(changed)])?;
    if flags.len() != team.size() || flags.iter().any(|f| !matches!(f.as_slice(), [0 | 1])) {
        return Err("inconsistent region convergence flags".into());
    }
    Ok(flags.iter().any(|f| f[0] == 1))
}

impl Envelope {
    fn write(self, out: &mut Vec<u8>) {
        put(out, self.id);
        for x in self.center.into_iter().chain([self.radius]) {
            put(out, x.to_bits());
        }
    }

    fn read(bytes: &mut &[u8]) -> Result<Self> {
        let id = take(bytes)?;
        let mut center = [0.; 3];
        for x in &mut center {
            *x = f64::from_bits(take(bytes)?);
        }
        let radius = f64::from_bits(take(bytes)?);
        Ok(Self { id, center, radius })
    }
}

fn root(parents: &mut [usize], mut i: usize) -> usize {
    while parents[i] != i {
        parents[i] = parents[parents[i]];
        i = parents[i];
    }
    i
}

// Sweep the left faces of all bounds in one cell. Store a spanning
// forest instead of a list of every pair in a dense contact region.
fn blocks(mut bounds: Vec<(Envelope, Region)>) -> Vec<Vec<Region>> {
    let left = |e: &Envelope| (e.center[0] - e.radius).next_down();
    bounds.sort_by(|a, b| left(&a.0).total_cmp(&left(&b.0)));
    let mut parents: Vec<_> = (0..bounds.len()).collect();
    for (i, (a, _)) in bounds.iter().enumerate() {
        for (j, (b, _)) in bounds.iter().enumerate().skip(i + 1) {
            if left(b) > (a.center[0] + a.radius).next_up() {
                break;
            }
            let d2 = (0..3)
                .map(|k| (a.center[k] - b.center[k]).powi(2))
                .sum::<f64>();
            if d2 <= (a.radius + b.radius).next_up().powi(2).next_up() {
                let x = root(&mut parents, i);
                let y = root(&mut parents, j);
                parents[x.max(y)] = x.min(y);
            }
        }
    }
    let mut groups = BTreeMap::<usize, BTreeSet<Region>>::new();
    for (i, (_, region)) in bounds.into_iter().enumerate() {
        groups
            .entry(root(&mut parents, i))
            .or_default()
            .insert(region);
    }
    groups
        .into_values()
        .filter(|g| g.len() > 1)
        .map(|g| g.into_iter().collect())
        .collect()
}

impl Grid {
    /// Resolve transitive contacts across any number of cells. Return
    /// exactly the local IDs. All ranks participate, including empty cells.
    /// IDs are global and every instance of an ID has one common owner.
    pub fn contact_regions<E: Exchange + ?Sized>(
        &self,
        team: &mut E,
        local: &[Envelope],
    ) -> Result<BTreeMap<u64, Region>> {
        if team.size() != self.ranks {
            return Err("region grid and exchange size disagree".into());
        }
        let mut labels = BTreeMap::new();
        let mut headers = Mail::new();
        let mut cells = BTreeMap::<u64, BTreeSet<usize>>::new();
        for &e in local {
            if e.radius < 0. || !e.radius.is_finite() || !e.center.iter().all(|x| x.is_finite()) {
                return Err("invalid complex envelope".into());
            }
            labels.insert(
                e.id,
                Region {
                    id: e.id,
                    owner: team.rank(),
                },
            );
            self.visit(e.center, e.radius, |dst| {
                e.write(headers.entry(dst).or_default());
                cells.entry(e.id).or_default().insert(dst);
            });
        }
        let mut bounds = Vec::new();
        let mut known = BTreeMap::new();
        for (src, packet) in exchange(team, headers)? {
            let mut bytes = packet.as_slice();
            while !bytes.is_empty() {
                let e = Envelope::read(&mut bytes)?;
                let region = Region {
                    id: e.id,
                    owner: src,
                };
                if known
                    .insert(region.id, region)
                    .is_some_and(|old| old != region)
                {
                    return Err("complex has multiple owners".into());
                }
                bounds.push((e, region));
            }
        }
        let groups = blocks(bounds);
        loop {
            let mut proposals = Mail::new();
            for group in &groups {
                let leader = group.iter().map(|r| known[&r.id]).min().unwrap();
                for r in group {
                    if known[&r.id] > leader {
                        let out = proposals.entry(r.owner).or_default();
                        put(out, r.id);
                        put(out, leader.id);
                        put(out, leader.owner as u64);
                    }
                }
            }
            let mut changed = BTreeSet::new();
            for (_, packet) in exchange(team, proposals)? {
                let mut bytes = packet.as_slice();
                while !bytes.is_empty() {
                    let id = take(&mut bytes)?;
                    let leader = Region {
                        id: take(&mut bytes)?,
                        owner: take(&mut bytes)? as usize,
                    };
                    let old = labels.get_mut(&id).ok_or("misrouted region label")?;
                    if *old > leader {
                        *old = leader;
                        changed.insert(id);
                    }
                }
            }
            if !any(team, !changed.is_empty())? {
                return Ok(labels);
            }
            let mut updates = Mail::new();
            for id in changed {
                for &dst in &cells[&id] {
                    let out = updates.entry(dst).or_default();
                    put(out, id);
                    put(out, labels[&id].id);
                    put(out, labels[&id].owner as u64);
                }
            }
            for (_, packet) in exchange(team, updates)? {
                let mut bytes = packet.as_slice();
                while !bytes.is_empty() {
                    let id = take(&mut bytes)?;
                    let leader = Region {
                        id: take(&mut bytes)?,
                        owner: take(&mut bytes)? as usize,
                    };
                    *known.get_mut(&id).ok_or("unknown region update")? = leader;
                }
            }
        }
    }
}
