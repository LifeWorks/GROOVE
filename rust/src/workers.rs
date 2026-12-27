//! Execution policy for disjoint numerical work. No RNG or MPI calls here.

/// A single scoped job operating on its own output range.
pub type Job<'a> = Box<dyn FnOnce() + Send + 'a>;

/// Optional runtime supplied by an executable, never saved in a checkpoint.
pub trait Workers: std::fmt::Debug + Send + Sync {
    /// Number of available workers, at least one.
    fn width(&self) -> usize;
    /// Execute each job once and wait for all of them before returning.
    fn execute(&self, jobs: Vec<Job<'_>>);
    /// Optional local search backend. The default uses the normal CPU grid.
    #[cfg(feature = "candidate-search")]
    fn candidate_search(&self) -> Option<&dyn crate::batch::CandidateSearch> {
        None
    }
}

impl crate::Model {
    /// Attach a runtime to a validated model without changing its fingerprint.
    pub fn with_workers(mut self, pool: std::sync::Arc<dyn Workers>) -> Self {
        self.workers = Some(pool);
        self
    }
}

/// Partition a slice into disjoint contiguous ranges. Report errors in
/// input order, independent of the order in which the jobs completed.
pub(crate) fn chunks<T: Send>(
    pool: &dyn Workers,
    items: &mut [T],
    work: impl Fn(usize, &mut [T]) -> crate::Result<()> + Sync,
) -> crate::Result<()> {
    if items.is_empty() {
        return Ok(());
    }
    let size = items.len().div_ceil(pool.width().max(1));
    let mut results = vec![None; items.len().div_ceil(size)];
    let work = &work;
    let jobs = items
        .chunks_mut(size)
        .zip(&mut results)
        .enumerate()
        .map(|(i, (chunk, result))| {
            Box::new(move || *result = Some(work(i * size, chunk))) as Job<'_>
        })
        .collect();
    pool.execute(jobs);
    for result in results {
        result.ok_or("worker skipped a chunk")??;
    }
    Ok(())
}

#[cfg(test)]
#[derive(Debug)]
pub(crate) struct Reverse(pub usize);

#[cfg(test)]
impl Workers for Reverse {
    fn width(&self) -> usize {
        self.0
    }
    fn execute(&self, jobs: Vec<Job<'_>>) {
        for job in jobs.into_iter().rev() {
            job();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Model, Simulation};
    use std::sync::Arc;

    #[test]
    fn reversed_chunks_return_the_first_error_in_input_order() {
        let mut slots = [0; 7];
        let error = chunks(&Reverse(3), &mut slots, |start, chunk| {
            chunk.fill(start + 1);
            Err(start.to_string())
        })
        .unwrap_err();
        assert_eq!(error, "0");
        assert_eq!(slots, [1, 1, 1, 4, 4, 4, 7]);
        chunks(&Reverse(4), &mut slots[..0], |_, _| panic!()).unwrap();
    }

    #[test]
    fn reversed_motion_preserves_draws_geometry_and_checkpoint_bytes() {
        for path in [
            "tests/fixtures/rigid/box.inp",
            "../sample_inputs/VALIDATE_SUITE/create_destroy/create.inp",
            "../sample_inputs/VALIDATE_SUITE/unimolecular_reverse/uni_reverse.inp",
        ] {
            let model = Model::load(path).unwrap();
            let threaded = Model::load(path)
                .unwrap()
                .with_workers(Arc::new(Reverse(4)));
            let mut a = Simulation::new(&model, 17).unwrap();
            let mut b = Simulation::new(&threaded, 17).unwrap();
            for _ in 0..10 {
                a.step().unwrap();
                b.step().unwrap();
                assert_eq!(a.snapshot(), b.snapshot());
                assert_eq!(a.nearby_sites(10.).unwrap(), b.nearby_sites(10.).unwrap());
            }
        }
    }
}
