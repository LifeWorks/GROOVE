//! Membership is constant for a segment. A rank needs only the group
//! mobility to replay draws for a component owned by another rank.
use super::{put, take, Model, Particle, Resident, Result, Simulation};
use crate::{input::Vec3, math::Rng};
use std::collections::HashMap;

struct Group {
    ids: Vec<usize>,
    d: Vec3,
    dr: Vec3,
}

#[derive(Default)]
pub(super) struct Groups {
    groups: Vec<Group>,
    by_member: HashMap<usize, usize>,
}

pub(super) fn encode(sim: &Simulation<'_>, data: &mut Vec<u8>) -> Result<()> {
    put(data, sim.complexes.groups.len() as u64);
    for ids in &sim.complexes.groups {
        let body = crate::rigid::component(sim.model, &sim.particles, ids)?;
        put(data, ids.len() as u64);
        for &id in ids {
            put(data, id as u64);
        }
        for x in body.d.into_iter().chain(body.dr) {
            put(data, x.to_bits());
        }
    }
    Ok(())
}

impl Groups {
    pub(super) fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }

    pub(super) fn motions(&self) -> impl Iterator<Item = (usize, Vec3, Vec3)> + '_ {
        self.groups.iter().map(|g| (g.ids[0], g.d, g.dr))
    }
    pub(super) fn decode(m: &Model, rows: &mut &[u8]) -> Result<Self> {
        let total = m.templates.iter().map(|t| t.copies).sum::<usize>();
        let n = take(rows)?;
        if n > total as u64 / 2 {
            return Err("too many resident groups".into());
        }
        let mut result = Self::default();
        for g in 0..n as usize {
            let length = take(rows)?;
            if length < 2 || length > total as u64 {
                return Err("invalid resident group size".into());
            }
            let mut ids = Vec::new();
            for _ in 0..length {
                let id = take(rows)?;
                if id >= total as u64
                    || ids.last().is_some_and(|&i| i >= id as usize)
                    || result.by_member.insert(id as usize, g).is_some()
                {
                    return Err("invalid resident membership".into());
                }
                ids.push(id as usize);
            }
            if result
                .groups
                .last()
                .is_some_and(|group| group.ids[0] >= ids[0])
            {
                return Err("unordered resident groups".into());
            }
            let mut mobility = || -> Result<Vec3> {
                let mut v = [0.; 3];
                for x in &mut v {
                    *x = f64::from_bits(take(rows)?);
                    if !x.is_finite() || *x < 0. {
                        return Err("invalid resident mobility".into());
                    }
                }
                Ok(v)
            };
            result.groups.push(Group {
                ids,
                d: mobility()?,
                dr: mobility()?,
            });
        }
        Ok(result)
    }

    pub(super) fn linked(&self, id: usize) -> bool {
        self.by_member.contains_key(&id)
    }

    pub(super) fn advance(&self, m: &Model, owned: &mut [Particle], rng: &mut Rng) -> Result<()> {
        self.apply(m, owned, |d, dr, local| {
            if !local {
                rng.skip_motion(d, dr);
                return None;
            }
            Some((rng.displacement(d, m.dt), rng.displacement(dr, m.dt)))
        })
    }

    pub(super) fn apply(
        &self,
        m: &Model,
        owned: &mut [Particle],
        mut draw: impl FnMut(Vec3, Vec3, bool) -> Option<(Vec3, Vec3)>,
    ) -> Result<()> {
        for g in &self.groups {
            let local = owned
                .binary_search_by_key(&(g.ids[0] as u64), |p| p.id.0)
                .is_ok();
            let Some((delta, angles)) = draw(g.d, g.dr, local) else {
                continue;
            };
            let slots = g
                .ids
                .iter()
                .map(|&id| {
                    owned
                        .binary_search_by_key(&(id as u64), |p| p.id.0)
                        .map_err(|_| "missing resident component member")
                })
                .collect::<std::result::Result<Vec<_>, _>>()?;
            let body = crate::rigid::component(m, owned, &slots)?;
            if body.d != g.d || body.dr != g.dr {
                return Err("inconsistent group mobility".into());
            }
            crate::rigid::move_component(m, owned, &slots, body.center, delta, angles)?;
        }
        Ok(())
    }
}

// A packet can interleave groups and singletons in ID order. Remember
// the first member's owner until every member of that group has arrived.
#[derive(Default)]
pub(super) struct Routes(HashMap<usize, (usize, usize)>);

impl Routes {
    pub(super) fn owner(&mut self, r: &Resident<'_>, p: &Particle) -> Result<usize> {
        let id = usize::try_from(p.id.0).map_err(|_| "invalid resident ID")?;
        let Some(&g) = r.groups.by_member.get(&id) else {
            return r.owner(p);
        };
        let ids = &r.groups.groups[g].ids;
        let (i, owner) = match self.0.remove(&g) {
            Some(next) => next,
            None => (0, r.owner(p)?),
        };
        if ids[i] != id {
            return Err("out-of-order resident component".into());
        }
        if i + 1 < ids.len() {
            self.0.insert(g, (i + 1, owner));
        }
        Ok(owner)
    }
    pub(super) fn finish(self) -> Result<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err("partial resident component".into())
        }
    }
}
