//! Writer-to-worker site transfer, with fresh halos for every search.
//! Workers index the points in the original traversal order. The writer
//! alone evaluates stateful reaction rules against the current graph.
use super::{contact_header, encode, Slab};
use crate::{
    checksum,
    distributed::{packet_header, put, seal, take, Exchange, Partition},
    spatial::{collect_region, Point},
    ComplexId, Contact, Endpoint, Model, ParticleId, Result, Simulation,
};

fn head(m: &Model, step: u64, domain: Partition, rank: usize, pop: usize) -> Vec<u8> {
    let mut h = packet_header(m.fingerprint, step, domain.ranks, rank, pop);
    h[..4].copy_from_slice(b"NRSH");
    h
}

// A stationary or empty assembly may skip its entire contact search.
// Use a distinct empty request so all workers take part in both collectives.
pub(in crate::distributed) fn idle(m: &Model, step: u64, domain: Partition) -> Vec<Vec<u8>> {
    (0..domain.ranks)
        .map(|rank| {
            let mut h = head(m, step, domain, rank, 0);
            seal(&mut h);
            h
        })
        .collect()
}

fn requests(
    s: &Simulation<'_>,
    domain: Partition,
    cutoff: f64,
    occupied: Option<&[bool]>,
) -> Result<Vec<Vec<u8>>> {
    if !cutoff.is_finite() || cutoff <= 0. {
        return Err("invalid routed contact cutoff".into());
    }
    let assembly = s.model.assembly.is_some();
    let (_, include_bound) = if assembly {
        s.model.assembly_filter()?
    } else {
        (0, false)
    };
    let mut out: Vec<_> = (0..domain.ranks)
        .map(|rank| {
            let mut h = head(s.model, s.iteration, domain, rank, s.population());
            put(&mut h, cutoff.to_bits());

            h
        })
        .collect();
    let slab = Slab {
        rank: 0,
        ranks: domain.ranks,
        width: s.model.size[0],
    };
    let mut send = |p: Point| {
        let x = p.position[0];
        let (first, last) = slab.limits(x, cutoff);
        for row in &mut out[first..=last] {
            put(row, p.key.particle.0);
            put(row, p.key.site as u64);
            let ComplexId(ParticleId(owner)) = p.owner;
            put(row, owner);
            for value in p.position {
                put(row, value.to_bits());
            }
        }
    };
    if assembly {
        s.assembly_points(include_bound).for_each(&mut send);
    } else if let Some(busy) = occupied {
        if busy.len() != s.population() {
            return Err("wrong routed occupancy count".into());
        }
        s.free_pair_points(busy).for_each(&mut send);
    } else {
        s.sites().for_each(&mut send);
    }
    let start = head(s.model, s.iteration, domain, 0, 0).len() + 8;
    for msg in &mut out {
        let n = (msg.len() - start) / 48;
        put(msg, n as u64);
        seal(msg)
    }
    Ok(out)
}

pub(in crate::distributed) fn search(
    m: &Model,
    step: u64,
    domain: Partition,
    rank: usize,
    data: &[u8],
) -> Result<Vec<u8>> {
    let (body, hash) = data
        .split_last_chunk::<8>()
        .ok_or("missing halo checksum")?;
    if checksum(body) != u64::from_le_bytes(*hash) {
        return Err("bad halo checksum".into());
    }
    let h = head(m, step, domain, rank, 0);
    let mut rows = body
        .strip_prefix(&h[..h.len() - 8])
        .ok_or("wrong halo header")?;
    let population = usize::try_from(take(&mut rows)?).map_err(|_| "invalid halo population")?;
    if rows.is_empty() && population == 0 {
        return Ok(Vec::new());
    }
    let cutoff = f64::from_bits(take(&mut rows)?);
    let (records, count) = rows.split_last_chunk::<8>().ok_or("missing halo count")?;
    rows = records;
    let prefix = if m.assembly.is_some() {
        m.assembly_filter()?.0
    } else {
        0
    };
    let slab = Slab {
        rank,
        ranks: domain.ranks,
        width: m.size[0],
    };
    let assembly = m.assembly.is_some();
    let sites = m.templates.iter().map(|t| t.sites.len()).max().unwrap_or(0);
    let n = rows.len() / 48;
    if !rows.len().is_multiple_of(48)
        || n > population.saturating_mul(sites)
        || !cutoff.is_finite()
        || cutoff <= 0.
        || u64::from_le_bytes(*count) != n as u64
    {
        return Err("invalid halo metadata".into());
    }
    let mut points = Vec::with_capacity(n);
    let mut keys = std::collections::HashSet::with_capacity(n);
    for _ in 0..n {
        let id = take(&mut rows)?;
        let site = usize::try_from(take(&mut rows)?).map_err(|_| "invalid halo site")?;
        let key = Endpoint::new(id, site);
        let owner = ComplexId(ParticleId(take(&mut rows)?));
        let mut position = [0.; 3];
        for x in &mut position {
            *x = f64::from_bits(take(&mut rows)?);
        }
        if site >= sites
            || !keys.insert(key)
            || !position.into_iter().all(f64::is_finite)
            || !slab.visible(position[0], cutoff)
            || owner.0 > key.particle
            || (assembly && owner.0 != key.particle)
        {
            return Err("invalid or misrouted halo site".into());
        }
        points.push(Point {
            key,
            owner,
            position,
        });
    }
    drop(keys);
    let hits = collect_region(
        points.into_iter(),
        cutoff,
        prefix,
        Some(slab),
        m.workers.as_deref(),
        |_| true,
    )?;
    Ok(encode(
        contact_header(m.fingerprint, step, population, slab, cutoff, assembly),
        hits,
    ))
}

impl Simulation<'_> {
    pub(in crate::distributed) fn routed_contacts(
        &self,
        cutoff: f64,
        domain: Partition,
        team: &mut dyn Exchange,
        occupied: Option<&[bool]>,
    ) -> Result<Vec<Contact>> {
        let req = crate::phases::measure("requests");
        let out = requests(self, domain, cutoff, occupied)?;
        drop(req);
        let packets =
            crate::distributed::local::route_work(self.model, self.iteration, domain, team, out)?;
        let slab = Slab {
            rank: 0,
            ranks: domain.ranks,
            width: self.model.size[0],
        };
        let assembly = self.model.assembly.is_some();
        let _timer = crate::phases::measure("contact_merge");
        let mut hits = self.merge_contacts(slab, cutoff, assembly, packets)?;
        if assembly {
            let (_, include) = self.model.assembly_filter()?;
            hits.retain(|pair| self.accept_assembly_pair(*pair, include));
        }
        Ok(hits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routed_pairs_use_post_release_occupancy_in_storage_order() {
        let m = Model::load("tests/fixtures/pair/short.inp").unwrap();
        let mut s = Simulation::new(&m, 123).unwrap();
        s.particles.swap(0, 1);
        s.particles[0].center = [-0.25, 0., 0.];
        s.particles[1].center = [0.25, 0., 0.];
        let d = Partition::new(4, 4).unwrap();
        for mask in [[true, true], [true, false], [false, true], [false, false]] {
            let tasks = requests(&s, d, 1., Some(&mask)).unwrap();
            for (rank, row) in tasks.iter().enumerate() {
                let n = if rank == 1 || rank == 2 {
                    mask.iter().filter(|&&busy| !busy).count()
                } else {
                    0
                };
                assert_eq!(row.len(), tasks[0].len() + 48 * n);
                if n == 1 {
                    let slot = mask.iter().position(|&busy| !busy).unwrap();
                    let start = head(&m, 0, d, rank, 0).len() + 8;
                    let id = take(&mut &row[start..]).unwrap();
                    assert_eq!(id, s.particles[slot].id.0);
                }
            }
            let messages = tasks
                .iter()
                .enumerate()
                .map(|(r, t)| search(&m, 0, d, r, t).unwrap())
                .collect();
            let slab = Slab {
                rank: 0,
                ranks: 4,
                width: m.size[0],
            };
            let hits = s.merge_contacts(slab, 1., false, messages).unwrap();
            assert_eq!(hits, s.free_pair_contacts(1., &mask).unwrap());
        }
        assert!(requests(&s, d, 1., Some(&[])).is_err());
    }

    #[test]
    fn inclusive_halo_rebuilds_after_motion_and_checks_every_record() {
        let m = Model::load("tests/fixtures/pair/short.inp").unwrap();
        let mut s = Simulation::new(&m, 123).unwrap();
        let d = Partition::new(4, 4).unwrap();
        s.particles[0].center = [-1., 0., 0.];
        s.particles[1].center = [0., 0., 0.];
        let tasks = requests(&s, d, 1., None).unwrap();
        assert_eq!(tasks[0].len(), tasks[3].len());
        assert_eq!(tasks[2].len(), tasks[3].len() + 2 * 48);
        let apply = |b: &[u8]| search(&m, 0, d, 2, b);
        let process = |s: &Simulation<'_>, tasks: &[Vec<u8>]| {
            let packets = tasks
                .iter()
                .enumerate()
                .map(|(r, t)| search(&m, 0, d, r, t).unwrap())
                .collect();
            let slab = Slab {
                rank: 0,
                ranks: 4,
                width: m.size[0],
            };
            s.merge_contacts(slab, 1., false, packets).unwrap()
        };
        let pairs = process(&s, &tasks);
        assert_eq!(pairs.len(), 1);
        assert_eq!(pairs[0].distance, 1.);
        s.particles.swap(0, 1);
        assert_eq!(process(&s, &requests(&s, d, 1., None).unwrap()), pairs);
        s.particles[0].center[0] = 200.;
        assert!(process(&s, &requests(&s, d, 1., None).unwrap()).is_empty());
        let msg = &tasks[2];
        assert!(search(&m, 1, d, 2, msg).is_err());
        assert!(search(&m, 0, d, 1, msg).is_err());
        assert!(apply(&msg[1..]).is_err());
        let start = head(&m, 0, d, 2, 2).len() + 8;
        for (i, value) in [
            (start - 8, 0),
            (start + 8, 9),
            (start + 16, 1),
            (start + 24, f64::NAN.to_bits()),
            (start + 24, (-300f64).to_bits()),
            (start + 48, 0),
            (msg.len() - 16, 7),
        ] {
            let mut body = msg[..msg.len() - 8].to_vec();
            body[i..i + 8].copy_from_slice(&value.to_le_bytes());
            seal(&mut body);
            assert!(apply(&body).is_err(), "{i}");
        }
        assert!(apply(&idle(&m, 0, d)[2]).unwrap().is_empty());
    }
}
