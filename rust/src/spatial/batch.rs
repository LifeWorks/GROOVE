//! Optional local candidate generation. No state, random stream or MPI
//! communicator is passed to a candidate generator.
pub use super::Point as Site;
use super::{cell_index, cell_width, collect_region, distance, Contact};
use crate::{workers::Workers, Result};
use std::collections::HashMap;

/// The caller supplies a finite positive inclusive cutoff in nm.
/// Return index pairs covering every potentially interacting pair.
/// Either orientation, duplicates and extra candidates are permitted.
/// Implementations must reject unsupported batches explicitly.
pub trait CandidateSearch: std::fmt::Debug + Send + Sync {
    /// Generate candidates for one batch of sites.
    fn candidates(&self, sites: &[Site], cutoff: f64) -> Result<Vec<[u32; 2]>>;
}

/// Independent CPU reference for candidate membership. Final filtering
/// and ordering are deliberately separate from candidate generation.
#[derive(Debug)]
pub struct Reference;

impl CandidateSearch for Reference {
    fn candidates(&self, sites: &[Site], cutoff: f64) -> Result<Vec<[u32; 2]>> {
        validate_cutoff(cutoff)?;
        let mut cells = HashMap::<[i64; 3], Vec<u32>>::new();
        let mut pairs = vec![];
        let width = cell_width(cutoff);
        for (i, site) in sites.iter().enumerate() {
            let id = u32::try_from(i).map_err(|_| "batch requires 32-bit site IDs")?;
            let [x, y, z] = cell_index(site.position, width);
            for a in x - 1..=x + 1 {
                for b in y - 1..=y + 1 {
                    for c in z - 1..=z + 1 {
                        if let Some(ids) = cells.get(&[a, b, c]) {
                            for &j in ids {
                                let other = sites[j as usize].position;
                                if (0..3).all(|k| (site.position[k] - other[k]).abs() <= cutoff) {
                                    pairs.push([j, id]);
                                }
                            }
                        }
                    }
                }
            }
            cells.entry([x, y, z]).or_default().push(id);
        }
        Ok(pairs)
    }
}

fn validate_cutoff(cutoff: f64) -> Result<()> {
    if cutoff.is_finite() && cutoff > 0. {
        Ok(())
    } else {
        Err("site cutoff must be positive and finite".into())
    }
}

/// Evaluate only complete local batches. Sites must have distinct keys.
/// Use the same owner, inclusive Euclidean distance and endpoint order
/// as the solver. Only the list of indices crosses the backend boundary.
pub fn contacts(sites: &[Site], cutoff: f64, search: &dyn CandidateSearch) -> Result<Vec<Contact>> {
    validate_cutoff(cutoff)?;
    let pairs = search.candidates(sites, cutoff)?;
    let mut hits = Vec::new();
    for pair in pairs {
        let site = |id: u32| {
            sites
                .get(id as usize)
                .ok_or("unknown site in candidate batch")
        };
        let (p, q) = (site(pair[0])?, site(pair[1])?);
        if p.owner == q.owner {
            continue;
        }
        let r = distance(p.position, q.position);
        if r <= cutoff {
            hits.push(Contact {
                a: p.key.min(q.key),
                b: p.key.max(q.key),
                distance: r,
            });
        }
    }
    hits.sort_unstable_by_key(|p| (p.a, p.b));
    hits.dedup_by_key(|p| (p.a, p.b));
    Ok(hits)
}

/// Optimized CPU comparison on the same positions. Pass a worker pool
/// to use the production parallel grid, or None for the serial grid.
pub fn cpu_contacts(
    sites: &[Site],
    cutoff: f64,
    pool: Option<&dyn Workers>,
) -> Result<Vec<Contact>> {
    let mut hits = collect_region(sites.iter().copied(), cutoff, 0, None, pool, |_| true)?;
    hits.sort_unstable_by_key(|p| (p.a, p.b));
    Ok(hits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ComplexId, Endpoint, ParticleId};

    #[derive(Default, Debug)]
    struct RecordingSearch(std::sync::Mutex<Vec<usize>>);

    impl Workers for RecordingSearch {
        fn width(&self) -> usize {
            1
        }
        fn execute(&self, jobs: Vec<crate::workers::Job<'_>>) {
            for job in jobs {
                job();
            }
        }
        fn candidate_search(&self) -> Option<&dyn CandidateSearch> {
            Some(self)
        }
    }

    impl CandidateSearch for RecordingSearch {
        fn candidates(&self, sites: &[Site], cutoff: f64) -> Result<Vec<[u32; 2]>> {
            self.0.lock().unwrap().push(sites.len());
            Reference.candidates(sites, cutoff)
        }
    }

    #[test]
    fn point_backend_receives_only_free_slots_and_matches_serial_replay() {
        let model = || {
            let mut m = crate::Model::load("tests/fixtures/pair/short.inp").unwrap();
            m.force_assoc = true;
            m.rules.pair.as_mut().unwrap().entries[0].off = 0.;
            m
        };
        let worker = std::sync::Arc::new(RecordingSearch::default());
        let serial = model();
        let custom = model().with_workers(worker.clone());
        let mut reference = crate::Simulation::new(&serial, 123).unwrap();
        let mut actual = crate::Simulation::new(&custom, 123).unwrap();
        for sim in [&mut reference, &mut actual] {
            sim.particles[0].center = [-1., 0., 0.];
            sim.particles[1].center = [1., 0., 0.];
        }
        worker.0.lock().unwrap().clear();
        for _ in 0..2 {
            reference.step().unwrap();
            actual.step().unwrap();
            assert_eq!(actual.association_count(), 1);
            assert_eq!(actual.snapshot(), reference.snapshot());
        }
        assert_eq!(*worker.0.lock().unwrap(), [2, 0, 0, 0]);
    }

    #[derive(Debug)]
    struct Duplicates;
    impl CandidateSearch for Duplicates {
        fn candidates(&self, _: &[Site], _: f64) -> Result<Vec<[u32; 2]>> {
            Ok(vec![[2, 1], [1, 2], [2, 0], [0, 1], [0, 0]])
        }
    }

    #[test]
    fn exact_and_projected_pairs_keep_stable_order_with_exclusions() {
        let mut sites = [(-1., 0.), (0., 0.), (1., 2.)].map(|(x, z)| Site {
            key: Endpoint::new((1. - x) as u64, 0),
            owner: ComplexId(ParticleId(u64::from(x > 0.))),
            position: [x, 0., z],
        });
        for plane in [false, true] {
            if plane {
                sites[2].position[2] = 0.;
            }
            let oracle = cpu_contacts(&sites, 1., None).unwrap();
            assert_eq!(oracle.len(), usize::from(plane));
            assert_eq!(contacts(&sites, 1., &Reference).unwrap(), oracle);
            assert_eq!(contacts(&sites, 1., &Duplicates).unwrap(), oracle);
            assert_eq!(
                cpu_contacts(&sites, 1., Some(&crate::workers::Reverse(3))).unwrap(),
                oracle
            );
        }
    }
}
