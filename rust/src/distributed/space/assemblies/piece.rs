//! A piece is one connected component, with site order, actual rotated
//! offsets and a single copy of each survivor on its first endpoint.
use super::*;
use crate::distributed::{local::read_member, write_particle};
use crate::spatial::distance;

#[derive(Clone)]
struct Survivor {
    key: Key,
    diffusion: f64,
    distance: f64,
    weight: f64,
    probability: f64,
}

#[derive(Default, Clone)]
pub(super) struct Piece {
    pub particles: Vec<Particle>,
    order: Vec<Vec<usize>>,
    // Member-major ticks, one for each template recording transitions.
    clocks: Vec<u64>,
    pub edges: Vec<(Endpoint, Endpoint)>,
    previous: Vec<Survivor>,
}

fn endpoints(bytes: &mut &[u8]) -> Result<Key> {
    let mut key = [Endpoint::new(0, 0); 2];
    for end in &mut key {
        *end = Endpoint::new(take(bytes)?, take(bytes)? as usize);
    }
    Ok(key)
}

impl Piece {
    pub(super) fn added(particle: Particle, clock_count: usize, step: u64) -> Self {
        Self {
            order: vec![(0..particle.offsets.len()).collect()],
            particles: vec![particle],
            clocks: vec![step; clock_count],
            ..Self::default()
        }
    }

    pub(super) fn extend_clocks(&mut self, old: usize, new: usize, step: u64) {
        if old != new {
            let mut clocks = vec![step; self.particles.len() * new];
            for (i, row) in clocks.chunks_exact_mut(new).enumerate() {
                row[..old].copy_from_slice(&self.clocks[i * old..(i + 1) * old]);
            }
            self.clocks = clocks;
        }
    }

    pub fn has_history(&self) -> bool {
        !self.previous.is_empty()
    }

    pub fn id(&self) -> u64 {
        self.particles[0].id.0
    }

    pub fn anchor(&self) -> Vec3 {
        self.particles[0].center
    }

    pub fn write(&self, out: &mut Vec<u8>) {
        for n in [self.particles.len(), self.edges.len(), self.previous.len()] {
            put(out, n as u64);
        }
        for (p, order) in self.particles.iter().zip(&self.order) {
            write_particle(out, p);
            for &v in p.states.iter().chain(order) {
                put(out, v as u64);
            }
        }
        for &clock in &self.clocks {
            put(out, clock);
        }
        for [a, b] in self
            .edges
            .iter()
            .map(|&(a, b)| [a, b])
            .chain(self.previous.iter().map(|h| h.key))
        {
            for e in [a, b] {
                put(out, e.particle.0);
                put(out, e.site as u64);
            }
        }
        for h in &self.previous {
            for v in [h.diffusion, h.distance, h.weight, h.probability] {
                put(out, v.to_bits());
            }
        }
    }

    pub fn read(model: &Model, bytes: &mut &[u8]) -> Result<Self> {
        let (n, bonds, histories) = (take(bytes)?, take(bytes)?, take(bytes)?);
        if n == 0 {
            return Err("empty rigid complex".into());
        }
        let mut part = Self::default();
        for _ in 0..n {
            let mut p = read_member(model, bytes)?;
            p.validate_plane_anchor(model)?;
            if model
                .compartment
                .as_ref()
                .is_some_and(|wall| !wall.accepts(p.kind, p.center))
            {
                return Err("rigid member on wrong compartment side".into());
            }
            let mut order = vec![];
            for site in &model.templates[p.kind].sites {
                let value = take(bytes)? as usize;
                if value >= site.states.len().max(1) {
                    return Err("unknown rigid site state".into());
                }
                p.states.push(value);
            }
            for _ in &p.states {
                order.push(take(bytes)? as usize);
            }
            let mut sorted = order.clone();
            sorted.sort_unstable();
            if sorted.into_iter().ne(0..p.states.len()) {
                return Err("invalid rigid visit order".into());
            }
            part.particles.push(p);
            part.order.push(order);
        }
        if part.particles.windows(2).any(|w| w[0].id >= w[1].id) {
            return Err("unordered rigid complex".into());
        }
        for _ in model.templates.iter().filter(|t| t.transitions.is_some()) {
            for _ in 0..n {
                part.clocks.push(take(bytes)?);
            }
        }
        for _ in 0..bonds {
            let [a, b] = endpoints(bytes)?;
            part.edges.push((a, b));
        }
        let keys = (0..histories)
            .map(|_| endpoints(bytes))
            .collect::<Result<Vec<_>>>()?;
        for key in keys {
            part.previous.push(Survivor {
                key,
                diffusion: f64::from_bits(take(bytes)?),
                distance: f64::from_bits(take(bytes)?),
                weight: f64::from_bits(take(bytes)?),
                probability: f64::from_bits(take(bytes)?),
            });
        }
        Ok(part)
    }

    pub fn split(sim: &Simulation<'_>) -> Vec<Self> {
        let mut parts = BTreeMap::<ParticleId, Self>::new();
        let owner = |p| sim.complexes.owner(p).0;
        for (slot, (p, order)) in sim.particles.iter().zip(&sim.sites.order).enumerate() {
            let part = parts.entry(owner(p.id)).or_default();
            part.particles.push(p.clone());
            part.order.push(order.clone());
            part.clocks.extend(
                sim.sites
                    .transitions
                    .0
                    .iter()
                    .flatten()
                    .map(|t| t.clocks[slot]),
            );
        }
        for &(a, b) in &sim.complexes.dynamic_bonds {
            parts
                .get_mut(&owner(a.particle))
                .unwrap()
                .edges
                .push((a, b));
        }
        for (&key, &(diffusion, event)) in sim.sites.ordered_history() {
            parts
                .get_mut(&owner(key[0].particle))
                .unwrap()
                .previous
                .push(Survivor {
                    key,
                    diffusion,
                    distance: event.distance(),
                    weight: event.weight(),
                    probability: event.probability(),
                });
        }
        parts.into_values().collect()
    }

    // A fragment's center of mass stays inside the ball of molecular
    // centers, even if a bond breaks. The site lever arm is therefore
    // at most twice the extent. Relative diffusion adds, so the sum of
    // the two single-body search distances covers the pair cutoff.
    pub fn envelope(&self, model: &Model, id: u64, motion: bool) -> Envelope {
        let rule = model.assembly.as_ref().unwrap();
        let center = self.anchor();
        let mut extent = 0f64;
        let mut d = 0f64;
        let mut dr = 0f64;
        for p in &self.particles {
            let template = &model.templates[p.kind];
            let reach = p
                .offsets
                .iter()
                .map(|&v| distance(v, [0.; 3]))
                .fold(template.serial_radius(), f64::max);
            extent = extent.max(distance(center, p.center) + reach);
            d = d.max(template.d[0].abs());
            dr = dr.max(template.dr[2].abs());
        }
        extent += 1e-9 * self.edges.len() as f64;
        let contact = rule
            .radius
            .max(rule.separation)
            .max(rule.loop_cutoff)
            .max(1.)
            * 0.5;
        let extra = if motion {
            let lever = 2. * extent;
            // 1-cos(x) <= min(2,x^2/2), including daughters of a split.
            let rotational = (2. / 3.) * lever.powi(2) * dr.min(1. / model.dt);
            3. * (6. * (d + rotational) * model.dt).sqrt()
        } else {
            0.
        };
        Envelope {
            id,
            center,
            radius: (extent + contact + extra).next_up(),
        }
    }
}

pub(super) fn configuration<'a>(
    model: &'a Model,
    step: u64,
    next_id: u64,
    seed: u32,
    parts: &[Piece],
) -> Result<Simulation<'a>> {
    let mut ordered: Vec<_> = parts
        .iter()
        .flat_map(|part| part.particles.iter().zip(&part.order))
        .collect();
    ordered.sort_unstable_by_key(|(p, _)| p.id);
    if ordered.windows(2).any(|w| w[0].0.id == w[1].0.id) {
        return Err("repeated regional particle".into());
    }
    let (particles, order): (Vec<_>, Vec<_>) = ordered
        .into_iter()
        .map(|(p, o)| (p.clone(), o.clone()))
        .unzip();
    let complexes = Complexes::build(
        model,
        &particles,
        parts.iter().flat_map(|p| p.edges.iter().copied()),
    )?;
    let mut sim = Simulation {
        model,
        iteration: step,
        next_id,
        rng: Rng::new(seed),
        sites: SiteState {
            order,
            sizes: vec![0; model.event_bins()],
            transitions: crate::transitions::Transitions::new(model, particles.len()),
            switches: model.initial_switches(),
            contact_counts: model.initial_contacts(),
            ..Default::default()
        },
        particles,
        complexes,
        history: Default::default(),
        associations: Default::default(),
        removal_order: vec![],
        time_origin: None,
        bond_changes: vec![],
    };
    if model.records_transitions() {
        for part in parts {
            let mut clocks = part.clocks.iter();
            for p in &part.particles {
                let slot = sim.slot(p.id);
                for table in sim.sites.transitions.0.iter_mut().flatten() {
                    table.clocks[slot] = *clocks.next().ok_or("missing rigid transition clock")?;
                }
            }
        }
    }
    Ok(sim)
}

pub(super) fn simulation<'a>(
    model: &'a Model,
    history_model: &Model,
    step: u64,
    next_id: u64,
    seed: u32,
    parts: &[Piece],
) -> Result<Simulation<'a>> {
    let mut sim = configuration(model, step, next_id, seed, parts)?;
    let rule = history_model.assembly.as_ref().unwrap();
    let edited = history_model.fingerprint != model.fingerprint;
    for h in parts.iter().flat_map(|p| &p.previous) {
        let key = h.key;
        // Once a peer lies outside the new search region there is no
        // candidate that can consume this one-step survival weight.
        if crate::turnover::point_slot(&sim.particles, key[1].particle).is_none() {
            continue;
        }
        if edited && !sim.retained_rigid_channel(history_model.fingerprint, key, h.diffusion)? {
            continue;
        }
        let product = rule
            .lookup(&sim, key)
            .ok_or("missing rigid history product")?;
        let on = sim
            .history_on(product, key, h.diffusion)?
            .ok_or("missing rigid history channel")?;
        let kernel = sim.history_kernel(product, key, h.diffusion, on)?;
        let event = if rule.preceding_plane_step(product).is_some() {
            let data = [h.distance, h.weight, h.probability];
            kernel
                .weighted(h.distance, h.weight)
                .ok()
                .filter(|e| e.probability() == h.probability)
                .or_else(|| sim.plane_step_event(rule, product, key, h.diffusion, data))
                .ok_or("unmatched distributed plane contact probability")?
        } else {
            crate::Encounter::transferred(&kernel, h.distance, h.probability, h.weight)?
        };
        if sim
            .sites
            .history
            .insert(key, (h.diffusion, event))
            .is_some()
        {
            return Err("duplicate rigid survival weight".into());
        }
    }
    if edited && !sim.sites.history.is_empty() {
        sim.sites.prior_rates = Some(history_model.fingerprint);
    }
    Ok(sim)
}
