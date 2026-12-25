//! Cross over from a serial origin to independent, absolute-step streams.
use super::*;
use crate::simulation::population::{apply_observations, Observations};

/// Finish the conversion on the root before the collective decision.
/// The other workers only provide an empty send list.
#[derive(Default)]
pub(super) struct Prepared {
    pub(super) packets: Vec<Vec<u8>>,
    pub(super) switches: Observations,
}

impl Prepared {
    fn read(
        model: &Model,
        shape: [usize; 3],
        ranks: usize,
        source: &Simulation<'_>,
    ) -> Result<Self> {
        let rules = Dynamics::validate(model)?;
        let grid = Grid::new(model.size, shape)?;
        let ranges = continuation::Ranges::read(model, &[], false)?;
        let variable = Population::start(model).is_some();
        let live = source.population() as u64;
        if grid.ranks != ranks
            || source.model.fingerprint != model.fingerprint
            || source.iteration > model.last_iteration()
            || source.next_id < ranges.end()
            || live > source.next_id
            || (!(variable && source.iteration > 0)
                && (source.next_id != ranges.end() || live != source.next_id))
            || !source
                .particles
                .iter()
                .all(|p| ranges.accepts(model, p.id.0, p.kind, variable.then_some(source.next_id)))
        {
            return Err("incompatible distributed point origin".into());
        }
        if let Some(rules) = rules {
            source.validate_point_history(rules.0)?;
        } else if !source.complexes.groups.is_empty() || !source.history.is_empty() {
            return Err("a fixed link cannot become a dynamic point bond".into());
        }

        // The serial solver keeps contact changes and free changes in
        // different counters. A distributed shard combines their labels
        // and adds the instantaneous bond counts only at output time.
        let mut switches = source.sites.switches.clone();
        let contacts = &source.sites.contact_counts;
        if switches.keys().ne(model.initial_switches().keys())
            || contacts.keys().ne(model.initial_contacts().keys())
        {
            return Err("incompatible point origin counters".into());
        }
        for name in contacts.keys() {
            switches.entry(name.clone()).or_default();
        }
        apply_observations(&mut switches, contacts)?;

        let stateful = Dynamics::tracks_states(model);
        let mut packets = vec![Vec::new(); ranks];
        for (slot, p) in source.particles.iter().enumerate() {
            // The lower ID owns an entire dimer even across a grid face.
            if source.complexes.owner(p.id).0 != p.id {
                continue;
            }
            let slots = source
                .complexes
                .members(p.id)
                .unwrap_or(std::slice::from_ref(&slot));
            let mut group = Group::new(
                slots
                    .iter()
                    .map(|&i| {
                        let point = &source.particles[i];
                        Member {
                            id: point.id.0,
                            kind: point.kind,
                            position: point.center,
                        }
                    })
                    .collect(),
            )?;
            if stateful {
                group.states = slots
                    .iter()
                    .map(|&i| source.particles[i].states[0])
                    .collect();
            }
            group.validate_dimer(rules)?;
            if let Some(rules) = rules {
                let keys = (p.id, ParticleId(0))..=(p.id, ParticleId(u64::MAX));
                for (&(_, peer), &event) in source.history.range(keys) {
                    let q = &source.particles[source.slot(peer)];
                    let current = rules.0.index(p, q).ok_or("missing active point channel")?;
                    let saved = rules
                        .0
                        .history_source(p, q, event)
                        .ok_or("unknown contact history")?;
                    let prior = Previous {
                        distance: event.distance(),
                        weight: event.weight(),
                        peer_state: q.states[0],
                        source: (saved != current).then_some(saved),
                    };
                    // A successful switch can change the active rate. Use
                    // the old channel for this survival, as in a shard.
                    if Rates::current(model).encounter(
                        group.key(0),
                        (q.kind, prior.peer_state),
                        prior,
                    )? != event
                    {
                        return Err("incompatible serial encounter at point origin".into());
                    }
                    group.history.insert(peer.0, prior);
                }
            }
            group.pack(&mut packets[grid.owner(group.anchor())]);
        }
        Ok(Self { packets, switches })
    }
}

impl<'a> Dynamics<'a> {
    /// Scatter free points and dynamic dimers from a serial state. Rank zero supplies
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
        let prepared = match (team.rank(), first) {
            (0, Some(source)) => Prepared::read(model, shape, team.size(), source),
            (0, None) | (_, Some(_)) => Err("expected one point origin on rank zero".into()),
            _ => Ok(Prepared::default()),
        };
        let signature = crate::checksum(&settings);
        let mut local = Vec::new();
        put(&mut local, signature);
        put(
            &mut local,
            if prepared.is_ok() {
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
                return Err(prepared
                    .err()
                    .unwrap_or_else(|| "inconsistent distributed point origin".into()));
            }
            if rank == 0 {
                step = time;
                next = take(&mut bytes)?;
                live = take(&mut bytes)?;
            }
        }
        let mut result = Self::initialize(model, seed, None, shape, team, Some(prepared?))?;
        result.step = step;
        if let Some(pop) = &mut result.population {
            pop.next = next;
            pop.live = live;
        }
        Ok(result)
    }
}
