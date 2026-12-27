//! Aggregate collective counters and the optional per-step exchange profile.
use super::Result;
use nerdss_rs::distributed::ExchangeProfile;
use std::time::Instant;

pub(super) const SCATTER: usize = 0;
pub(super) const GATHER: usize = 1;
pub(super) const ALL_TO_ALL: usize = 2;
pub(super) const ALL_GATHER: usize = 3;
pub(super) const BROADCAST: usize = 4;

pub(super) struct Timings {
    totals: Option<[(u64, u128); 5]>,
    pub profile: Option<ExchangeProfile>,
}

impl Timings {
    pub fn new() -> Self {
        Self {
            totals: (std::env::var("NERDSS_MPI_PROFILE").as_deref() == Ok("1"))
                .then(Default::default),
            profile: None,
        }
    }

    pub fn report(&self, rank: usize) {
        if let Some(totals) = self.totals {
            for (name, (calls, ns)) in ["scatter", "gather", "alltoall", "allgather", "broadcast"]
                .into_iter()
                .zip(totals)
            {
                eprintln!("collective_profile {rank} {name} {calls} {ns}");
            }
        }
    }

    pub fn begin(&mut self) -> Result<()> {
        if self.profile.is_some() {
            return Err("exchange profiling interval already started".into());
        }
        self.profile = Some(ExchangeProfile::default());
        Ok(())
    }

    pub fn finish(&mut self) -> Result<ExchangeProfile> {
        self.profile
            .take()
            .ok_or_else(|| "no active exchange profiling interval".into())
    }

    pub fn call(&mut self, kind: usize, work: impl FnOnce()) {
        let Some(stats) = &mut self.totals else {
            return work();
        };
        let start = Instant::now();
        work();
        stats[kind].0 += 1;
        stats[kind].1 += start.elapsed().as_nanos();
    }

    pub fn completed(&mut self, kind: usize, start: Instant, posted: Instant) {
        let done = Instant::now();
        let profile = self.profile.as_mut().expect("active exchange profile");
        if kind == ALL_TO_ALL {
            profile.alltoall_calls += 1;
        } else {
            profile.allgather_calls += 1;
        }
        profile.post_ns += (posted - start).as_nanos();
        profile.wait_ns += (done - posted).as_nanos();
        if let Some(stats) = &mut self.totals {
            stats[kind].0 += 1;
            stats[kind].1 += (done - start).as_nanos();
        }
    }

    pub fn pack<T>(&mut self, work: impl FnOnce() -> Result<T>) -> Result<T> {
        let Some(profile) = &mut self.profile else {
            return work();
        };
        let start = Instant::now();
        let result = work();
        profile.pack_ns += start.elapsed().as_nanos();
        result
    }

    pub fn unpack<T>(&mut self, work: impl FnOnce() -> T) -> T {
        let Some(profile) = &mut self.profile else {
            return work();
        };
        let start = Instant::now();
        let result = work();
        profile.unpack_ns += start.elapsed().as_nanos();
        result
    }
}

// Keep both calls at the same site so the two paths always use identical
// partitions. Profiled requests complete inside the initiating scope.
macro_rules! exchange {
    ($times:expr, $kind:expr, $comm:expr, $blocking:ident, $immediate:ident, $send:expr, $recv:expr $(,)?) => {
        if $times.profile.is_some() {
            mpi::request::scope(|scope| {
                let start = std::time::Instant::now();
                let request = $comm.$immediate(scope, $send, $recv);
                let posted = std::time::Instant::now();
                request.wait_without_status();
                $times.completed($kind, start, posted);
            });
        } else {
            $times.call($kind, || $comm.$blocking($send, $recv));
        }
    };
}
pub(super) use exchange;
