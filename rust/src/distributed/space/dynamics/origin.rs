//! Cross over from a serial origin to independent, absolute-step streams.
use super::*;
use crate::simulation::population::{apply_observations, Observations};

/// Finish the conversion on the root before the collective decision.
/// The other workers only provide an empty send list.
#[derive(Default)]
pub(super) struct Prepared {
    pub(super) packets: Vec<Vec<u8>>,
    pub(super) switches: Observations,
    pub(super) transitions: Transitions,
    writer: u64,
    history: u64,
    additions: Vec<u64>,
}

impl Prepared {
    fn read(
        model: &Model,
        shape: [usize; 3],
        ranks: usize,
        source: &Simulation<'_>,
    ) -> Result<Self> {
        let writer = source.model.fingerprint;
        let (model, pending) = Dynamics::point_stages(model, writer)
            .map_err(|_| "incompatible distributed point origin")?;
        let rules = Dynamics::validate(model)?;
        let saved = Rates::current(model).prefix(writer, false)?;
        let history = if saved.rules.is_some_and(|r| !source.history_matches(r.0)) {
            let prior = saved
                .previous
                .into_iter()
                .flat_map(crate::input::PreviousRates::iter)
                .find(|p| source.history_matches(&p.rules))
                .ok_or("unknown point origin rate history")?;
            saved.prefix(prior.fingerprint, true)?
        } else {
            saved
        };
        let grid = Grid::new(model.size, shape)?;
        // Every added kind has fixed members. Births between additions
        // can leave gaps, so recover the actual first ID of each batch.
        let mut additions = Vec::new();
        for batch in model.point_batches() {
            let first = source
                .particles
                .iter()
                .find(|p| p.kind == batch.start)
                .ok_or("missing added point kind at origin")?;
            additions.push(first.id.0);
        }
        additions.reverse();
        let gaps =
            rules.is_some_and(|r| !r.0.population.births.is_empty()) && source.iteration != 0;
        let ranges = continuation::Ranges::read(model, &additions, gaps)?;
        let variable = Population::start(model).is_some();
        let live = source.population() as u64;
        if grid.ranks != ranks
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
        if let Some(saved) = saved.rules {
            source.validate_point_history(saved.0)?;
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

        // Keep accumulated serial counters on the root exactly once.
        // An origin owns one clock per slot. A dimer's two clocks agree.
        let mut transitions = Dynamics::tables(model);
        if model.point_transitions() {
            let source_tables = &source.sites.transitions;
            if transitions.0.len() != source_tables.0.len() {
                return Err("incompatible point origin transitions".into());
            }
            for (dest, src) in transitions.0.iter_mut().zip(&source_tables.0) {
                match (dest, src) {
                    (None, None) => (),
                    (Some(d), Some(s))
                        if d.matrix.len() == s.matrix.len()
                            && s.clocks.len() == source.population()
                            && s.last <= source.iteration =>
                    {
                        d.matrix.clone_from(&s.matrix);
                        d.lifetimes.clone_from(&s.lifetimes);
                        d.last = s.last;
                    }
                    _ => return Err("incompatible point origin table".into()),
                }
            }
        }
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
            if model.point_transitions() {
                for t in source.sites.transitions.0.iter().flatten() {
                    let time = t.clocks[slot];
                    if time > source.iteration || slots.iter().any(|&i| t.clocks[i] != time) {
                        return Err("inconsistent point origin clocks".into());
                    }
                    group.clocks.push(time);
                }
            }
            if let Some(rules) = history.rules {
                let keys = (p.id, ParticleId(0))..=(p.id, ParticleId(u64::MAX));
                for (&(_, peer), &event) in source.history.range(keys) {
                    let q = &source.particles[source.slot(peer)];
                    // A serial contact can survive solely for a free
                    // recovery and a second conversion in the next step.
                    // Owners resolve one conversion per step. Without a
                    // current channel the old survival is spent here.
                    let Some(current) = rules.0.index(p, q) else {
                        rules
                            .0
                            .history_source(p, q, event)
                            .ok_or("missing active point channel")?;
                        continue;
                    };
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
                    let a = group.key(0);
                    let b = (q.kind, prior.peer_state);
                    if history.encounter(a, b, prior)? != event {
                        return Err("incompatible serial encounter at point origin".into());
                    }
                    if model.retained_channel(Some(writer), a, b)
                        && pending
                            .iter()
                            .all(|stage| stage.retained_channel(None, a, b))
                    {
                        group.history.insert(peer.0, prior);
                    }
                }
            }
            group.pack(&mut packets[grid.owner(group.anchor())]);
        }
        Ok(Self {
            packets,
            switches,
            transitions,
            writer,
            history: history.fingerprint,
            additions,
        })
    }
}

impl<'a> Dynamics<'a> {
    /// Scatter free points and dynamic dimers from a serial state. Rank zero supplies
    /// the only source. The seed starts new streams keyed by absolute
    /// iteration and particle ID. Preserve the live count and next unused
    /// ID even when removals left holes. The serial MT cursor and removal
    /// pool order do not drive the new streams. A declared earlier
    /// writer can supply the origin. As with a manifest, remaining
    /// additions run on the receiving domains.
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
        let edited =
            model.before_add.is_some() || model.before_rates.is_some() || model.point_transitions();
        let mut local = if edited { b"NRPO\x01".to_vec() } else { vec![] };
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
        if edited && team.rank() == 0 {
            if let Ok(origin) = &prepared {
                put(&mut local, origin.writer);
                put(&mut local, origin.history);
                for &id in &origin.additions {
                    put(&mut local, id);
                }
            }
        }
        if let Ok(origin) = &prepared {
            for t in origin.transitions.0.iter().flatten() {
                put(&mut local, t.last);
            }
        }
        let all = team.gather(&local)?;
        if all.is_empty() || all.len() != team.size() {
            return Err("missing distributed point origin".into());
        }
        let mut step = 0;
        let mut next = 0;
        let mut live = 0;
        let mut metadata = &[][..];
        for (rank, packet) in all.iter().enumerate() {
            let mut bytes = if edited {
                packet
                    .strip_prefix(b"NRPO\x01")
                    .ok_or("inconsistent distributed point origin")?
            } else {
                packet.as_slice()
            };
            if bytes.len() < 32
                || (bytes.len() != 32 && (!edited || rank != 0))
                || take(&mut bytes)? != signature
            {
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
                metadata = bytes;
            }
        }
        let writer = if edited {
            take(&mut metadata)?
        } else {
            model.fingerprint
        };
        let (base, pending) = Self::point_stages(model, writer)?;
        let saved = Rates::current(base).prefix(writer, false)?;
        let history_rates = if edited {
            saved.prefix(take(&mut metadata)?, true)?
        } else {
            saved
        };
        let mut additions = Vec::new();
        for _ in base.point_batches() {
            additions.push(take(&mut metadata)?);
        }
        let mut prepared = prepared?;
        if team.rank() != 0 {
            prepared.transitions = Self::tables(base);
        }
        for t in prepared.transitions.0.iter_mut().flatten() {
            t.last = take(&mut metadata)?;
            if t.last > step {
                return Err("invalid point origin transition time".into());
            }
        }
        if !metadata.is_empty() {
            return Err("unexpected distributed point origin metadata".into());
        }
        let mut result = Self::initialize(base, seed, None, shape, team, Some(prepared))?;
        result.history_rates = history_rates;
        result.additions = additions;
        result.step = step;
        if let Some(pop) = &mut result.population {
            pop.next = next;
            pop.live = live;
        }
        result.apply_stages(team, pending)
    }
}
