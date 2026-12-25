//! Repartition using member-weighted anchors. The marginal mode exchanges
//! fixed histograms. Hierarchical mode routes bin totals to the owner
//! of each split and publishes only the resulting cut coordinates.
use super::*;
use std::time::Instant;
const BINS: usize = 512;
fn bin(x: f64, span: f64) -> usize {
    (((x / span + 0.5) * BINS as f64) as usize).min(BINS - 1)
}

fn quantiles(bins: &[u64; BINS], parts: usize, span: f64) -> Vec<f64> {
    let total: u64 = bins.iter().sum();
    let mut sum = 0;
    let mut index = 0;
    let mut cuts = Vec::with_capacity(parts - 1);
    for k in 1..parts {
        let fraction = k as f64 / parts as f64;
        if total == 0 {
            cuts.push((fraction - 0.5) * span);
            continue;
        }
        let goal = total as f64 * fraction;
        while ((sum + bins[index]) as f64) < goal {
            sum += bins[index];
            index += 1;
        }
        let offset = (goal - sum as f64) / bins[index] as f64;
        cuts.push(((index as f64 + offset) / BINS as f64 - 0.5) * span);
    }
    cuts
}

impl Dynamics<'_> {
    pub fn rebalance(&mut self, team: &mut dyn Exchange) -> Result<()> {
        self.repartition(team, false)
    }

    /// Choose y cuts per x slab and z cuts per xy column.
    pub fn rebalance_hierarchical(&mut self, team: &mut dyn Exchange) -> Result<()> {
        self.repartition(team, true)
    }

    pub(super) fn repartition(
        &mut self,
        team: &mut dyn Exchange,
        hierarchical: bool,
    ) -> Result<()> {
        let d = &mut self.domain;
        d.grid = d.grid.balanced(
            team,
            d.owned.values().map(|g| (g.anchor(), g.members.len())),
            hierarchical,
        )?;
        d.refresh(team)
    }
}

impl Grid {
    pub(in crate::distributed::space) fn balanced(
        &self,
        team: &mut dyn Exchange,
        anchors: impl Iterator<Item = (Vec3, usize)> + Clone,
        hierarchical: bool,
    ) -> Result<Self> {
        if team.size() != self.ranks {
            return Err("repartition team differs from spatial grid".into());
        }
        if hierarchical && self.shape.iter().filter(|&&n| n > 1).count() > 1 {
            return self.hierarchical(team, anchors);
        }
        let mut grid = self.clone();
        let mut counts = [[0u64; BINS]; 3];
        for (point, weight) in anchors {
            for (axis, bins) in counts.iter_mut().enumerate() {
                bins[bin(point[axis], grid.size[axis])] += weight as u64;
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
            if bins.iter().any(|&v| v != 0) {
                grid.cuts[axis] = vec![quantiles(bins, grid.shape[axis], grid.size[axis])];
            }
        }
        Ok(grid)
    }

    // At each level the rank with the prefix's index reduces a sparse
    // histogram. All ranks receive only the cut coordinates, in prefix
    // order. Across the three levels there are exactly ranks - 1 cuts.
    fn hierarchical(
        &self,
        team: &mut dyn Exchange,
        anchors: impl Iterator<Item = (Vec3, usize)> + Clone,
    ) -> Result<Self> {
        let mut grid = self.clone();
        for (axis, parts) in self.shape.into_iter().enumerate() {
            if parts == 1 {
                continue;
            }
            let prefixes = self.shape[..axis].iter().product::<usize>();
            let span = self.size[axis];
            let mut local = BTreeMap::new();
            for (point, weight) in anchors.clone() {
                let parent = grid.prefix(point, axis);
                let bucket = bin(point[axis], span);
                *local.entry((parent, bucket)).or_insert(0u64) += weight as u64;
            }
            let mut mail = BTreeMap::new();
            for ((parent, bucket), count) in local {
                let msg = mail.entry(parent).or_default();
                put(msg, bucket as u64);
                put(msg, count);
            }
            let mut bins = [0u64; BINS];
            for (_, msg) in regions::exchange(team, mail)? {
                if team.rank() >= prefixes {
                    return Err("misdirected partition histogram".into());
                }
                let mut data = &msg[..];
                while !data.is_empty() {
                    let bucket = take(&mut data)? as usize;
                    let count = take(&mut data)?;
                    *bins.get_mut(bucket).ok_or("bad partition bin")? += count;
                }
            }
            let mut out = vec![];
            if team.rank() < prefixes {
                for cut in quantiles(&bins, parts, span) {
                    put(&mut out, cut.to_bits());
                }
            }
            let mut sets = Vec::with_capacity(prefixes);
            for (rank, packet) in team.gather(&out)?.into_iter().enumerate() {
                let mut data = &packet[..];
                if rank < prefixes {
                    let mut cuts = Vec::with_capacity(parts - 1);
                    for _ in 1..parts {
                        let x = f64::from_bits(take(&mut data)?);
                        if !x.is_finite()
                            || x.abs() > span * 0.5
                            || cuts.last().is_some_and(|&last| last >= x)
                        {
                            return Err("invalid hierarchical cut".into());
                        }
                        cuts.push(x);
                    }
                    sets.push(cuts);
                }
                if !data.is_empty() {
                    return Err("unexpected partition cut".into());
                }
            }
            if sets.len() != prefixes {
                return Err("missing partition cuts".into());
            }
            grid.cuts[axis] = sets;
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
