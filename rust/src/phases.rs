//! Optional inclusive timings on the calling thread. No communication or
//! per-step files. Nested intervals (e.g. search inside a step) overlap.
use std::{cell::RefCell, collections::BTreeMap, time::Instant};

type Timers = BTreeMap<&'static str, (u64, u128)>;

thread_local! {
    static TOTALS: RefCell<Option<Timers>> = const { RefCell::new(None) };
}

pub(crate) struct Report(usize, Instant);

pub(crate) fn start(rank: usize) -> Option<Report> {
    if std::env::var("NERDSS_PHASE_PROFILE").as_deref() != Ok("1") {
        return None;
    }
    TOTALS.with(|totals| *totals.borrow_mut() = Some(Timers::new()));
    Some(Report(rank, Instant::now()))
}

impl Drop for Report {
    fn drop(&mut self) {
        let elapsed = self.1.elapsed().as_nanos();
        if let Some(totals) = TOTALS.with(|t| t.take()) {
            eprintln!("phase_profile {} application 1 {elapsed}", self.0);
            for (name, (count, ns)) in totals {
                eprintln!("phase_profile {} {name} {count} {ns}", self.0);
            }
        }
    }
}

/// Drop this interval when the stage ends. The optional Rayon runner uses
/// this same caller-side clock around work scheduled on its private pool.
#[must_use]
pub struct Interval(&'static str, Option<Instant>);

#[inline]
pub fn measure(name: &'static str) -> Interval {
    Interval(
        name,
        TOTALS.with(|t| t.borrow().as_ref().map(|_| Instant::now())),
    )
}

impl Drop for Interval {
    #[inline]
    fn drop(&mut self) {
        if let Some(start) = self.1 {
            let elapsed = start.elapsed().as_nanos();
            TOTALS.with(|t| {
                if let Some(totals) = t.borrow_mut().as_mut() {
                    let entry = totals.entry(self.0).or_default();
                    entry.0 += 1;
                    entry.1 += elapsed;
                }
            });
        }
    }
}
