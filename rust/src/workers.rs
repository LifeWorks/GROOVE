//! Execution policy for disjoint numerical work. No RNG or MPI calls here.

/// A single scoped job operating on its own output range.
pub type Job<'a> = Box<dyn FnOnce() + Send + 'a>;

/// Optional runtime supplied by an executable, never saved in a checkpoint.
pub trait Workers: std::fmt::Debug + Send + Sync {
    /// Number of available workers, at least one.
    fn width(&self) -> usize;
    /// Execute each job once and wait for all of them before returning.
    fn execute(&self, jobs: Vec<Job<'_>>);
}

impl crate::Model {
    /// Attach a runtime to a validated model without changing its fingerprint.
    pub fn with_workers(mut self, pool: std::sync::Arc<dyn Workers>) -> Self {
        self.workers = Some(pool);
        self
    }
}
