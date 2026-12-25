//! Cross over from a serial origin to independent, absolute-step streams.
use super::*;

impl<'a> Dynamics<'a> {
    /// Scatter independent points from a serial state. Rank zero supplies
    /// the only source. The seed starts new streams keyed by absolute
    /// iteration and particle ID. Preserve the live count and next unused
    /// ID even when removals left holes. The serial MT cursor and removal
    /// pool order do not drive the new streams. Use resume for a manifest.
    pub fn from_simulation(
        model: &'a Model,
        shape: [usize; 3],
        team: &mut dyn Exchange,
        seed: u32,
        first: Option<&Simulation<'_>>,
    ) -> Result<Self> {
        let mut settings = vec![];
        put(&mut settings, model.fingerprint);
        put(&mut settings, seed.into());
        for n in shape {
            put(&mut settings, n as u64);
        }
        let ranges = continuation::Ranges::read(model, &[], false)?;
        let variable = Population::start(model).is_some();
        // Check the same identity rule used by the manifest reader before
        // accepting a source. Keep the full particle list on the root only.
        let valid = (team.rank() == 0) == first.is_some()
            && first.is_none_or(|s| {
                let live = s.population() as u64;
                s.model.fingerprint == model.fingerprint
                    && s.iteration <= model.last_iteration()
                    && s.complexes.groups.is_empty()
                    && s.next_id >= ranges.end()
                    && live <= s.next_id
                    && ((variable && s.iteration > 0)
                        || (s.next_id == ranges.end() && live == s.next_id))
                    && s.sites
                        .switches
                        .keys()
                        .eq(Self::initial_counts(model).keys())
                    && s.particles.iter().all(|p| {
                        ranges.accepts(model, p.id.0, p.kind, variable.then_some(s.next_id))
                    })
            });
        let signature = crate::checksum(&settings);
        let mut local = Vec::new();
        put(&mut local, signature);
        put(
            &mut local,
            if valid {
                first.map_or(0, Simulation::iteration)
            } else {
                u64::MAX
            },
        );
        put(&mut local, first.map_or(0, |s| s.next_id));
        put(&mut local, first.map_or(0, |s| s.population() as u64));
        let all = team.gather(&local)?;
        if all.is_empty() || all.len() != team.size() {
            return Err("missing distributed point origin".into());
        }
        let mut step = 0;
        let mut next = 0;
        let mut live = 0;
        for (rank, packet) in all.iter().enumerate() {
            let mut bytes = &packet[..];
            if packet.len() != local.len() || take(&mut bytes)? != signature {
                return Err("inconsistent distributed point origin settings".into());
            }
            let time = take(&mut bytes)?;
            if time == u64::MAX {
                return Err("expected one matching unlinked point origin on rank zero".into());
            }
            if rank == 0 {
                step = time;
                next = take(&mut bytes)?;
                live = take(&mut bytes)?;
            }
        }
        if model.rules.pair.is_some() {
            return Err("distributed point import requires independent particles".into());
        }
        let mut result = Self::initialize(model, seed, None, shape, team, first)?;
        result.step = step;
        if let Some(pop) = &mut result.population {
            pop.next = next;
            pop.live = live;
        }
        Ok(result)
    }
}
