//! Optional entry measurements outside the ordinary step counters.
use super::Exchange;
use crate::Result;
use std::{fs::File, io::Write, path::Path, time::Instant};

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum StartupMode {
    Observe,
    Sync,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct RunProfile {
    pub exchange: bool,
    pub startup: Option<StartupMode>,
}

pub(super) struct Startup {
    mode: StartupMode,
    rank: usize,
    entry_wait: u128,
    start: Instant,
    open: u128,
    frame: u128,
    ready_wait: u128,
}

fn rendezvous(mode: StartupMode, team: &mut dyn Exchange) -> Result<u128> {
    if mode == StartupMode::Observe {
        return Ok(0);
    }
    let start = Instant::now();
    // Each rank supplies an empty payload. Reuse the transport contract
    // before any timed step starts, including for ranks with no particles.
    let replies = team.gather(&[])?;
    let elapsed = start.elapsed().as_nanos();
    if replies.len() != team.size() || replies.iter().any(|p| !p.is_empty()) {
        return Err("inconsistent startup rendezvous".into());
    }
    Ok(elapsed)
}

impl RunProfile {
    pub(super) fn begin(self, team: &mut dyn Exchange) -> Result<Option<Startup>> {
        let Some(mode) = self.startup else {
            return Ok(None);
        };
        let entry_wait = rendezvous(mode, team)?;
        Ok(Some(Startup {
            mode,
            rank: team.rank(),
            entry_wait,
            start: Instant::now(),
            open: 0,
            frame: 0,
            ready_wait: 0,
        }))
    }
}

impl Startup {
    pub(super) fn opened(&mut self) {
        self.open = self.start.elapsed().as_nanos();
    }

    pub(super) fn ready(&mut self, team: &mut dyn Exchange) -> Result<()> {
        self.frame = self.start.elapsed().as_nanos() - self.open;
        self.ready_wait = rendezvous(self.mode, team)?;
        Ok(())
    }

    // Defer the extra file until after the measured steps.
    pub(super) fn save(&self, dir: &Path, first: u64) -> Result<()> {
        let mode = match self.mode {
            StartupMode::Observe => "observe",
            StartupMode::Sync => "sync",
        };
        let path = dir.join(format!("startup-{}.tsv", self.rank));
        let mut out = File::create_new(path).map_err(|e| e.to_string())?;
        writeln!(
            out,
            "rank\tstep\tmode\tentry_wait_ns\topen_ns\tinitial_frame_ns\tready_wait_ns\n{}\t{first}\t{mode}\t{}\t{}\t{}\t{}",
            self.rank, self.entry_wait, self.open, self.frame, self.ready_wait
        )
        .map_err(|e| e.to_string())
    }
}
