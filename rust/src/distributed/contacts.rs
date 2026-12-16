//! Site ownership is independent of motion ownership. Each rank reads
//! the current sites in its slab and the cutoff-wide halo on either side.
pub(super) mod routed;
use super::{packet_header, put, seal, take, Exchange};
use crate::{checksum, input::Vec3, spatial::distance, Contact, Endpoint, Result, Simulation};
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub(crate) struct Slab {
    rank: usize,
    ranks: usize,
    width: f64,
}

impl Slab {
    fn owner(self, x: f64) -> usize {
        (((x / self.width + 0.5) * self.ranks as f64) as usize).min(self.ranks - 1)
    }
    pub(crate) fn owns(self, x: f64) -> bool {
        self.owner(x) == self.rank
    }
    pub(crate) fn visible(self, x: f64, cutoff: f64) -> bool {
        let (first, last) = self.limits(x, cutoff);
        (first..=last).contains(&self.rank)
    }
    fn limits(self, x: f64, cutoff: f64) -> (usize, usize) {
        // Keep the halo inclusive. Roundoff in the cell assignment must
        // never discard either end of a contact at the exact cutoff.
        let padding = cutoff + self.width * (8. * f64::EPSILON);
        (self.owner(x - padding), self.owner(x + padding))
    }
}

fn prefix(sim: &Simulation<'_>, slab: Slab, cutoff: f64, assembly: bool) -> Vec<u8> {
    contact_header(
        sim.model.fingerprint,
        sim.iteration,
        sim.population(),
        slab,
        cutoff,
        assembly,
    )
}
fn contact_header(
    fingerprint: u64,
    step: u64,
    count: usize,
    slab: Slab,
    cutoff: f64,
    assembly: bool,
) -> Vec<u8> {
    let mut data = packet_header(fingerprint, step, slab.ranks, slab.rank, count);
    data[..4].copy_from_slice(b"NRSC");
    put(&mut data, cutoff.to_bits());
    put(&mut data, u64::from(assembly));
    data
}

fn packet(sim: &Simulation<'_>, slab: Slab, cutoff: f64, assembly: bool) -> Result<Vec<u8>> {
    let hits = if assembly {
        sim.assembly_region(cutoff, Some(slab))?
    } else {
        sim.nearby_region(cutoff, Some(slab))?
    };
    Ok(encode(prefix(sim, slab, cutoff, assembly), hits))
}

fn encode(mut out: Vec<u8>, hits: Vec<Contact>) -> Vec<u8> {
    put(&mut out, hits.len() as u64);
    for hit in hits {
        for endpoint in [hit.a, hit.b] {
            put(&mut out, endpoint.particle.0);
            put(&mut out, endpoint.site as u64);
        }
    }
    seal(&mut out);
    out
}

impl Simulation<'_> {
    /// Collect an inclusive, globally ordered list of inter-component
    /// contacts. All ranks must have identical input, state and cutoff.
    /// The random stream is unchanged.
    pub fn distributed_contacts(
        &self,
        cutoff: f64,
        world: &mut dyn Exchange,
    ) -> Result<Vec<Contact>> {
        if world.rank() >= world.size() {
            return Err("invalid search rank".into());
        }
        self.agree(world, self.iteration)?;
        self.collect_contacts(cutoff, false, world)
    }

    pub(crate) fn collect_contacts(
        &self,
        cutoff: f64,
        assembly: bool,
        world: &mut dyn Exchange,
    ) -> Result<Vec<Contact>> {
        let slab = Slab {
            rank: world.rank(),
            ranks: world.size(),
            width: self.model.size[0],
        };
        let out = packet(self, slab, cutoff, assembly)?;
        let packets = world.gather(&out)?;
        self.merge_contacts(slab, cutoff, assembly, packets)
    }

    fn merge_contacts(
        &self,
        slab: Slab,
        cutoff: f64,
        assembly: bool,
        packets: Vec<Vec<u8>>,
    ) -> Result<Vec<Contact>> {
        if packets.len() != slab.ranks {
            return Err("missing contact rank".into());
        }
        // Physical storage and ID order can differ after removals.
        let slots: HashMap<_, _> = self
            .particles
            .iter()
            .enumerate()
            .map(|(i, p)| (p.id, i))
            .collect();
        let point = |e: Endpoint| -> Result<(usize, Vec3)> {
            let i = *slots.get(&e.particle).ok_or("unknown contact particle")?;
            let p = &self.particles[i];
            let v = p.offsets.get(e.site).ok_or("unknown contact site")?;
            Ok((i, std::array::from_fn(|k| p.center[k] + v[k])))
        };
        let mut hits = Vec::new();
        for (rank, data) in packets.into_iter().enumerate() {
            let (body, hash) = data
                .split_last_chunk::<8>()
                .ok_or("missing contact checksum")?;
            if checksum(body) != u64::from_le_bytes(*hash) {
                return Err("bad contact checksum".into());
            }
            let source = Slab { rank, ..slab };
            let head = prefix(self, source, cutoff, assembly);
            let mut rows = body
                .strip_prefix(head.as_slice())
                .ok_or("wrong contact header")?;
            let n = take(&mut rows)?;
            if !rows.len().is_multiple_of(32) || n != (rows.len() / 32) as u64 {
                return Err("wrong contact count".into());
            }
            for _ in 0..n {
                let mut endpoint = || -> Result<Endpoint> {
                    Ok(Endpoint::new(
                        take(&mut rows)?,
                        usize::try_from(take(&mut rows)?).map_err(|_| "invalid site")?,
                    ))
                };
                let a = endpoint()?;
                let b = endpoint()?;
                if a.particle >= b.particle
                    || (!assembly
                        && self.complexes.owner(a.particle) == self.complexes.owner(b.particle))
                {
                    return Err("invalid contact endpoints".into());
                }
                let (i, x) = point(a)?;
                let (j, y) = point(b)?;
                // The later site in local storage issues the grid query.
                // Recompute distance from local f64 coordinates, so the
                // transport never selects a probability by sending a float.
                let r = distance(x, y);
                if !source.owns(if i > j { x[0] } else { y[0] }) || !r.is_finite() || r > cutoff {
                    return Err("misrouted or out-of-range contact".into());
                }
                hits.push(Contact { a, b, distance: r });
            }
        }
        hits.sort_unstable_by_key(|c| (c.a, c.b));
        if hits
            .windows(2)
            .any(|w| (w[0].a, w[0].b) == (w[1].a, w[1].b))
        {
            return Err("duplicate contact".into());
        }
        Ok(hits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Model;
    struct Records(Vec<Vec<u8>>);
    impl Exchange for Records {
        fn rank(&self) -> usize {
            0
        }
        fn size(&self) -> usize {
            self.0.len()
        }
        fn gather(&mut self, _: &[u8]) -> Result<Vec<Vec<u8>>> {
            Ok(self.0.clone())
        }
    }
    fn packets(s: &Simulation<'_>, ranks: usize, r: f64, assembly: bool) -> Records {
        Records(
            (0..ranks)
                .map(|rank| {
                    packet(
                        s,
                        Slab {
                            rank,
                            ranks,
                            width: s.model.size[0],
                        },
                        r,
                        assembly,
                    )
                    .unwrap()
                })
                .collect(),
        )
    }
    #[test]
    fn halo_boundaries_exact_cutoffs_and_reordered_ids() {
        let m = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let mut s = Simulation::new(&m, 123).unwrap();
        // The first site lies across x=0 from its center. The sites at
        // x=0 and x=1 are exactly at the unit cutoff.
        for (p, x) in s.particles.iter_mut().zip([-0.25, 0.75, -8.75, 8.75, 0.]) {
            p.center = [x, 0., 0.];
            p.offsets = m.templates[p.kind].sites.iter().map(|v| v.offset).collect();
        }
        assert!(s.nearby_sites(1.).unwrap().iter().any(|c| c.distance == 1.));
        for pass in 0..3 {
            match pass {
                1 => s.particles.swap(0, 4),
                2 => s.load_links("tests/fixtures/rigid/pairs.links").unwrap(),
                _ => {}
            }
            let state = s.snapshot();
            for cutoff in [0.01, 0.75, 1., 4.5, 12., 18., 1e20] {
                let expected = s.nearby_sites(cutoff).unwrap();
                for ranks in [1, 2, 3, 4, 32] {
                    let mut team = packets(&s, ranks, cutoff, false);
                    let got = s.collect_contacts(cutoff, false, &mut team).unwrap();
                    assert_eq!(got, expected, "pass {pass}, ranks {ranks}, cutoff {cutoff}");
                }
            }
            assert_eq!(s.snapshot(), state);
        }
    }
    #[test]
    fn no_stale_halo_after_an_owner_change() {
        let m = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let mut s = Simulation::new(&m, 123).unwrap();
        for (p, x) in s.particles.iter_mut().zip([-0.1, 0.1, 5., 6., 7.]) {
            p.center = [x, 0., 0.];
        }
        let mut stale = packets(&s, 4, 1., false);
        s.particles[1].center = [-6., 0., 0.];
        assert!(s.collect_contacts(1., false, &mut stale).is_err());
        let mut fresh = packets(&s, 4, 1., false);
        assert_eq!(
            s.collect_contacts(1., false, &mut fresh).unwrap(),
            s.nearby_sites(1.).unwrap()
        );
        s.iteration += 1;
        assert!(s.collect_contacts(1., false, &mut fresh).is_err());
    }
    #[test]
    fn reject_duplicate_records_and_wrong_keys() {
        let m = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let s = Simulation::new(&m, 123).unwrap();
        let slab = Slab {
            rank: 0,
            ranks: 1,
            width: m.size[0],
        };
        let packet = packet(&s, slab, 50., false).unwrap();
        let n = prefix(&s, slab, 50., false).len();
        for field in [
            0,
            8,
            16,
            24,
            32,
            40,
            48,
            56,
            n,
            n + 8,
            n + 16,
            n + 24,
            n + 32,
        ] {
            let mut row = packet[..packet.len() - 8].to_vec();
            row[field..field + 8].copy_from_slice(&u64::MAX.to_le_bytes());
            seal(&mut row);
            assert!(s
                .collect_contacts(50., false, &mut Records(vec![row]))
                .is_err());
        }
        let mut row = packet[..packet.len() - 8].to_vec();
        row.copy_within(n + 8..n + 40, n + 40);
        seal(&mut row);
        assert!(s
            .collect_contacts(50., false, &mut Records(vec![row]))
            .unwrap_err()
            .contains("duplicate"));
    }
    #[test]
    fn assembly_partition_matches_unfiltered_serial_grid() {
        let mut m = Model::load("../sample_inputs/VALIDATE_SUITE/hexamer/parms_phex.inp").unwrap();
        m.templates[0].copies = 4;
        m.templates[0].groups[0].0 = 4;
        let mut s = Simulation::new(&m, 123).unwrap();
        for (p, x) in s.particles.iter_mut().zip([-0.1, 0.1, 5., -5.]) {
            p.center = [x, 0., 0.];
        }
        let mut expected = s.assembly_contacts(10.).unwrap();
        expected.sort_by_key(|c| (c.a, c.b));
        assert!(!expected.is_empty());
        for ranks in [1, 2, 4, 8] {
            let mut team = packets(&s, ranks, 10., true);
            assert_eq!(s.collect_contacts(10., true, &mut team).unwrap(), expected);
        }
    }
}
