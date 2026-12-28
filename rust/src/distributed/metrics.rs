//! Aggregate collective counters and the optional per-step exchange profile.
use super::{ExchangeProfile, Result};
use std::time::Instant;

pub const SCATTER: usize = 0;
pub const GATHER: usize = 1;
pub const ALL_TO_ALL: usize = 2;
pub const ALL_GATHER: usize = 3;
pub const BROADCAST: usize = 4;

const NAMES: [&str; 5] = ["scatter", "gather", "alltoall", "allgather", "broadcast"];

/// Rank-local counters for both MPI adapters. Never issues communication.
pub struct Timings {
    totals: Option<[(u64, u128); 5]>,
    bytes: Option<[(u128, u128); 5]>,
    pub profile: Option<ExchangeProfile>,
}

impl Timings {
    pub fn configured() -> Self {
        Self {
            totals: (std::env::var("NERDSS_MPI_PROFILE").as_deref() == Ok("1"))
                .then(Default::default),
            bytes: (std::env::var("NERDSS_MPI_BYTES").as_deref() == Ok("1")).then(Default::default),
            profile: None,
        }
    }

    /// Count logical application payloads submitted at the sender once,
    /// separately from length fields. Include self, before MPI fanout.
    pub fn sent(&mut self, kind: usize, size: impl FnOnce() -> (usize, usize)) {
        if let Some(bytes) = &mut self.bytes {
            let (payload, headers) = size();
            bytes[kind].0 += payload as u128;
            bytes[kind].1 += 8 * headers as u128;
        }
    }

    pub fn report(&self, rank: usize) {
        if let Some(bytes) = self.bytes {
            for (name, (payload, headers)) in NAMES.into_iter().zip(bytes) {
                eprintln!("mpi_bytes {rank} {name} {payload} {headers}");
            }
        }
        if let Some(totals) = self.totals {
            for (name, (calls, ns)) in NAMES.into_iter().zip(totals) {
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

    pub fn call<T>(&mut self, kind: usize, work: impl FnOnce() -> T) -> T {
        let Some(stats) = &mut self.totals else {
            return work();
        };
        let start = Instant::now();
        let result = work();
        stats[kind].0 += 1;
        stats[kind].1 += start.elapsed().as_nanos();
        result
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

/// Record initialization, solver callback and runtime shutdown separately.
/// Only the rank-zero ready timestamp is compared with the launching host.
pub struct Clock {
    started: Option<Instant>,
    rank: usize,
}

impl Clock {
    pub fn start() -> Self {
        Self {
            started: (std::env::var("NERDSS_MPI_STARTUP").as_deref() == Ok("1")).then(Instant::now),
            rank: 0,
        }
    }

    pub fn ready(&mut self, rank: usize) {
        self.rank = rank;
        if let Some(t) = &mut self.started {
            let elapsed = t.elapsed().as_nanos();
            let ready = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            eprintln!("mpi_startup {rank} {ready} {elapsed}");
            *t = Instant::now();
        }
    }

    pub fn solved(&self) {
        if let Some(t) = self.started {
            eprintln!("mpi_solve {} {}", self.rank, t.elapsed().as_nanos());
        }
    }

    pub fn finalize<T>(&self, finish: impl FnOnce() -> T) -> T {
        let start = self.started.map(|_| Instant::now());
        let result = finish();
        if let Some(t) = start {
            eprintln!("mpi_finalize {} {}", self.rank, t.elapsed().as_nanos());
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_payload_and_headers_separately_including_empty_ranks() {
        let mut timings = Timings {
            totals: Some(Default::default()),
            profile: None,
            bytes: Some(Default::default()),
        };
        timings.sent(ALL_TO_ALL, || (7, 3));
        timings.sent(ALL_TO_ALL, || (0, 3));
        assert_eq!(timings.bytes.unwrap()[ALL_TO_ALL], (7, 48));
        assert!(timings.finish().is_err());
        timings.begin().unwrap();
        assert!(timings.begin().is_err());
        let now = Instant::now();
        timings.completed(ALL_GATHER, now, now);
        assert_eq!(timings.finish().unwrap().allgather_calls, 1);
        assert_eq!(timings.call(GATHER, || 42), 42);
        assert_eq!(timings.totals.unwrap()[GATHER].0, 1);
    }
}
