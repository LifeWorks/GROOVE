//! Track sparse IDs between sampled snapshots from the edit lists,
//! including intervals during which no point survives.
use super::Result;
use std::collections::{BTreeMap, BTreeSet};

pub(super) const SUFFIX: &str = "\tallocated\tcreated_ids\tremoved_ids";

#[derive(Default)]
pub(super) struct Edits {
    next: Option<u64>,
    created: BTreeSet<u64>,
    removed: BTreeSet<u64>,
}

fn extend(ids: &mut BTreeSet<u64>, column: &str) -> Result<()> {
    if column != "-" {
        for v in column.split(',') {
            if !ids.insert(v.parse()?) {
                return Err("repeated population edit".into());
            }
        }
    }
    Ok(())
}

impl Edits {
    pub(super) fn read<'a>(&mut self, row: &'a str) -> Result<&'a str> {
        let (left, removed) = row.rsplit_once('\t').ok_or("missing removal list")?;
        let (left, created) = left.rsplit_once('\t').ok_or("missing creation list")?;
        let (left, next) = left.rsplit_once('\t').ok_or("missing allocation count")?;
        let next = next.parse()?;
        if self.next.replace(next).is_some_and(|v| v != next) {
            return Err("inconsistent distributed allocation count".into());
        }
        extend(&mut self.created, created)?;
        extend(&mut self.removed, removed)?;
        Ok(left)
    }
}

#[derive(Default)]
pub(super) struct Live {
    next: Option<u64>,
    pub(super) ids: BTreeSet<u64>,
}

impl Live {
    pub(super) fn apply<T>(
        &mut self,
        frame: &BTreeMap<u64, T>,
        expected: &[usize],
        edits: Edits,
    ) -> Result<()> {
        let next = edits.next.ok_or("incomplete distributed edit row")?;
        if let Some(prev) = self.next {
            if next < prev || !edits.created.iter().copied().eq(prev..next) {
                return Err("inconsistent new ID sequence".into());
            }
            for id in edits.removed {
                if !self.ids.remove(&id) {
                    return Err("removed point was not live".into());
                }
            }
            self.ids.extend(edits.created);
        } else {
            if !edits.removed.is_empty()
                || !edits.created.is_empty()
                || frame.keys().any(|&id| id >= next)
            {
                return Err("invalid initial population row".into());
            }
            self.ids.extend(frame.keys().copied());
        }
        self.next = Some(next);
        if expected
            .iter()
            .copied()
            .try_fold(0usize, usize::checked_add)
            != Some(self.ids.len())
            || (!frame.is_empty() && !self.ids.iter().eq(frame.keys()))
        {
            return Err("trajectory and distributed edit lists disagree".into());
        }
        Ok(())
    }
}
