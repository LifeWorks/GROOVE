//! Size transitions across independent regions. During a step, each
//! template needs just one flag to decide whether all stationary sizes
//! should advance. The owner of the observation keeps its contribution.
use super::*;
use crate::transitions::Table;

use super::super::statistics::add;
pub(super) use super::super::statistics::{absorb, encode};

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

impl Assemblies<'_> {
    /// Gather only the scheduled statistics on rank zero.
    pub fn transition_report(&self, team: &mut dyn Exchange) -> Result<Option<Vec<u8>>> {
        super::super::statistics::report(self.model, self.time_seconds(), &self.transitions, team)
    }
}
