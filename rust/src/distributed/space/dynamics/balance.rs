//! Repartition using marginal histograms of owned anchors. Only fixed-size
//! bin counts travel globally. Moving a body costs its number of members.
use super::*;
use std::time::Instant;
const BINS: usize = 512;
impl Dynamics<'_> {
    pub fn rebalance(&mut self, team: &mut dyn Exchange) -> Result<()> {
        let d = &mut self.domain;
        d.grid = d
            .grid
            .balanced(team, d.owned().map(|g| (g.anchor(), g.members.len())))?;
        d.refresh(team)
    }
}

impl Grid {
    pub(in crate::distributed::space) fn balanced(
        &self,
        team: &mut dyn Exchange,
        anchors: impl Iterator<Item = (Vec3, usize)>,
    ) -> Result<Self> {
        let mut grid = self.clone();
        let mut counts = [[0u64; BINS]; 3];
        for (point, weight) in anchors {
            for (axis, bins) in counts.iter_mut().enumerate() {
                let x = point[axis] / grid.size[axis] + 0.5;
                let i = ((x * BINS as f64) as usize).min(BINS - 1);
                bins[i] += weight as u64;
            }
        }
        let mut data = vec![];
        for count in counts.iter_mut().flatten() {
            put(&mut data, *count);
            *count = 0;
        }
        for packet in team.gather(&data)? {
            let mut input = &packet[..];
            for count in counts.iter_mut().flatten() {
                *count += take(&mut input)?;
            }
        }
        for (axis, bins) in counts.iter().enumerate() {
            let total: u64 = bins.iter().sum();
            if total == 0 {
                continue;
            }
            let cuts = &mut grid.cuts[axis];
            let n = cuts.len() + 1;
            let mut sum = 0;
            let mut bin = 0;
            let mut candidate = Vec::new();
            for k in 1..n {
                let goal = (total as f64) * (k as f64 / n as f64);
                while ((sum + bins[bin]) as f64) < goal {
                    sum += bins[bin];
                    bin += 1;
                }
                let offset = (goal - sum as f64) / bins[bin] as f64;
                candidate.push(((bin as f64 + offset) / BINS as f64 - 0.5) * grid.size[axis]);
            }
            *cuts = candidate;
        }
        Ok(grid)
    }
}

/// Counters cover the solver step only, excluding checkpoint and
/// repartitioning collectives. Time includes waiting for slower peers.
pub(in crate::distributed::space) struct Trace<'a> {
    pub team: &'a mut dyn Exchange,
    pub rounds: u64,
    pub messages: u64,
    pub bytes: usize,
    pub flags: u64,
    pub nanos: u128,
}
impl<'a> Trace<'a> {
    pub fn new(team: &'a mut dyn Exchange) -> Self {
        Self {
            team,
            rounds: 0,
            messages: 0,
            bytes: 0,
            flags: 0,
            nanos: 0,
        }
    }
}
impl Exchange for Trace<'_> {
    fn rank(&self) -> usize {
        self.team.rank()
    }
    fn size(&self) -> usize {
        self.team.size()
    }
    fn gather(&mut self, local: &[u8]) -> Result<Vec<Vec<u8>>> {
        if local.len() != 1 {
            return Err("ordinary distributed step accepts only convergence flags".into());
        }
        self.flags += 1;
        let start = Instant::now();
        let result = self.team.gather(local);
        self.nanos += start.elapsed().as_nanos();
        result
    }
    fn neighbors(&mut self, outgoing: Vec<(usize, Vec<u8>)>) -> Result<Vec<(usize, Vec<u8>)>> {
        self.rounds += 1;
        self.messages += outgoing.len() as u64;
        self.bytes += outgoing.iter().map(|(_, bytes)| bytes.len()).sum::<usize>();
        let start = Instant::now();
        let result = self.team.neighbors(outgoing);
        self.nanos += start.elapsed().as_nanos();
        result
    }
}
