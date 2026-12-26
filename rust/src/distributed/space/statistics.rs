//! Checkpoint and output reduction shared by point and rigid owners.
use super::{put, take, Exchange, Result};
use crate::{transitions::Transitions, Model};

pub(super) fn add(cell: &mut u64, value: u64) -> Result<()> {
    *cell = cell
        .checked_add(value)
        .ok_or("transition counter overflow")?;
    Ok(())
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
            return Err("inconsistent transition time".into());
        }
        for value in table.matrix.iter_mut().flatten() {
            add(value, take(data)?)?;
        }
        for samples in &mut table.lifetimes {
            for _ in 0..take(data)? {
                let ticks = take(data)?;
                if ticks > table.last {
                    return Err("inconsistent lifetime".into());
                }
                samples.push(ticks);
            }
        }
    }
    Ok(())
}

/// Combine only the scheduled statistics on rank zero. Order each
/// lifetime bin by duration, independent of which owner saw the event.
/// Workers participate in the collective and return no report.
pub(super) fn report(
    model: &Model,
    step: u64,
    local: &Transitions,
    team: &mut dyn Exchange,
) -> Result<Option<Vec<u8>>> {
    let mut totals = Transitions::new(model, 0);
    if local.0.iter().any(Option::is_some) {
        let mut data = vec![];
        encode(&mut data, local);
        let contributions = team.collect_work(data)?;
        if team.rank() != 0 {
            return Ok(None);
        }
        if contributions.len() != team.size() {
            return Err("missing transition contribution".into());
        }
        for (table, source) in totals.0.iter_mut().flatten().zip(local.0.iter().flatten()) {
            table.last = source.last;
        }
        for contribution in contributions {
            let mut data = contribution.as_slice();
            absorb(&mut totals, &mut data)?;
            if !data.is_empty() {
                return Err("extra transition data".into());
            }
        }
        for row in totals.0.iter_mut().flatten().flat_map(|t| &mut t.lifetimes) {
            row.sort_unstable();
        }
    } else if team.rank() != 0 {
        return Ok(None);
    }
    let mut report = vec![];
    totals
        .write(model, step as f64 * model.dt * 1e-6, &mut report)
        .map_err(|e| e.to_string())?;
    Ok(Some(report))
}
