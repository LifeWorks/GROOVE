//! Size transitions across independent regions. During a step, each
//! template needs just one flag to decide whether all stationary sizes
//! should advance. The owner of the observation keeps its contribution.
use super::*;
use crate::transitions::Table;

fn add(cell: &mut u64, value: u64) -> Result<()> {
    *cell = cell
        .checked_add(value)
        .ok_or("transition counter overflow")?;
    Ok(())
}

fn combine(total: &mut Table, other: Table) -> Result<()> {
    for (cell, value) in total
        .matrix
        .iter_mut()
        .flatten()
        .zip(other.matrix.into_iter().flatten())
    {
        add(cell, value)?;
    }
    for (dest, samples) in total.lifetimes.iter_mut().zip(other.lifetimes) {
        dest.extend(samples);
    }
    Ok(())
}

// A replay discards both the size changes and the uncharged stays.
pub(super) struct Delta {
    changes: Transitions,
    unchanged: Vec<Vec<u64>>,
}

impl Delta {
    pub fn new(model: &Model) -> Self {
        Self {
            changes: Transitions::new(model, 0),
            unchanged: model
                .templates
                .iter()
                .map(|t| vec![0; t.transitions.unwrap_or(0)])
                .collect(),
        }
    }

    pub fn include(&mut self, local: Transitions, pieces: &[Piece], step: u64) -> Result<()> {
        for (kind, table) in local.0.into_iter().enumerate() {
            let Some(table) = table else { continue };
            if table.last == step {
                // The serial event already counted every other component
                // of this region, including simultaneous departures.
                let delta = self.changes.0[kind].as_mut().unwrap();
                delta.last = step;
                combine(delta, table)?;
            } else {
                for part in pieces {
                    let count = part.particles.iter().filter(|p| p.kind == kind).count();
                    if count > 0 {
                        let n = self.unchanged[kind]
                            .get_mut(count - 1)
                            .ok_or("transition matrix size exceeded")?;
                        add(n, 1)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Combine independent worker ranges in increasing region order.
    /// Stays remain pending until all owners agree a size changed.
    pub fn merge(&mut self, other: Self) -> Result<()> {
        for (kind, table) in other.changes.0.into_iter().enumerate() {
            let Some(table) = table else { continue };
            let total = self.changes.0[kind].as_mut().unwrap();
            total.last = total.last.max(table.last);
            combine(total, table)?;
            for (dest, &count) in self.unchanged[kind].iter_mut().zip(&other.unchanged[kind]) {
                add(dest, count)?;
            }
        }
        Ok(())
    }

    pub fn commit<E: Exchange + ?Sized>(
        self,
        team: &mut E,
        totals: &mut Transitions,
        step: u64,
    ) -> Result<()> {
        for (kind, table) in self.changes.0.into_iter().enumerate() {
            let Some(mut table) = table else { continue };
            if !any(team, table.last == step)? {
                continue;
            }
            let total = totals.0[kind].as_mut().unwrap();
            let ticks = step - total.last;
            for (i, &count) in self.unchanged[kind].iter().enumerate() {
                let stays = count
                    .checked_mul(ticks)
                    .ok_or("transition counter overflow")?;
                add(&mut table.matrix[i][i], stays)?;
            }
            combine(total, table)?;
            total.last = step;
        }
        Ok(())
    }
}

// The same integer representation is used for checkpoint shards and
// scheduled output. Member clocks live on the migrating pieces.
pub(super) fn encode(data: &mut Vec<u8>, state: &Transitions) {
    for table in state.0.iter().flatten() {
        put(data, table.last);
        for &value in table.matrix.iter().flatten() {
            put(data, value);
        }
        for samples in &table.lifetimes {
            put(data, samples.len() as u64);
            for &value in samples {
                put(data, value);
            }
        }
    }
}

pub(super) fn absorb(total: &mut Transitions, data: &mut &[u8]) -> Result<()> {
    for table in total.0.iter_mut().flatten() {
        if take(data)? != table.last {
            return Err("inconsistent rigid transition time".into());
        }
        for value in table.matrix.iter_mut().flatten() {
            add(value, take(data)?)?;
        }
        for samples in &mut table.lifetimes {
            for _ in 0..take(data)? {
                let ticks = take(data)?;
                if ticks > table.last {
                    return Err("inconsistent rigid lifetime".into());
                }
                samples.push(ticks);
            }
        }
    }
    Ok(())
}

impl Assemblies<'_> {
    /// Combine only the scheduled statistics on rank zero. Order each
    /// lifetime bin by duration, independent of which owner saw the event.
    /// Workers participate in the collective and return no report.
    pub fn transition_report(&self, team: &mut dyn Exchange) -> Result<Option<Vec<u8>>> {
        let mut totals = Transitions::new(self.model, 0);
        if self.model.records_transitions() {
            let mut data = vec![];
            encode(&mut data, &self.transitions);
            let contributions = team.collect_work(data)?;
            if self.rank != 0 {
                return Ok(None);
            }
            if contributions.len() != team.size() {
                return Err("missing rigid transition contribution".into());
            }
            for (table, source) in totals
                .0
                .iter_mut()
                .flatten()
                .zip(self.transitions.0.iter().flatten())
            {
                table.last = source.last;
            }
            for contribution in contributions {
                let mut data = contribution.as_slice();
                absorb(&mut totals, &mut data)?;
                if !data.is_empty() {
                    return Err("extra rigid transition data".into());
                }
            }
            for row in totals.0.iter_mut().flatten().flat_map(|t| &mut t.lifetimes) {
                row.sort_unstable();
            }
        } else if self.rank != 0 {
            return Ok(None);
        }
        let mut report = vec![];
        totals
            .write(self.model, self.step, &mut report)
            .map_err(|e| e.to_string())?;
        Ok(Some(report))
    }
}
