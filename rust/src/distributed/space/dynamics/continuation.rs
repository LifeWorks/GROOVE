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
        let old = rules.get(a, b).ok_or("unknown prior reaction channel")?;
        rules.prior(a, b, old, prior)
    }
}
