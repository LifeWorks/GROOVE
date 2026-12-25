//! Cross over from a serial origin to independent, absolute-step streams.
use super::*;

impl<'a> Dynamics<'a> {
    /// Scatter independent, fixed-population points from a serial state.
    /// Rank zero supplies the only source. The seed starts new streams
    /// keyed by absolute iteration and particle ID. MT draws do not carry
    /// over. Use resume for a distributed checkpoint instead.
    pub fn from_simulation(
        model: &'a Model,
        shape: [usize; 3],
        team: &mut dyn Exchange,
        seed: u32,
        first: Option<&Simulation<'_>>,
    ) -> Result<Self> {
        let mut settings = vec![];
        for n in shape {
            put(&mut settings, n as u64);
        }
        let mut local = vec![];
        put(&mut local, model.fingerprint);
        put(&mut local, crate::checksum(&settings));
        put(&mut local, seed.into());
        // A missing or incompatible root and an unexpected nonroot
        // source must stop every rank before the scatter.
        let source = (team.rank() == 0) == first.is_some()
            && first.is_none_or(|s| {
                s.model.fingerprint == model.fingerprint
                    && s.iteration <= model.last_iteration()
                    && s.complexes.groups.is_empty()
                    && s.next_id == s.population() as u64
                    && s.sites
                        .switches
                        .keys()
                        .eq(Self::initial_counts(model).keys())
            });
        let step = if source {
            first.map_or(0, Simulation::iteration)
        } else {
            u64::MAX
        };
        put(&mut local, step);
        let all = team.gather(&local)?;
        if all.is_empty() || all.len() != team.size() {
            return Err("missing distributed point origin".into());
        }
        for packet in &all {
            if packet.len() != local.len() || packet[..24] != local[..24] {
                return Err("inconsistent distributed point origin settings".into());
            }
            if take(&mut &packet[24..])? == u64::MAX {
                return Err("expected one matching unlinked point origin on rank zero".into());
            }
        }
        if model.rules.pair.is_some() || Population::start(model).is_some() {
            return Err("distributed import requires independent points with fixed counts".into());
        }
        let mut result = Self::initialize(model, seed, None, shape, team, first)?;
        result.step = take(&mut &all[0][24..])?;
        Ok(result)
    }
}
