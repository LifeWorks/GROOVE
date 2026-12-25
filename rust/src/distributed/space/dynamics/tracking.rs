//! Point reactions have disjoint endpoints within a step. Owners retain
//! lifetime samples and matrix increments. Only event flags are global.
use super::super::statistics::add;
use super::*;
use crate::transitions::Table;

impl Dynamics<'_> {
    pub(super) fn tables(model: &Model) -> Transitions {
        if model.point_transitions() {
            Transitions::new(model, 0)
        } else {
            Transitions::default()
        }
    }

    /// Combine scheduled statistics on rank zero, sorting each lifetime bin.
    pub fn transition_report(&self, team: &mut dyn Exchange) -> Result<Option<Vec<u8>>> {
        statistics::report(self.model, self.step, &self.transitions, team)
    }
}

#[derive(Default)]
pub(super) struct Changes {
    remote: BTreeMap<u64, Vec<u64>>,
    pub(super) retired: Vec<usize>,
}

#[derive(Clone, Copy, Default)]
struct Counts {
    flags: u8,
    joins: u64,
    breaks: u64,
    stays: [u64; 2],
}

const MERGE: u8 = 1;
const RELEASE: u8 = 2;
const TOO_SMALL: u8 = 4;

impl Counts {
    fn apply(self, table: &mut Table, now: u64, flags: u8, root: bool) -> Result<()> {
        if flags == 0 {
            return Ok(());
        }
        if flags & TOO_SMALL != 0 {
            return Err("transition matrix size exceeded".into());
        }
        let ticks = now
            .checked_sub(table.last)
            .filter(|&n| n > 0)
            .ok_or("inconsistent point transition time")?;
        let charge = |value: &mut u64, count: u64, steps: u64| {
            add(
                value,
                count
                    .checked_mul(steps)
                    .ok_or("transition counter overflow")?,
            )
        };
        for (i, count) in self.stays.into_iter().enumerate() {
            if count != 0 {
                charge(&mut table.matrix[i][i], count, ticks)?;
            }
        }
        // The first event for this kind scans the replaced slot only
        // when it is a merge. All releases precede merges in the serial
        // scan. Charge the extra slot exactly once across the team.
        if root && flags == MERGE {
            add(&mut table.matrix[0][0], ticks)?;
        }
        if self.joins != 0 {
            charge(&mut table.matrix[0][0], 2 * self.joins, ticks - 1)?;
            add(&mut table.matrix[1][0], 2 * self.joins)?;
        }
        if self.breaks != 0 {
            charge(&mut table.matrix[1][1], self.breaks, ticks - 1)?;
            add(&mut table.matrix[0][1], 2 * self.breaks)?;
        }
        table.last = now;
        Ok(())
    }
}

impl Changes {
    pub(super) fn receive(
        &mut self,
        id: u64,
        paired: bool,
        tables: &Transitions,
        data: &mut &[u8],
    ) -> Result<()> {
        let mut clocks = Vec::new();
        for _ in tables.0.iter().flatten() {
            let t = take(data)?;
            if paired {
                clocks.push(t);
            }
        }
        if paired {
            self.remote.insert(id, clocks);
        }
        Ok(())
    }

    pub(super) fn commit(
        self,
        team: &mut dyn Exchange,
        run: &mut Dynamics<'_>,
        rules: Reactions<'_>,
        original: &BTreeMap<u64, Group>,
        votes: &BTreeMap<u64, u64>,
        splits: &BTreeMap<u64, u64>,
    ) -> Result<()> {
        let now = run.step;
        let tables = &mut run.transitions.0;
        let owned = &mut run.domain.owned;
        let mut counts = vec![Counts::default(); tables.len()];
        // The serial observation precedes compaction, so a free point
        // retired by a sink still contributes to this step's scan.
        for kind in self.retired {
            counts[kind].stays[0] += 1;
        }
        let released = splits
            .iter()
            .filter_map(|(&id, &anchor)| (id == anchor).then_some((id, false)));
        let joined = votes.iter().filter_map(|(&id, &peer)| {
            (id < peer && owned[&id].members.len() == 2).then_some((id, true))
        });
        let events: Vec<_> = released.chain(joined).collect();
        for (id, merge) in events {
            let pair = if merge { &owned[&id] } else { &original[&id] };
            let order = rules.dimer(pair).ok_or("missing transition rule")?.order;
            let [a, b] = order.map(|i| pair.members[i]);
            let clocks = |key| {
                original
                    .get(&key)
                    .map(|g| &g.clocks)
                    .or_else(|| self.remote.get(&key))
                    .ok_or("missing point transition clocks")
            };
            let mut left = clocks(if merge { a.id } else { id })?.clone();
            let right = if merge { Some(clocks(b.id)?) } else { None };
            // Mixed dimers keep a single member of each kind on both
            // sides. For a homodimer both monomers depart together.
            if a.kind != b.kind {
                counts[a.kind].stays[0] += 1;
                counts[b.kind].stays[0] += 1;
            }
            if let Some(table) = &mut tables[b.kind] {
                let bin = usize::from(a.kind == b.kind);
                let delta = &mut counts[b.kind];
                let i = run.model.templates[..b.kind]
                    .iter()
                    .filter(|t| t.transitions.is_some())
                    .count();
                if bin >= table.matrix.len() {
                    delta.flags |= TOO_SMALL;
                } else if let Some(right) = right {
                    delta.flags |= MERGE;
                    table.lifetimes[0].push(now - right[i]);
                    if bin == 1 {
                        table.lifetimes[0].push(now - left[i]);
                        left[i] = now;
                        delta.joins += 1;
                    }
                } else {
                    delta.flags |= RELEASE;
                    table.lifetimes[bin].push(now - left[i]);
                    left[i] = now;
                    if bin == 1 {
                        delta.breaks += 1;
                    }
                }
            }
            if merge {
                owned.get_mut(&id).unwrap().clocks = left;
            } else {
                // A coupled removal can retire either endpoint.
                if let Some(g) = owned.get_mut(&b.id) {
                    g.clocks = vec![now; left.len()];
                }
                if let Some(g) = owned.get_mut(&a.id) {
                    g.clocks = left;
                }
            }
        }
        let mut flags: Vec<_> = tables
            .iter()
            .zip(&counts)
            .filter_map(|(t, c)| t.as_ref().map(|_| c.flags))
            .collect();
        let mut packet = b"NRPT\x01".to_vec();
        packet.extend_from_slice(&flags);
        for part in team.gather(&packet)? {
            let part = part
                .strip_prefix(b"NRPT\x01")
                .ok_or("missing point transition flags")?;
            if part.len() != flags.len() {
                return Err("inconsistent point transition flags".into());
            }
            for (total, f) in flags.iter_mut().zip(part) {
                *total |= *f;
            }
        }
        if flags.iter().all(|&f| f == 0) {
            return Ok(());
        }
        for (&id, g) in owned.iter() {
            if splits.contains_key(&id) || (g.members.len() == 2 && votes.contains_key(&id)) {
                continue;
            }
            let first = g.members[0].kind;
            if g.members.len() == 2 && first == g.members[1].kind {
                counts[first].stays[1] += 1;
            } else {
                for p in &g.members {
                    counts[p.kind].stays[0] += 1;
                }
            }
        }
        for ((i, t), f) in tables
            .iter_mut()
            .enumerate()
            .filter_map(|(i, t)| Some((i, t.as_mut()?)))
            .zip(flags)
        {
            counts[i].apply(t, now, f, team.rank() == 0)?;
        }
        Ok(())
    }
}
