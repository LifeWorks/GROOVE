//! Persistent rigid IDs are issued in alternating runs of declared
//! copies and stochastic births. A rate change alone starts no new run.
use super::Model;
use std::collections::BTreeSet;

impl Model {
    pub(crate) fn rigid_batch_count(&self) -> usize {
        if !self.bulk_population() {
            return 0;
        }
        std::iter::successors(Some(self), |m| m.before_add.as_deref())
            .filter(|m| {
                m.before_add
                    .as_deref()
                    .is_some_and(|p| p.templates.len() < m.templates.len() && p.bulk_population())
            })
            .count()
    }

    // Check either a complete sorted population or a residue class routed
    // to one rank. A source first enabled after an addition cannot explain
    // any births before that addition. Later losses can retire older IDs.
    pub(crate) fn bulk_ids_valid(
        &self,
        next: u64,
        inserted: &[u64],
        rank: usize,
        ranks: usize,
        ids: impl Iterator<Item = (u64, usize)>,
    ) -> bool {
        let owned = |end: u64| end.saturating_sub(rank as u64).div_ceil(ranks as u64);
        let mut sinks = BTreeSet::new();
        // A live ID can have changed sides after allocation. Follow only
        // its declared partner and directions enabled since that stage.
        let mut destinations = BTreeSet::new();
        let mut stages = Vec::<(usize, BTreeSet<usize>)>::new();
        for model in std::iter::successors(Some(self), |m| m.before_add.as_deref())
            .take_while(|m| m.bulk_population())
        {
            let count = model.templates.len();
            if stages.last().is_none_or(|(types, _)| *types != count) {
                stages.push((count, BTreeSet::new()));
            }
            let sources = &mut stages.last_mut().unwrap().1;
            if let Some(wall) = &model.compartment {
                for transfer in &wall.transfers {
                    for kind in transfer.kinds {
                        if wall.active(kind) && wall.density > 0. {
                            destinations.insert((kind, wall.destination(kind).unwrap()));
                        }
                    }
                }
            }
            for &(pat, mean) in &model.rules.sources {
                if mean > 0. || model.rules.target_sources.contains(&pat.kind) {
                    sources.insert(pat.kind);
                }
            }
            for &(pat, chance) in &model.rules.removal {
                if chance > 0. || model.rules.target_sinks.contains(&pat.kind) {
                    sinks.insert(pat.kind);
                }
            }
            for &(from, to) in &destinations {
                if from < count && to < count && sources.contains(&from) {
                    sources.insert(to);
                }
                if sinks.contains(&to) {
                    sinks.insert(from);
                }
            }
        }
        if stages.len() != inserted.len() + 1 {
            return false;
        }
        let mut ids = ids.peekable();
        let mut at = 0u64;
        let mut first = 0;
        for ((types, sources), stop) in stages
            .into_iter()
            .rev()
            .zip(inserted.iter().copied().chain(std::iter::once(next)))
        {
            for (kind, template) in self.templates.iter().enumerate().take(types).skip(first) {
                let Some(end) = at.checked_add(template.copies as u64) else {
                    return false;
                };
                let mut seen = 0;
                while let Some((_, actual)) = ids.next_if(|&(id, _)| id < end) {
                    if actual != kind && !destinations.contains(&(kind, actual)) {
                        return false;
                    }
                    seen += 1;
                }
                if !sinks.contains(&kind) && seen != owned(end) - owned(at) {
                    return false;
                }
                at = end;
            }
            if at > stop || (at < stop && sources.is_empty()) {
                return false;
            }
            let mut births = 0;
            while let Some((_, kind)) = ids.next_if(|&(id, _)| id < stop) {
                if !sources.contains(&kind) {
                    return false;
                }
                births += 1;
            }
            if sources.is_disjoint(&sinks) && births != owned(stop) - owned(at) {
                return false;
            }
            first = types;
            at = stop;
        }
        ids.next().is_none()
    }
}
