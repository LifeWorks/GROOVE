//! Optional, explicitly sized pool shared by the threaded and hybrid runners.
#![cfg(feature = "rayon")]

use nerdss_rs::workers::{Job, Workers};
use rayon::{prelude::*, ThreadPool, ThreadPoolBuilder};
use std::{env, sync::Arc};

#[derive(Debug)]
pub struct Pool(ThreadPool);

impl Pool {
    /// Create a private pool. Leave the process-wide Rayon pool untouched.
    pub fn new(count: usize) -> Result<Self, String> {
        if count == 0 || count > rayon::max_num_threads() {
            return Err("unsupported Rayon thread count".into());
        }
        ThreadPoolBuilder::new()
            .num_threads(count)
            .build()
            .map(Self)
            .map_err(|err| err.to_string())
    }

    /// Default to one worker even if the node has many CPUs.
    pub fn configured() -> Result<Arc<dyn Workers>, String> {
        let count = match env::var("RAYON_NUM_THREADS") {
            Ok(s) => s.parse().map_err(|_| "invalid RAYON_NUM_THREADS")?,
            Err(env::VarError::NotPresent) => 1,
            Err(_) => return Err("invalid RAYON_NUM_THREADS".into()),
        };
        Ok(Arc::new(Self::new(count)?))
    }
}

impl Workers for Pool {
    fn width(&self) -> usize {
        self.0.current_num_threads()
    }

    fn execute(&self, jobs: Vec<Job<'_>>) {
        let _timer = nerdss_rs::phases::measure("rayon_jobs");
        self.0
            .install(|| jobs.into_par_iter().for_each(|job| job()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_pool_sizes_fail_without_starting_workers() {
        assert!(Pool::new(0).is_err());
        assert!(Pool::new(usize::MAX).is_err());
    }

    #[test]
    fn scoped_writes_finish_before_return() {
        let pool = Pool::new(1).unwrap();
        assert_eq!(pool.width(), 1);
        let mut slots = [0; 13];
        let jobs = slots
            .iter_mut()
            .enumerate()
            .map(|(i, slot)| Box::new(move || *slot = i + 1) as Job<'_>)
            .collect();
        pool.execute(jobs);
        assert_eq!(slots, std::array::from_fn(|i| i + 1));
        pool.execute(vec![]);
    }
}
