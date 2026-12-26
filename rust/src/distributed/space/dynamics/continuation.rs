//! The surviving encounter probabilities belong to the last completed
//! update. Several rate files or immediate saves can intervene before
//! the next update. Keep the identity of the generating rule table.
use super::*;
use crate::input::PreviousRates;

#[derive(Clone, Copy)]
pub(super) struct Rates<'a> {
    pub(super) fingerprint: u64,
    pub(super) rules: Option<Reactions<'a>>,
    pub(super) previous: Option<&'a PreviousRates>,
}

impl<'a> Rates<'a> {
    pub(super) fn current(model: &'a Model) -> Self {
        Self {
            fingerprint: model.fingerprint,
            rules: model.rules.pair.as_ref().map(Reactions),
            previous: model.before_rates.as_deref(),
        }
    }

    pub(super) fn prefix(self, fingerprint: u64, history: bool) -> Result<Self> {
        if self.fingerprint == fingerprint {
            return Ok(self);
        }
        let prior = self
            .previous
            .into_iter()
            .flat_map(PreviousRates::iter)
            .find(|p| p.fingerprint == fingerprint && (history || !p.history_only))
            .ok_or("incompatible distributed checkpoint rates")?;
        Ok(Self {
            fingerprint,
            rules: Some(Reactions(&prior.rules)),
            previous: prior.previous.as_deref(),
        })
    }

    pub(super) fn encounter(
        self,
        a: SiteKey,
        b: SiteKey,
        prior: Previous,
    ) -> Result<crate::Encounter> {
        let rules = self.rules.ok_or("unexpected encounter")?;
        let old = rules
            .0
            .history_channel(a, b)
            .ok_or("unknown prior reaction channel")?;
        rules.prior(a, b, &rules.0.entries[old].kernel, prior)
    }
}

impl<'a> Rates<'a> {
    // New templates append channels without changing old rule indices.
    // The input compiler reconstructs the old rate tables in the same
    // order, after any real rate edits made since this addition.
    pub(super) fn extend(self, parent: &Model, model: &'a Model) -> Result<Self> {
        let current = Self::current(model);
        let mut before = current
            .previous
            .into_iter()
            .flat_map(PreviousRates::iter)
            .peekable();
        let mut original = current;
        while before.peek().is_some_and(|p| !p.history_only) {
            let rate = before.next().unwrap();
            original = Self {
                fingerprint: rate.fingerprint,
                rules: Some(Reactions(&rate.rules)),
                previous: rate.previous.as_deref(),
            };
        }
        if self.fingerprint == parent.fingerprint {
            return Ok(original);
        }
        let (old, extended) = parent
            .before_rates
            .as_deref()
            .into_iter()
            .flat_map(PreviousRates::iter)
            .zip(before)
            .find(|(old, _)| old.fingerprint == self.fingerprint)
            .ok_or("missing extended rate history")?;
        if !extended.history_only || extended.rules.entries.len() < old.rules.entries.len() {
            return Err("inconsistent extended rate table".into());
        }
        Ok(Self {
            fingerprint: extended.fingerprint,
            rules: Some(Reactions(&extended.rules)),
            previous: extended.previous.as_deref(),
        })
    }
}

// Each template has one fixed ID range. Dynamic births can occupy the
// gaps before, between and after additions, even after those IDs retire.
pub(super) struct Ranges {
    ids: Vec<std::ops::Range<u64>>,
    original: usize,
}

impl Ranges {
    pub(super) fn read(model: &Model, starts: &[u64], gaps: bool) -> Result<Self> {
        let batch: Vec<_> = model.point_batches().map(|r| r.start).collect();
        if starts.len() != batch.len() {
            return Err("wrong number of point additions".into());
        }
        let original = batch.last().copied().unwrap_or(model.templates.len());
        let mut batches = batch.into_iter().rev().zip(starts).peekable();
        let mut next = 0u64;
        let mut ids = Vec::new();
        for (i, t) in model.templates.iter().enumerate() {
            if let Some((_, &first)) = batches.next_if(|(kind, _)| *kind == i) {
                if first < next || (!gaps && first != next) {
                    return Err("inconsistent added point range".into());
                }
                next = first;
            }
            let end = next
                .checked_add(t.copies as u64)
                .ok_or("invalid point range")?;
            ids.push(next..end);
            next = end;
        }
        Ok(Self { ids, original })
    }

    pub(super) fn kind(&self, id: u64) -> Option<usize> {
        let index = self.ids.partition_point(|r| r.end <= id);
        self.ids
            .get(index)
            .filter(|r| r.contains(&id))
            .map(|_| index)
    }

    /// Serial origins and distributed shards must assign a permanent ID
    /// to the same initial template or to a kind that can be born later.
    pub(super) fn accepts(&self, model: &Model, id: u64, kind: usize, next: Option<u64>) -> bool {
        if let Some(expected) = self.kind(id) {
            return kind == expected;
        }
        next.is_some_and(|n| id < n)
            && (model.rules.sources.iter().any(|(to, _)| to.kind == kind)
                || model
                    .rules
                    .parents
                    .births
                    .iter()
                    .any(|b| b.child.kind == kind)
                || model
                    .rules
                    .pair
                    .as_ref()
                    .is_some_and(|r| r.population.can_create(kind)))
    }

    pub(super) fn end(&self) -> u64 {
        self.ids.last().map_or(0, |r| r.end)
    }

    pub(super) fn validate_added(
        &self,
        team: &dyn Exchange,
        ids: &BTreeMap<u64, usize>,
    ) -> Result<()> {
        let n = team.size() as u64;
        for range in &self.ids[self.original..] {
            let offset = (team.rank() as u64 + n - range.start % n) % n;
            for id in (range.start.saturating_add(offset)..range.end).step_by(team.size()) {
                if !ids.contains_key(&id) {
                    return Err("missing added point".into());
                }
            }
        }
        Ok(())
    }
}
