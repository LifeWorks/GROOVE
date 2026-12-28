//! Experimental assembly in a reflecting box or sphere.
mod cluster;
mod history;
mod population;
use crate::events::Action;
use crate::{
    complex::Complexes,
    input::Vec3,
    rigid::Body,
    site_rules::{Assembly, Product},
    spatial::distance,
    Encounter, Endpoint, PairKernel3D, ParticleId, Result, Simulation,
};
pub(crate) use history::History;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) type Key = [Endpoint; 2];

impl crate::simulation::Particle {
    pub(crate) fn validate_plane_anchor(&self, model: &crate::Model) -> Result<()> {
        let template = &model.templates[self.kind];
        if template.planar
            && (distance(self.offsets[0], template.sites[0].offset) > 1e-8
                || (self.center[2] + model.size[2] / 2.).abs() > 1e-8)
        {
            return Err("invalid anchored site".into());
        }
        Ok(())
    }
}

pub(crate) enum Association<'a> {
    Pair(Key),
    Surface(
        &'a crate::reservoir::Reservoir,
        &'a crate::reservoir::Contact,
    ),
}
#[derive(Clone, Default)]
pub(crate) struct SiteState {
    // Execution policy for a temporary spatial trial and all its retries.
    // The enclosing worker already owns the entire contact region.
    pub region_worker: bool,
    pub trial_particles: crate::simulation::TrialParticles,
    pub candidate_rows: CandidateRows,
    pub point_slots: crate::turnover::PointSlots,
    pub switches: BTreeMap<String, i64>,
    pub contact_counts: BTreeMap<String, i64>,
    pub lipid_conversions: i64,
    // State-specific implicit pools share one protein attachment site.
    // The stored product identifies which free pool to restore on release.
    pub free_lipids: Vec<usize>,
    pub lipid_products: Vec<Option<usize>>,
    // Sampling order for whole free monomers, independent of storage order.
    pub monomers: Vec<ParticleId>,
    // First issued ID of each template batch added after turnover began.
    pub batch_starts: Vec<u64>,
    // Links originally closed without projection and still present after
    // a different edge of the ring was released.
    pub opened: BTreeSet<Key>,
    // Endpoints of newly separated dimers. Other sites of the two frozen
    // bodies can still be closer than their reaction radius on release.
    pub released: BTreeMap<[ParticleId; 2], [usize; 2]>,
    pub attached: Vec<bool>,
    pub carrier: Option<crate::angles::rod::Carrier>,
    // Each retry can replace a proposal or return to a substep's start.
    // Key the rounded component center by the exact molecular pose.
    pub rod_centers: BTreeMap<(usize, [u64; 3]), Vec3>,
    pub anchor_sites: Vec<Vec<usize>>,
    pub added_at: u64,
    pub transitions: crate::transitions::Transitions,
    pub history: History,
    // All pending contacts came from the same step. Preserve its original
    // rule table across edits until the next step consumes the survival.
    pub prior_rates: Option<u64>,
    pub order: Vec<Vec<usize>>,
    pub sizes: Vec<u64>,
    // Partner, system, span, then displacement in the same dimension
    // order as successful events (bulk, mixed, plane).
    pub rejected: [u64; 6],
}

impl SiteState {
    // The probability and selection passes look up contacts by key. Only
    // checkpoints, exports and distributed fragments need canonical order.
    pub(crate) fn ordered_history(&self) -> Vec<(&Key, &(f64, Encounter))> {
        let mut entries: Vec<_> = self.history.iter().collect();
        entries.sort_unstable_by_key(|(key, _)| *key);
        entries
    }
}

#[derive(Clone, Copy)]
struct Mobility {
    planar: bool,
    flat_rotation: bool,
    center: Vec3,
    d: f64,
    dr: f64,
}
pub(crate) fn rotational_diffusion(r: f64, dr: f64, dt: f64, planar: bool) -> f64 {
    rotation_by_radius(dr, dt, planar)(r)
}

// All sites on one body share the angle. Keep the multiplications and
// division in their original order for each different lever arm.
fn rotation_by_radius(dr: f64, dt: f64, planar: bool) -> impl Fn(f64) -> f64 {
    let dimensions = if planar { 2. } else { 3. };
    let angle = (2. * (dimensions - 1.) * dr * dt).sqrt();
    let change = 1. - angle.cos();
    move |r| 2. * r * r * change / (2. * dimensions * dt)
}

impl Mobility {
    fn relative(self, other: Self, x: f64, y: f64) -> f64 {
        match (self.planar, other.planar) {
            (true, true) => crate::plane::quantize(x + y),
            (false, true) => x + y - other.d / 3.,
            (true, false) => y + x - self.d / 3.,
            _ => x + y,
        }
    }
    fn diffuse(self, r: f64, dt: f64) -> f64 {
        self.d + rotational_diffusion(r, self.dr, dt, self.flat_rotation)
    }

    fn site_diffusion(self, dt: f64) -> impl Fn(Vec3) -> f64 {
        let rotation = rotation_by_radius(self.dr, dt, self.flat_rotation);
        move |pos| {
            let radius = if pos == self.center {
                0.
            } else {
                distance(pos, self.center)
            };
            self.d + rotation(radius)
        }
    }
}

#[derive(Clone, Default)]
struct Candidates {
    pairs: Vec<Visit>,
    // Earlier cells have already appended their contacts when this
    // particle visits the implicit surface. Its outgoing pairs come next.
    surface_at: usize,
    surface_visits: usize,
    cleared: bool,
}

// Two consecutive searches often visit the same neighbors. Reuse the space
// for their lists, but rebuild every visit and surface cursor from scratch.
#[derive(Default)]
pub(crate) struct CandidateRows(Vec<Candidates>);

impl Clone for CandidateRows {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl CandidateRows {
    fn prepare(&mut self, count: usize) -> Vec<Candidates> {
        let mut rows = std::mem::take(&mut self.0);
        rows.truncate(count);
        for row in &mut rows {
            row.pairs.clear();
            row.surface_at = 0;
            row.surface_visits = 0;
            row.cleared = false;
        }
        rows.resize_with(count, Candidates::default);
        rows
    }
}

#[derive(Clone, Copy)]
enum Visit {
    Reaction(Key, f64, f64),
    // The first endpoint has just computed the shared encounter. Its
    // partner may still need the history if the first proposal fails.
    Evaluated(Key, f64),
    Exclusion(Key),
}

impl Visit {
    fn endpoints(self) -> Key {
        match self {
            Self::Reaction(key, ..) | Self::Evaluated(key, _) | Self::Exclusion(key) => key,
        }
    }

    fn reaction(self) -> Option<Key> {
        match self {
            Self::Reaction(key, ..) | Self::Evaluated(key, _) => Some(key),
            Self::Exclusion(_) => None,
        }
    }
}

impl Simulation<'_> {
    // A successful passage replaces the source species. Its old visits
    // have ceased to exist, including any other sites on the same partner.
    fn remove_transmitted_visits(&mut self, i: usize, lists: &mut [Candidates]) {
        let source = self.particles[i].id;
        let mut partners = BTreeSet::new();
        for visit in std::mem::take(&mut lists[i].pairs) {
            let key = visit.endpoints();
            self.sites.history.remove(&key);
            let [a, b] = key.map(|e| e.particle);
            partners.insert(if a == source { b } else { a });
        }
        for partner in partners {
            lists[self.slot(partner)]
                .pairs
                .retain(|visit| visit.endpoints().iter().all(|e| e.particle != source));
        }
    }

    pub(crate) fn member_slice<'a>(&'a self, i: &'a usize) -> &'a [usize] {
        self.complexes
            .members(self.particles[*i].id)
            .unwrap_or(std::slice::from_ref(i))
    }
    pub(crate) fn members(&self, i: usize) -> Vec<usize> {
        self.member_slice(&i).to_vec()
    }
    pub(crate) fn component_body(&self, indices: &[usize]) -> Result<Body> {
        let members = indices.iter().map(|&i| {
            let p = &self.particles[i];
            let t = &self.model.templates[p.kind];
            (p.center, t.mass, t.d, t.dr)
        });
        // Virtual carriers contribute drag without shifting the center of mass.
        let count = if self.model.reservoir().is_some() {
            self.anchors(indices)
        } else {
            0
        };
        let carrier = &self.model.templates[0];
        Body::properties(members.chain((0..count).map(|_| ([0.; 3], 0., carrier.d, carrier.dr))))
    }
    pub(crate) fn component_radius(&self, indices: &[usize], center: [f64; 3]) -> f64 {
        indices
            .iter()
            .map(|&i| {
                let p = &self.particles[i];
                distance(center, p.center)
                    + p.offsets
                        .iter()
                        .map(|&v| distance([0.; 3], v))
                        .fold(0., f64::max)
            })
            .fold(0., f64::max)
    }
    fn mobility(&self, indices: &[usize]) -> Result<Mobility> {
        Ok(self.body_mobility(indices, self.component_body(indices)?))
    }

    fn body_mobility(&self, indices: &[usize], body: Body) -> Mobility {
        let n = self.anchors(indices);
        let planar = n > 0;
        Mobility {
            planar,
            flat_rotation: self.model.templates[0].numerics.flat(
                if planar { 0. } else { body.d[2] },
                false,
                planar,
            ),
            center: body.center,
            d: if planar && self.model.reservoir().is_some() {
                self.reservoir_diffusion(indices, n)
            } else if planar {
                crate::plane::quantize(body.d[0])
            } else {
                body.d[0]
            },
            dr: body.dr[2],
        }
    }
    fn surface_count(&self, key: Key) -> usize {
        if !self.model.uses_localization() {
            return 0;
        }
        key.into_iter()
            .filter(|e| self.anchors(self.member_slice(&self.slot(e.particle))) > 0)
            .count()
    }

    pub(crate) fn site_kernel(
        &self,
        product: &Product,
        key: Key,
        d: f64,
        on: f64,
    ) -> Result<crate::pair::Kernel> {
        use crate::pair::Kernel;
        match self.surface_count(key) {
            2 => {
                // Validate the mobility before using it to construct a table.
                let [a, b] = key.map(|e| -> Result<f64> {
                    let m = self.mobility(self.member_slice(&self.slot(e.particle)))?;
                    Ok(m.diffuse(distance(m.center, self.position(e)), self.model.dt))
                });
                let expected = crate::plane::quantize(a? + b?);
                if d != expected {
                    return Err("invalid planar encounter mobility".into());
                }
                let table = product.planar.resolve(d, on, || {
                    crate::plane::Plane::configured(
                        product.radius,
                        d,
                        self.model.dt,
                        on / product.surface_length,
                        &self.model.templates[0].numerics.integration,
                    )
                    .map(Into::into)
                })?;
                Ok(Kernel::Surface(table))
            }
            count => Ok(Kernel::Bulk(PairKernel3D::new(
                d,
                self.model.dt,
                product.radius,
                on * (count + 1) as f64,
            )?)),
        }
    }

    // A soluble encounter with a rod can survive attachment of the
    // other end of that rod. The checkpoint stores the old mobility.
    pub(crate) fn prior_plane_mobility(&self, [a, b]: Key) -> Option<f64> {
        if !self.model.explicit_network() {
            return None;
        }
        let [i, j] = [a, b].map(|e| self.slot(e.particle));
        if self.particles[i].kind != 1
            || self.particles[j].kind != 2
            || self.complexes.linked(b.particle)
            || self
                .partner(Endpoint {
                    particle: a.particle,
                    site: a.site ^ 1,
                })
                .is_none_or(|p| self.particles[self.slot(p.particle)].kind != 0)
        {
            return None;
        }
        let old = [a, b].map(|e| {
            let t = &self.model.templates[self.particles[self.slot(e.particle)].kind];
            t.d[0]
                + rotational_diffusion(
                    distance(t.sites[e.site].offset, [0.; 3]),
                    t.dr[2],
                    self.model.dt,
                    t.numerics.flat(t.d[2], false, false),
                )
        });
        Some(old[0] + old[1])
    }

    pub(crate) fn before_plane_capture(&self, key: Key, d: f64) -> bool {
        self.prior_plane_mobility(key)
            .is_some_and(|old| (old / d - 1.).abs() < 1e-10)
    }

    // A surviving contact evaluated before attachment used the bulk
    // intrinsic rate, without the mixed-dimensional factor of two.
    pub(crate) fn history_kernel(
        &self,
        product: &Product,
        key: Key,
        d: f64,
        on: f64,
    ) -> Result<crate::pair::Kernel> {
        if self.before_plane_capture(key, d) {
            Ok(crate::pair::Kernel::Bulk(PairKernel3D::new(
                d,
                self.model.dt,
                product.radius,
                on,
            )?))
        } else {
            self.site_kernel(product, key, d, on)
        }
    }

    // Enumerate the rigid groups that could have carried a free end
    // before this update. A chain can join at both ends in one step.
    // Walk from the free end and undo bonds in reverse sampling order.
    // Each cut shortens at least one path, so two ends of a newly joined
    // chain can retain a diffusive encounter until the next update.
    pub(crate) fn prior_join_kernels(&self, key: Key) -> impl Iterator<Item = (f64, f64)> {
        self.model
            .assembly
            .as_ref()
            .and_then(|rule| rule.lookup(self, key))
            .and_then(|product| self.join_candidates(product, key))
            .into_iter()
            .flatten()
            .filter(|&(_, on)| on > 0.)
    }

    /// The writer's probability distinguishes the last conversion from
    /// an encounter with the current substrate. Both can have the same
    /// free endpoints, diffusion, distance and accumulated weight.
    pub(crate) fn plane_step_event(
        &self,
        rule: &Assembly,
        current: &Product,
        key: Key,
        d: f64,
        [r, w, probability]: [f64; 3],
    ) -> Option<Encounter> {
        current
            .contact_change
            .filter(|_| self.model.state_plane())?;
        let plane = &self.model.templates[0];
        let side = usize::from(current.kinds[0] != 0);
        let point = current.order(self, key)[side];
        let origin = plane.initial_plane_state(point.particle.0).ok()?;
        rule.plane_paths(plane)
            .ok()?
            .predecessors(origin, current.states[side]?, self.iteration)
            .into_iter()
            .flatten()
            .find_map(|from| {
                let prior = rule.plane_step_from(current, Some(from))?;
                let kernel = self.history_kernel(prior, key, d, prior.base_rate()).ok()?;
                let event = kernel.weighted(r, w).ok()?;
                ((event.probability() - probability).abs() <= 1e-10).then_some(event)
            })
    }

    pub(crate) fn history_on(&self, product: &Product, key: Key, d: f64) -> Result<Option<f64>> {
        // A competing join can have changed both mobility and auxiliary
        // occupancy. Use the product from the step that computed the contact.
        if product.conditional()
            && self.model.spatial_bulk_assembly()
            && (self.encounter_mobility(key)? / d - 1.).abs() >= 1e-10
        {
            if let Some((_, on)) = self
                .join_candidates(product, key)
                .into_iter()
                .flatten()
                .find(|(old, _)| (old / d - 1.).abs() < 1e-10)
            {
                // A zero belongs to the condition that actually produced
                // this encounter. The occupied alternative may still bind.
                return Ok((on > 0.).then_some(on));
            }
        }
        Ok(product.rate(self, key).map(|r| r.on).filter(|&on| on > 0.))
    }

    pub(crate) fn check_rigid_channel(&self, source: u64, key: Key, d: f64) -> Result<()> {
        self.retained_rigid_channel(source, key, d)?
            .then_some(())
            .ok_or_else(|| "disabled rigid history channel".into())
    }

    pub(crate) fn retained_rigid_channel(&self, source: u64, key: Key, d: f64) -> Result<bool> {
        for stage in std::iter::successors(Some(self.model), |m| m.before_add.as_deref())
            .take_while(|m| m.fingerprint != source)
        {
            let current = stage
                .assembly
                .as_ref()
                .and_then(|a| a.lookup(self, key))
                .ok_or("missing rigid history product")?;
            if self.history_on(current, key, d)?.is_none() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(crate) fn join_candidates(&self, product: &Product, key: Key) -> Option<Vec<(f64, f64)>> {
        // Even an unconditional contact can survive a change of mobility
        // after another product formed at a different site (#172).
        // Adding turnover does not change the mobility of a pre-existing
        // encounter. Reconstruct it from the surviving linked members.
        if !self.model.spatial_bulk_assembly() || key.iter().any(|&e| self.partner(e).is_some()) {
            return None;
        }
        let graph = &self.complexes;
        if !key.iter().any(|e| graph.linked(e.particle)) {
            return None;
        }
        if self.model.variable_site_count() {
            return self.prior_group_kernels(product, key);
        }
        let owners = key.map(|e| graph.owner(e.particle));
        let path = |mut tip: Endpoint| {
            let mut members = vec![self.slot(tip.particle)];
            while let Some(next) = self.partner(Endpoint {
                particle: tip.particle,
                site: tip.site ^ 1,
            }) {
                members.push(self.slot(next.particle));
                tip = next;
            }
            members
        };
        let mut paths = key.map(path);
        let mut candidates = vec![];
        for &(a, b) in graph.dynamic_bonds.iter().rev() {
            if !owners.contains(&graph.owner(a.particle)) {
                continue;
            }
            let mut changed = false;
            for members in &mut paths {
                if let Some(i) = members.windows(2).position(|w| {
                    let ids = (self.particles[w[0]].id, self.particles[w[1]].id);
                    ids == (a.particle, b.particle) || ids == (b.particle, a.particle)
                }) {
                    members.truncate(i + 1);
                    changed = true;
                }
            }
            if changed {
                let mut d = 0.;
                for (members, end) in paths.iter().zip(key) {
                    let mut slots = members.clone();
                    slots.sort_unstable();
                    let m = self.mobility(&slots).ok()?;
                    d += m.diffuse(distance(m.center, self.position(end)), self.model.dt);
                }
                // A two-site tip had its auxiliary site bound exactly
                // when the old path contained another particle.
                let occupied =
                    std::array::from_fn(|i| u64::from(paths[i].len() > 1) << (key[i].site ^ 1));
                if let Some(on) = product.prior_bulk_on(self, key, occupied) {
                    candidates.push((d, on));
                }
            }
        }
        Some(candidates)
    }

    // With more than two sites the same component may have branches or
    // parallel links. Keep the actual occupied site indices on each end.
    fn prior_group_kernels(&self, product: &Product, key: Key) -> Option<Vec<(f64, f64)>> {
        let graph = &self.complexes;
        let owners = key.map(|e| graph.owner(e.particle));
        let edges: Vec<_> = graph
            .dynamic_bonds
            .iter()
            .copied()
            .filter(|(a, _)| owners.contains(&graph.owner(a.particle)))
            .collect();
        let mut links = BTreeMap::<ParticleId, BTreeMap<usize, ParticleId>>::new();
        for &(a, b) in &edges {
            links
                .entry(a.particle)
                .or_default()
                .insert(a.site, b.particle);
            links
                .entry(b.particle)
                .or_default()
                .insert(b.site, a.particle);
        }
        let mut candidates = vec![];
        let mut groups = key.map(|e| BTreeSet::from_iter(self.members(self.slot(e.particle))));
        for (a, b) in edges.into_iter().rev() {
            links.get_mut(&a.particle)?.remove(&a.site)?;
            links.get_mut(&b.particle)?.remove(&b.site)?;
            if !groups.iter().any(|g| g.contains(&self.slot(a.particle))) {
                continue;
            }
            for (group, end) in groups.iter_mut().zip(key) {
                if !group.contains(&self.slot(a.particle)) {
                    continue;
                }
                group.clear();
                let mut pending = vec![end.particle];
                while let Some(id) = pending.pop() {
                    if group.insert(self.slot(id)) {
                        if let Some(sites) = links.get(&id) {
                            pending.extend(sites.values().copied());
                        }
                    }
                }
            }
            // A closure within one group was never a diffusive encounter.
            if groups[0].contains(&self.slot(key[1].particle)) {
                continue;
            }
            let occupied = key.map(|e| {
                links.get(&e.particle).map_or(0, |sites| {
                    sites.keys().fold(0u64, |mask, site| mask | 1 << site)
                })
            });
            if let Some(on) = product.prior_bulk_on(self, key, occupied) {
                let mut d = 0.;
                for (group, end) in groups.iter().zip(key) {
                    let slots: Vec<_> = group.iter().copied().collect();
                    let m = self.mobility(&slots).ok()?;
                    d += m.diffuse(distance(m.center, self.position(end)), self.model.dt);
                }
                candidates.push((d, on));
            }
        }
        Some(candidates)
    }

    pub(crate) fn before_join(&self, key: Key, d: f64) -> bool {
        self.prior_join_kernels(key)
            .any(|(old, _)| (old / d - 1.).abs() < 1e-10)
    }

    fn before_capture(&self, key: Key, d: f64) -> bool {
        self.before_plane_capture(key, d) || self.before_join(key, d)
    }

    pub(crate) fn position(&self, e: Endpoint) -> Vec3 {
        let p = &self.particles[self.slot(e.particle)];
        std::array::from_fn(|k| p.center[k] + p.offsets[e.site][k])
    }
}

impl Simulation<'_> {
    // During initialization enforce only reactive site separation. The
    // center exclusion specified by overlapSepLimit applies to a join.
    pub(crate) fn place_sites(&mut self, rule: &Assembly, supplied: &[usize]) -> Result<()> {
        let mut fixed = vec![false; self.population()];
        for &i in supplied {
            fixed[i] = true
        }
        // The serial generator tests every destination site of a
        // reactive type, even when the two site names cannot bind.
        // A restart already owns its carrier. The fresh coordinate
        // generator can resample it when a supplied rod is attached.
        // At a rod addition only the new particles may be relocated.
        let serial_rods = self.model.rod_assembly()
            && self.sites.carrier.is_some()
            && self.model.last_rod_parent().is_none();
        let random_sites = supplied.is_empty()
            && (self.model.fixed_two_site_box()
                || (self.model.reservoir().is_some() && self.model.surface_network()));
        if (self.model.optimized && self.model.spatial_bulk_assembly())
            || (self.model.serial_neighbors && (serial_rods || random_sites))
        {
            self.place_serial_sites(rule, supplied)?;
        }
        if self.model.multi_anchor() {
            self.sites.anchor_sites.resize(self.population(), vec![]);
        }
        if self.model.lipid_network() {
            self.sites.free_lipids = rule.initial_lipids(self.model);
            self.sites.lipid_products = vec![None; self.population()];
        }
        self.sites.sizes.resize(self.model.event_bins(), 0);
        self.sites.order = self
            .particles
            .iter()
            .map(|p| (0..p.offsets.len()).collect())
            .collect();
        self.sites.transitions =
            crate::transitions::Transitions::new(self.model, self.population());
        self.separate_sites(rule, &fixed, 0)
    }

    pub(crate) fn separate_sites(
        &mut self,
        rule: &Assembly,
        fixed: &[bool],
        old: usize,
    ) -> Result<()> {
        for _ in 0..50 {
            let mut moved = false;
            for c in self.assembly_contacts(rule.radius)? {
                if self.slot(c.a.particle) < old && self.slot(c.b.particle) < old {
                    continue;
                }
                let Some(product) = rule.lookup(self, [c.a, c.b]) else {
                    continue;
                };
                if distance(self.position(c.a), self.position(c.b)) >= product.radius {
                    continue;
                }
                let (i, j) = (self.slot(c.a.particle), self.slot(c.b.particle));
                let idx = if fixed[j] { i } else { j };
                if fixed[idx] {
                    return Err("overlapping free sites in supplied coordinates".into());
                }
                let mut replacement = crate::simulation::Particle::place(
                    self.particles[idx].id,
                    self.particles[idx].kind,
                    self.model,
                    &mut self.rng,
                )?;
                replacement.states.clone_from(&self.particles[idx].states);
                self.particles[idx] = replacement;
                moved = true;
            }
            if !moved {
                return Ok(());
            }
        }
        Err("failed to place non-overlapping sites".into())
    }

    fn release_sites(
        &mut self,
        rule: &Assembly,
        frozen: &mut [bool],
    ) -> Result<BTreeSet<ParticleId>> {
        let mut dissociated = BTreeSet::new();
        let mut groups = vec![vec![]; rule.products.len()];
        for &(a, b) in &self.complexes.dynamic_bonds {
            groups[rule.index(self, [a, b]).ok_or("unknown bound product")?].push((a, b));
        }
        for (product, edges) in rule.products.iter().zip(groups) {
            self.release_product(product, &edges, frozen, &mut dissociated)?;
        }
        Ok(dissociated)
    }
    fn release_product(
        &mut self,
        rule: &Product,
        edges: &[(Endpoint, Endpoint)],
        frozen: &mut [bool],
        dissociated: &mut BTreeSet<ParticleId>,
    ) -> Result<()> {
        if edges.is_empty() {
            return Ok(());
        }
        let mut n = self.rng.binomial(edges.len(), rule.release);
        let mut selected = vec![false; edges.len()];
        let chains = self.model.two_site_box();
        let acceptance = if n > 0 && self.model.optimized {
            rule.loop_acceptance(self.model.dt)
        } else {
            rule.correction
        };
        while n > 0 {
            let idx = (self.rng.uniform() * edges.len() as f64) as usize;
            if selected[idx] {
                continue;
            }
            n -= 1;
            let (a, b) = edges[idx];
            // A distinct bond sharing a released molecule consumes
            // the event. Sampling an already removed bond retries.
            if chains && (dissociated.contains(&a.particle) || dissociated.contains(&b.particle)) {
                continue;
            }
            let new = Complexes::build(
                self.model,
                &self.particles,
                self.complexes
                    .dynamic_bonds
                    .iter()
                    .copied()
                    .filter(|e| *e != (a, b)),
            )?;
            let cycle = new.owner(a.particle) == new.owner(b.particle);
            if cycle && self.rng.uniform() > acceptance {
                // The serial release pool removes only accepted bonds.
                selected[idx] = !chains;
                continue;
            }
            selected[idx] = true;
            let old = self.members(self.slot(a.particle));
            if self.model.bulk_population() && old.len() == 2 && !cycle {
                self.sites
                    .released
                    .insert([a.particle, b.particle], [a.site, b.site]);
            }
            self.sites.opened.remove(&[a, b]);
            if cycle && self.model.multi_anchor() {
                // An old v15 ring has no closure timestamp. Only carry over
                // bonds which actually need the unprojected geometry.
                let rules = self.model.assembly.as_ref().unwrap();
                let mut unprojected = Vec::new();
                for (x, y) in self.links() {
                    if (x, y) == (a, b)
                        || self.complexes.owner(x.particle) != self.complexes.owner(a.particle)
                        || !self.in_cycle(x, y)
                    {
                        continue;
                    }
                    let p = rules.lookup(self, [x, y]).ok_or("invalid ring edge")?;
                    if !self.projected_bond(p, x, y) {
                        unprojected.push([x, y]);
                    }
                }
                self.sites.opened.extend(unprojected);
            }
            self.complexes = new;
            dissociated.extend([a.particle, b.particle]);
            let ordered = rule.order(self, [a, b]);
            for end in ordered {
                if self
                    .model
                    .ordered_body_sink(self.particles[self.slot(end.particle)].kind)
                    && !self.complexes.linked(end.particle)
                {
                    self.sites.monomers.push(end.particle);
                }
            }
            self.log_change(Action::Break, ordered);
            if let Some(change) = &rule.switch_on_release {
                if self.rng.uniform() < change.chance {
                    let end = ordered[change.side];
                    let slot = self.slot(end.particle);
                    self.particles[slot].states[end.site] = change.target;
                    if let Some(label) = &change.observable {
                        crate::simulation::population::apply_delta(
                            &mut self.sites.switches,
                            label,
                            1,
                        )?;
                    }
                }
            }
            for e in [a, b] {
                let i = self.slot(e.particle);
                let order = &mut self.sites.order[i];
                let rank = order[e.site];
                for r in order.iter_mut() {
                    if *r > rank {
                        *r -= 1;
                    }
                }
                order[e.site] = order.len() - 1;
            }
            for i in old {
                frozen[i] = true;
            }
            if !cycle {
                let [p, q] = rule.order(self, [a, b]);
                let i = self.slot(p.particle);
                let dx = if self.position(p)[0] > self.position(q)[0] {
                    1e-9
                } else {
                    -1e-9
                };
                let members = self.members(i);
                self.record_change(&members, &self.members(self.slot(q.particle)), false)?;
                self.shift_after_split(&members, dx);
            }
        }
        Ok(())
    }

    // break_interaction translates the first daughter by 1e-9 nm.
    // Check the entire proposed component before moving any member.
    fn shift_after_split(&mut self, members: &[usize], dx: f64) {
        // The serial reference nudges the first soluble daughter on
        // release. Keep the default spherical kernel and anchors unchanged.
        let sphere = self.model.sphere_radius();
        if sphere.is_some() && !(self.model.serial_neighbors && self.model.spatial_bulk_assembly())
        {
            return;
        }
        for &k in members {
            let p = &self.particles[k];
            let mut center = p.center;
            center[0] += dx;
            if let Some(radius) = sphere {
                if !crate::sphere::inside_at(center, &p.offsets, radius) {
                    return;
                }
                continue;
            }
            let half = self.model.size[0] / 2.;
            if center[0].abs() > half || p.offsets.iter().any(|v| (center[0] + v[0]).abs() > half) {
                return;
            }
            if let Some(c) = &self.model.compartment {
                // Exterior sites may straddle the wall. A newly bound
                // interior body must fit entirely inside, as at association.
                let fits = if !c.interior(p.kind) {
                    c.accepts(p.kind, center)
                } else {
                    crate::sphere::inside_at(center, &p.offsets, c.radius)
                };
                if !fits {
                    return;
                }
            }
        }
        for &k in members {
            self.particles[k].center[0] += dx;
        }
    }

    pub(crate) fn assembly_cell_width(&self, rule: &Assembly) -> f64 {
        if rule.products.is_empty() {
            // Transmission records are separate from forward site rules.
            return if self.model.rules.changes.is_empty() {
                40.
            } else {
                0.
            };
        }
        let dt = self.model.dt;
        rule.products
            .iter()
            .map(|p| {
                let mut relative = 0.;
                let mut reach = 0.;
                for i in 0..2 {
                    // The optimized grid uses the mean translational D of
                    // each endpoint and the in-plane lever of a lipid.
                    // Capture and release kernels keep their own mobility.
                    if self.model.optimized && rule.local {
                        let t = &self.model.templates[p.kinds[i]];
                        let planar = t.implicit || t.planar;
                        let mut arm = t.sites[p.sites[i]].offset;
                        if planar {
                            arm[2] = 0.;
                        }
                        let length = distance(arm, [0.; 3]);
                        relative += t.d.iter().sum::<f64>() / 3.
                            + rotational_diffusion(length, t.dr[2], dt, planar);
                        reach += length;
                        continue;
                    }
                    // Historical localized rods use the soluble partner
                    // as the reference for both endpoints.
                    let kind = if rule.local && !self.model.surface_network() {
                        usize::from(rule.reservoir.is_some())
                    } else {
                        p.kinds[i]
                    };
                    let t = &self.model.templates[kind];
                    let single = Mobility {
                        planar: false,
                        flat_rotation: t.numerics.flat(t.d[2], false, false),
                        center: [0.; 3],
                        d: t.d[0],
                        dr: t.dr[0],
                    };
                    let length = distance(t.sites[p.sites[i]].offset, [0.; 3]);
                    relative += single.diffuse(length, dt);
                    reach += length;
                }
                p.radius + 3. * (6. * relative * dt).sqrt() + reach
            })
            .fold(0., f64::max)
    }

    // Use the same metric both when listing a closure and when committing
    // it. The optimized spherical surface measures the mean-radius arc.
    fn loop_distance(&self, [a, b]: Key, planar: bool) -> f64 {
        let [x, y] = [a, b].map(|e| self.position(e));
        if planar && self.model.sphere_radius().is_none() {
            (x[0] - y[0]).hypot(x[1] - y[1])
        } else if planar && self.model.optimized {
            crate::sphere::encounter_arc(x, y)
        } else {
            distance(x, y)
        }
    }

    #[cfg(test)]
    fn site_candidates(&self, rule: &Assembly) -> Result<Vec<Candidates>> {
        self.find_candidates(rule, &mut CandidateRows::default(), Self::assembly_contacts)
    }
    fn find_candidates(
        &self,
        rule: &Assembly,
        rows: &mut CandidateRows,
        search: impl FnOnce(&Self, f64) -> Result<Vec<crate::Contact>>,
    ) -> Result<Vec<Candidates>> {
        let mut lists = rows.prepare(self.population());
        if rule.products.is_empty() {
            // Each unbound monomer still visits its transmission channel.
            return Ok(lists);
        }
        let dt = self.model.dt;
        let mut mobilities = Vec::with_capacity(self.population());
        let mut start = Vec::with_capacity(self.population());
        let mut speeds = Vec::with_capacity(self.particles.iter().map(|p| p.offsets.len()).sum());
        let mut maximum = 0f64;
        let mut monomers = crate::rigid::Monomers::new(self.model);
        let no_carrier = self.model.reservoir().is_none();
        for (i, p) in self.particles.iter().enumerate() {
            // Groups are in ID order. A singleton has no stored group.
            let group = self.member_slice(&i);
            // An unanchored monomer has no virtual contribution to drag,
            // even in a model with a reservoir.
            let m = if group.len() == 1 && (no_carrier || self.anchors(group) == 0) {
                self.body_mobility(group, monomers.body(p)?)
            } else if i == group[0] {
                self.mobility(group)?
            } else {
                mobilities[group[0]]
            };
            mobilities.push(m);
            start.push(speeds.len());
            let diffuse = m.site_diffusion(dt);
            for offset in &p.offsets {
                let pos = std::array::from_fn(|k| p.center[k] + offset[k]);
                let speed = diffuse(pos);
                maximum = maximum.max(speed);
                speeds.push(speed);
            }
        }
        if maximum == 0. {
            return Ok(lists);
        }
        let mut cutoff = rule.radius + 3. * (12. * maximum * dt).sqrt();
        if rule.local {
            cutoff = cutoff.max(rule.radius + 7. * (2. * maximum * dt).sqrt());
        }
        let cutoff = cutoff.max(rule.loop_cutoff);
        let mut contacts = search(self, cutoff)?;
        if self.model.explicit_network() {
            // Two anchored sites can be inside the planar encounter disk
            // while outside the 3D search ball (#53). Include only missing
            // pairs and preserve physical distances for exclusion checks.
            let (prefix, bound) = self.model.assembly_filter()?;
            let projected = self.assembly_points(bound).filter_map(|mut p| {
                if !mobilities[self.slot(p.key.particle)].planar {
                    return None;
                }
                p.position[2] = 0.;
                Some(p)
            });
            let extra = crate::spatial::collect_region(
                projected,
                cutoff,
                prefix,
                None,
                self.model.workers.as_deref(),
                |pair| self.accept_assembly_pair(pair, bound),
            )?;
            for mut pair in extra {
                pair.distance = distance(self.position(pair.a), self.position(pair.b));
                if pair.distance > cutoff {
                    contacts.push(pair);
                }
            }
        }
        let cell = self.assembly_cell_width(rule);
        let visits = rule
            .reservoir
            .as_ref()
            .map(|_| crate::serial_order::visit_order(&self.particles, self.model.size, cell));
        crate::serial_order::order_sites(
            &mut contacts,
            &self.particles,
            self.model.size,
            cell,
            &self.sites.order,
            self.model.serial_neighbors,
        );
        // Each molecule pair is scanned for free sites first, then once
        // from each occupied end. Keep the order between molecule pairs.
        let occupied = |c: &crate::Contact| {
            [c.a, c.b]
                .into_iter()
                .filter(|&e| self.partner(e).is_some())
                .count()
        };
        if rule.products.iter().any(|p| p.exclude_bound) {
            for group in contacts
                .chunk_by_mut(|x, y| x.a.particle == y.a.particle && x.b.particle == y.b.particle)
            {
                group.sort_by_key(|c| occupied(c) > 0);
            }
        }
        for c in contacts {
            let Some(rule) = rule.lookup(self, [c.a, c.b]) else {
                continue;
            };
            let (i, j) = (self.slot(c.a.particle), self.slot(c.b.particle));
            if rule.exclude_bound {
                let count = occupied(&c);
                if count > 0 {
                    let d = speeds[start[i] + c.a.site] + speeds[start[j] + c.b.site];
                    if c.distance < rule.radius + 3. * (6. * d * dt).sqrt() {
                        for _ in 0..count {
                            let exclusion = Visit::Exclusion([c.a, c.b]);
                            lists[i].pairs.push(exclusion);
                            lists[j].pairs.push(exclusion);
                        }
                    }
                    continue;
                }
            }
            let Some(rate) = rule.rate(self, [c.a, c.b]) else {
                continue;
            };
            let same = self.complexes.owner(c.a.particle) == self.complexes.owner(c.b.particle);
            // Serial candidates exclude a second link between direct
            // partners. Longer cycles within the same component remain eligible.
            if same
                && (self.model.surface_network()
                    || self.model.bulk_population()
                    || self.model.serial_neighbors)
                && (rate.on == 0. || self.complexes.directly_linked(c.a.particle, c.b.particle))
            {
                continue;
            }
            let d = if same {
                0.
            } else {
                mobilities[i].relative(
                    mobilities[j],
                    speeds[start[i] + c.a.site],
                    speeds[start[j] + c.b.site],
                )
            };
            let planar = mobilities[i].planar && mobilities[j].planar;
            let limit = if same {
                rule.loop_cutoff
            } else if planar {
                rule.radius + 7. * (d * dt).sqrt()
            } else {
                rule.radius + 3. * (6. * d * dt).sqrt()
            };
            let r = if same {
                self.loop_distance([c.a, c.b], planar)
            } else if planar && self.model.sphere_radius().is_none() {
                let [x, y] = [c.a, c.b].map(|e| self.position(e));
                (x[0] - y[0]).hypot(x[1] - y[1])
            } else if planar && self.model.serial_neighbors {
                crate::sphere::encounter_arc(self.position(c.a), self.position(c.b))
            } else {
                c.distance
            };
            if r < limit {
                let entry = Visit::Reaction([c.a, c.b], r, d);
                lists[i].pairs.push(entry);
                lists[j].pairs.push(entry);
                if let Some(order) = &visits {
                    let later = if order[i] < order[j] { j } else { i };
                    lists[later].surface_at += 1;
                }
            }
        }
        Ok(lists)
    }

    // The serial freelist removes a site by moving the last free site into
    // its slot. Ranks also cover bound sites for checkpointing, so skip
    // older bonds when finding that last slot. Release appends as before.
    fn remove_free_sites(&mut self, key: Key) {
        for end in key {
            let i = self.slot(end.particle);
            let order = &self.sites.order[i];
            if order.len() <= 2 {
                // At most one free site remains, so its rank is immaterial.
                continue;
            }
            let last = (0..order.len())
                .filter(|&site| {
                    site == end.site || self.partner(Endpoint { site, ..end }).is_none()
                })
                .max_by_key(|&site| order[site])
                .expect("the newly bound site was free");
            self.sites.order[i].swap(last, end.site);
        }
    }

    // The serial box checks the first complex against every interface
    // at 1 nm, then the second against free, reactive partners at sigma.
    // An implicit carrier occupies the first slot during planar capture.
    pub(crate) fn external_overlap(
        &self,
        rule: &Assembly,
        i: usize,
        j: usize,
        first: bool,
    ) -> bool {
        let p = &self.particles[i];
        let q = &self.particles[j];
        let separation = distance(p.center, q.center);
        if separation < rule.separation {
            return true;
        }
        let t = &self.model.templates;
        if separation >= t[p.kind].serial_radius() + t[q.kind].serial_radius() {
            return false;
        }
        (0..p.offsets.len()).any(|s| {
            let x = Endpoint {
                particle: p.id,
                site: s,
            };
            (0..q.offsets.len()).any(|u| {
                let y = Endpoint {
                    particle: q.id,
                    site: u,
                };
                if first {
                    return distance(self.position(x), self.position(y)) < 1.;
                }
                self.partner(x).is_none()
                    && self.partner(y).is_none()
                    && rule.lookup(self, [y, x]).is_some_and(|r| {
                        r.rate(self, [y, x]).is_some()
                            && distance(self.position(x), self.position(y)) < r.radius
                    })
            })
        })
    }

    fn apply_contact_change(
        &mut self,
        ordered: Key,
        change: crate::site_rules::ContactChange,
        label: Option<&str>,
    ) -> Result<()> {
        let end = ordered[change.side];
        let slot = self.slot(end.particle);
        if !self.model.state_plane() || self.model.tracks_plane_conversions() {
            if let Some(label) = label {
                crate::simulation::population::apply_delta(
                    &mut self.sites.switches,
                    label,
                    if change.reverse { -1 } else { 1 },
                )?;
            }
        }
        self.particles[slot].states[end.site] = change.target;
        Ok(())
    }

    fn bind_sites(&mut self, rule: &Assembly, key: Key, frozen: &mut [bool]) -> Result<()> {
        let product = rule.lookup(self, key).ok_or("unknown association")?;
        let [a, b] = product.order(self, key);
        let (i, j) = (self.slot(a.particle), self.slot(b.particle));
        let left = self.members(i);
        if self.complexes.owner(a.particle) == self.complexes.owner(b.particle) {
            if let Some(change) = product.contact_change {
                self.apply_contact_change([a, b], change, product.observable.as_deref())?;
                for k in left {
                    frozen[k] = true;
                }
                return Ok(());
            }
            // A different visit can join these groups after the search.
            // Diffusive reach alone cannot justify a bond made in place.
            let r = self.loop_distance([a, b], self.anchors(&left) > 0);
            if !r.is_finite() || r >= product.loop_cutoff {
                return Ok(());
            }
            self.complexes = Complexes::build(
                self.model,
                &self.particles,
                self.complexes.dynamic_bonds.iter().copied().chain([(a, b)]),
            )?;
            // Once the alternative path exists again, the ordinary cycle
            // test supplies the geometry exception without v23 metadata.
            if !self.sites.opened.is_empty() {
                self.sites.opened = self
                    .sites
                    .opened
                    .iter()
                    .copied()
                    .filter(|&[x, y]| !self.in_cycle(x, y))
                    .collect();
            }
            self.remove_free_sites(key);
            self.log_change(Action::Bond, [a, b]);
            for i in left {
                frozen[i] = true;
            }
            return Ok(());
        }
        let right = self.members(j);
        let mut trial = self.clone();
        // Pose failures leave every member in its pre-association frame.
        if trial
            .project_link([a, b], product.radius, product.angles)
            .is_err()
        {
            self.sites.rejected[2] += 1;
            return Ok(());
        }
        if self.model.surface_network()
            && self.model.reservoir().is_some()
            && left
                .iter()
                .chain(&right)
                .any(|&i| trial.sites.attached[i] && !trial.valid_anchor(i))
        {
            self.sites.rejected[2] += 1;
            return Ok(());
        }
        let body = self.complexes.owner(a.particle);
        let other = self.complexes.owner(b.particle);
        // The reference checks external sites only inside the sum
        // of the two template radii. It tests the first group's sites
        // against a fixed 1 nm threshold and the second group's free
        // reactive sites against the binding radius. Use pre-join
        // occupancy and the proposed coordinates for both tests.
        let radii =
            (self.model.spatial_bulk_assembly() || self.model.compartment.is_some()).then(|| {
                self.model
                    .templates
                    .iter()
                    .map(|t| t.serial_radius())
                    .collect::<Vec<_>>()
            });
        for (side, group) in [&left, &right].into_iter().enumerate() {
            let m = self.mobility(group)?;
            let radius = self.component_radius(group, m.center);
            let limit =
                rule.max_move * (6. * self.model.dt * m.diffuse(radius, self.model.dt)).sqrt();
            for &idx in group {
                let p = &trial.particles[idx];
                if distance(self.particles[idx].center, p.center) > limit + 1e-12 {
                    // Classify both partners before the proposed join. A virtual
                    // surface bond constrains motion just like an explicit one.
                    let dimension = self.surface_count(key);
                    self.sites.rejected[3 + dimension] += 1;
                    return Ok(());
                }
                if !self.model.templates[p.kind].check_overlap {
                    continue;
                }
                for (q_index, q) in trial.particles.iter().enumerate() {
                    if !self.model.templates[q.kind].check_overlap {
                        continue;
                    }
                    let owner = self.complexes.owner(q.id);
                    if owner == self.complexes.owner(p.id) {
                        continue;
                    }
                    let partner = owner == body || owner == other;
                    let separation = distance(p.center, q.center);
                    let overlap = !partner
                        && radii
                            .as_ref()
                            .is_some_and(|r| separation < r[p.kind] + r[q.kind])
                        && (0..p.offsets.len()).any(|s| {
                            (0..q.offsets.len()).any(|t| {
                                let x = Endpoint {
                                    particle: p.id,
                                    site: s,
                                };
                                let y = Endpoint {
                                    particle: q.id,
                                    site: t,
                                };
                                if side == 0 {
                                    distance(trial.position(x), trial.position(y)) < 1.
                                } else {
                                    self.partner(x).is_none()
                                        && self.partner(y).is_none()
                                        && rule.lookup(self, [x, y]).is_some_and(|other| {
                                            other.rate(self, [x, y]).is_some()
                                                && distance(trial.position(x), trial.position(y))
                                                    < other.radius
                                        })
                                }
                            })
                        });
                    if separation < rule.separation
                        || overlap
                        || (!partner
                            && (self.model.multi_anchor() || self.model.explicit_network())
                            && self.model.serial_neighbors
                            && trial.external_overlap(rule, idx, q_index, side == 0))
                    {
                        self.sites.rejected[usize::from(!partner)] += 1;
                        return Ok(());
                    }
                }
            }
        }
        // The interior wall acts on the merged component only after the
        // unmerged proposals have passed the motion and overlap checks.
        if let Some(c) = self
            .model
            .compartment
            .as_ref()
            .filter(|c| c.interior(trial.particles[i].kind))
        {
            let slots = || left.iter().chain(&right).copied();
            if slots().any(|k| !crate::sphere::inside(&trial.particles[k], c.radius)) {
                let mut merged: Vec<_> = slots().map(|k| trial.particles[k].clone()).collect();
                if crate::sphere::reflect_group(&mut merged, [0.; 3], c.radius).is_err() {
                    self.sites.rejected[2] += 1;
                    return Ok(());
                }
                for (k, p) in slots().zip(merged) {
                    trial.particles[k] = p;
                }
            }
        }
        if let Some(change) = product.contact_change {
            // Only the encounter pose survives. The two bodies remain in
            // their original components and no association is counted.
            trial.complexes = self.complexes.clone();
            trial.apply_contact_change([a, b], change, product.observable.as_deref())?;
            for &slot in left.iter().chain(&right) {
                frozen[slot] = true;
            }
            *self = trial;
            return Ok(());
        }
        let mut size = left.len().min(right.len());
        if left.len() == 1 && right.len() == 1 {
            size = 0
        } else if size >= 10 {
            size = (9 + size / 10).min(19)
        }
        trial.record_change(&left, &right, true)?;
        trial.remove_free_sites(key);
        trial.log_change(Action::Bond, [a, b]);
        trial.sites.sizes[self.surface_count(key) * self.model.event_stride() + size] += 1;
        trial.associations.total = trial
            .associations
            .total
            .checked_add(1)
            .ok_or("association counter overflow")?;
        for i in left.into_iter().chain(right) {
            frozen[i] = true;
        }
        *self = trial;
        Ok(())
    }

    pub(crate) fn step_sites(
        &mut self,
        rule: &Assembly,
        search: impl FnOnce(&Self, f64) -> Result<Vec<crate::Contact>>,
    ) -> Result<()> {
        if self.model.changing_assembly() {
            let mut next = self.clone();
            next.remove_bodies()?;
            let existing = next.population();
            // Keep the established placement stream for surface anchors
            // and legacy wide assemblies, including v15 and v23 replay.
            if self.model.rules.body_births.is_empty() {
                next.create_bodies(rule)?;
            }
            next.propagate_sites(
                rule,
                existing,
                search,
                !self.model.rules.body_births.is_empty(),
            )?;
            next.sites.monomers.retain(|&id| !next.complexes.linked(id));
            if self.model.rules.body_sinks.len() > 1 {
                // Serial restarts store one list per template. Keep the
                // same relative sampling order inside each list.
                let mut pools = std::mem::take(&mut next.sites.monomers);
                pools.sort_by_key(|&id| next.particles[next.slot(id)].kind);
                next.sites.monomers = pools;
            }
            *self = next;
            return Ok(());
        }
        self.propagate_sites(rule, self.population(), search, false)
    }

    // Spatial owners have already sampled the global source count, placed
    // those bodies and removed eligible free members. A replay must use
    // exactly the same births, even when two candidate regions merge.
    pub(crate) fn step_with_placed_bodies(&mut self, first_new: u64) -> Result<()> {
        let existing = self.particles.partition_point(|p| p.id.0 < first_new);
        let rule = self.model.assembly.as_ref().unwrap();
        self.propagate_sites(rule, existing, Self::assembly_candidates, false)
    }

    // Post-release source placement sees sites exposed by this step's releases.
    // The provisional simulation is discarded after testing the new sites.
    pub(crate) fn preview_body_releases(&mut self) -> Result<()> {
        let rule = self.model.assembly.as_ref().unwrap();
        self.iteration += 1;
        self.sites.released.clear();
        self.release_sites(rule, &mut vec![false; self.population()])?;
        Ok(())
    }

    fn propagate_sites(
        &mut self,
        rule: &Assembly,
        existing: usize,
        search: impl FnOnce(&Self, f64) -> Result<Vec<crate::Contact>>,
        create_after_release: bool,
    ) -> Result<()> {
        // The old encounters belong to the read side of this step. Every
        // trial builds a fresh map, and the original keeps its rollback copy.
        let previous = std::mem::take(&mut self.sites.history);
        let current = std::mem::take(&mut self.particles);
        let mut trial = self.clone();
        self.particles = current;
        self.sites.history = previous;
        trial.particles = self.stage_particles();
        trial.iteration += 1;
        let mut frozen = vec![false; self.population()];
        frozen[existing..].fill(true);
        // The serial add traces consume an additional uniform variate
        // before the first propagation of each step, even with no links.
        if self.model.serial_add.is_some() {
            trial.rng.uniform();
        }
        trial.sites.released.clear();
        let dissociated = trial.release_sites(rule, &mut frozen)?;
        // The population pass samples destruction and bond release before
        // zeroth-order creation. Keep births in the fallback pose as well.
        if create_after_release {
            trial.create_bodies(rule)?;
            // A failed motion proposal keeps all newborns, but not the
            // proposed switches on released members. Carry the counts by type.
            let newborns = &trial.particles[existing..];
            for group in newborns.chunk_by(|a, b| a.kind == b.kind) {
                self.count_body_edits(group[0].kind, group.len() as i64)?;
            }
            frozen.resize(trial.population(), true);
            self.next_id = trial.next_id;
            self.particles
                .extend_from_slice(&trial.particles[existing..]);
            self.sites
                .order
                .extend_from_slice(&trial.sites.order[existing..]);
            self.sites.monomers.extend(
                newborns
                    .iter()
                    .filter(|p| self.model.ordered_body_sink(p.kind))
                    .map(|p| p.id),
            );
        }
        let mut visited = vec![false; self.population()];
        let mut switched_monomers = Vec::new();
        // A free interface can switch while a different site is bound.
        // A switch consumes the motion proposal only. The new state can
        // bind immediately. Another member can still move the whole body.
        if !trial.model.rules.changes.is_empty() {
            // New bodies have already taken their placement step (#104).
            for i in 0..existing {
                let p = &mut trial.particles[i];
                let particle = p.id;
                if dissociated.contains(&particle) {
                    continue;
                }
                let complexes = &trial.complexes;
                if let Some(change) = trial.model.selected_change(
                    p.kind,
                    &mut p.states,
                    || trial.rng.uniform(),
                    |site| complexes.partner(Endpoint { particle, site }).is_none(),
                ) {
                    if let Some(label) = &change.observable {
                        crate::simulation::population::apply_delta(
                            &mut trial.sites.switches,
                            label,
                            1,
                        )?;
                    }
                    visited[i] = true;
                    if !complexes.linked(particle) {
                        switched_monomers.push(i);
                    }
                }
            }
        }
        if let Some(plane) = &rule.reservoir {
            trial.release_anchors(plane, &mut frozen)?;
        }
        let mut free = trial.surface_free().unwrap_or(0);
        // The serial rod search computes all capture probabilities after
        // release, before any attachment is selected. Reserve a site only
        // on acceptance and stop at the true capacity in both modes.
        let scanned_free =
            (self.model.serial_neighbors && self.model.rod_assembly()).then_some(free);
        let mut lists = trial.find_candidates(rule, &mut self.sites.candidate_rows, search)?;
        // The motion proposal belongs to the entire rigid group. In a
        // fixed bulk assembly only the two reacting particles consume
        // their visits. A third member can bind in the same step (#175).
        let bulk = self.model.fixed_bulk_assembly();
        let blocked = |i: usize, frozen: &[bool]| {
            (bulk || !self.model.rules.changes.is_empty())
                && dissociated.contains(&self.particles[i].id)
                || (!bulk && frozen[i])
        };
        trial.sites.prior_rates = None;
        use crate::pair::{BulkHistory, Kernel};
        let mut bulk_visits = Vec::new();
        // The serial neighbor pass computes every encounter before any
        // selection. A cancelled join may keep weights even for contacts
        // beyond the first selected site. The two visits share one value.
        for (i, contacts) in lists.iter_mut().enumerate() {
            for visit in &mut contacts.pairs {
                let Visit::Reaction(key, r, d) = *visit else {
                    continue;
                };
                if trial.particles[i].id != key[0].particle
                    || d == 0.
                    || blocked(i, &frozen)
                    || blocked(trial.slot(key[1].particle), &frozen)
                {
                    continue;
                }
                let product = rule.lookup(&trial, key).ok_or("unknown reaction sites")?;
                let Some(rate) = product.rate(&trial, key) else {
                    continue;
                };
                if rate.on == 0. {
                    *visit = Visit::Evaluated(key, 0.);
                    continue;
                }
                let k = trial.site_kernel(product, key, d, rate.on)?;
                let previous = self.sites.history.get(&key);
                // The bulk survival probability belongs to the old kernel.
                // Evaluate its density ratio at the new relative mobility.
                if let (Kernel::Bulk(kernel), Some(&(old, ref prev))) = (&k, previous) {
                    let changed_mobility = (old / d - 1.).abs() >= 1e-10;
                    if r < kernel.cutoff()
                        && (self.sites.prior_rates.is_some()
                            || product.contact_change.is_some()
                            || (changed_mobility && (bulk || self.before_capture(key, old))))
                    {
                        let r = r.max(kernel.radius());
                        // Rotating a catalyst can round its lever arm
                        // differently. Do not require the length in the
                        // prior kernel to equal the new length bit-for-bit.
                        let history = if product.contact_change.is_some() {
                            BulkHistory::Catalyst(prev)
                        } else {
                            BulkHistory::Continuing(prev)
                        };
                        bulk_visits.push((*kernel, r, history, (visit, key, d)));
                        continue;
                    }
                }
                let previous = previous.filter(|(old, _)| (old / d - 1.).abs() < 1e-10);
                if let Kernel::Bulk(kernel) = &k {
                    if (0. ..kernel.cutoff()).contains(&r)
                        && previous.is_none_or(|(_, event)| kernel.can_reuse(event))
                    {
                        let history = previous.map_or(BulkHistory::First, |(_, event)| {
                            BulkHistory::Continuing(event)
                        });
                        bulk_visits.push((
                            *kernel,
                            r.max(kernel.radius()),
                            history,
                            (visit, key, d),
                        ));
                        continue;
                    }
                }
                let prior = previous
                    .map(|(_, v)| {
                        // For a planar rate change the old event carries
                        // the measured survival of this very encounter.
                        if product.contact_change.is_some()
                            || (self.sites.prior_rates.is_some()
                                && matches!(k, crate::pair::Kernel::Surface(_)))
                        {
                            Ok(*v)
                        } else {
                            k.previous(*v)
                        }
                    })
                    .transpose()?;
                // A threshold above one guarantees selection if visited.
                // The retention pass below drops certain encounters even
                // if a competing join wins or the pose is rejected.
                let next = match &k {
                    crate::pair::Kernel::Surface(plane)
                        if self.model.multi_anchor() || self.model.explicit_network() =>
                    {
                        plane.selection_encounter(r, prior)
                    }
                    _ => k.encounter(r, prior),
                };
                if let Some(event) = next? {
                    *visit = Visit::Evaluated(key, event.probability());
                    trial.sites.history.insert(key, (d, event));
                }
            }
        }
        trial.sites.history.reserve_bulk(bulk_visits.len());
        PairKernel3D::reweight_contacts(bulk_visits, |(visit, key, d), event| {
            *visit = Visit::Evaluated(key, event.probability());
            trial.sites.history.insert(key, (d, event));
        })?;
        let mut moves = Vec::new();
        let mut point_moves = Vec::new();
        let mut monomers = crate::rigid::Monomers::new(trial.model);
        let free_box = self.model.reservoir().is_none()
            && self.model.compartment.is_none()
            && self.model.sphere_radius().is_none();
        // Only a visit without a selected reaction clears the reverse
        // probabilities. A rejected pose leaves its partner eligible.
        let mut selected = vec![false; self.population()];
        // Only the two reacting particles lose their candidate lists. Other
        // members stop moving but still consume draws for their visits.
        let mut cleared = vec![false; self.population()];
        for i in 0..lists.len() {
            // Just-released endpoints still visit their candidate lists.
            if cleared[i] {
                continue;
            }
            if !frozen[i] && trial.try_transmit(i)? {
                frozen[i] = true;
                if self.model.optimized {
                    trial.remove_transmitted_visits(i, &mut lists);
                }
                continue;
            }
            let contacts = &mut lists[i];
            let mut scan = crate::selection::Selection::new(self.model.force_assoc);
            for position in 0..=contacts.pairs.len() {
                if let Some(plane) = &rule.reservoir {
                    // An empty surface at search time has no candidates.
                    // If the last site was taken during this selection pass,
                    // the remaining visits still consume their draws (#196).
                    if position == contacts.surface_at && scanned_free != Some(0) {
                        let start = scan.visits();
                        let available = if free == 0 {
                            0
                        } else {
                            scanned_free.unwrap_or(free)
                        };
                        let stop = trial.scan_capture(plane, i, frozen[i], available, &mut scan)?;
                        contacts.surface_visits = scan.visits() - start;
                        if stop {
                            break;
                        }
                    }
                }
                let Some(&visit) = contacts.pairs.get(position) else {
                    break;
                };
                // evaluate_binding_within_complex skips the distance
                // check entirely for just-released particles. Bulk
                // encounters still register a zero-probability visit.
                if let Visit::Reaction(key, _, 0.) = visit {
                    if key.iter().any(|e| dissociated.contains(&e.particle)) {
                        continue;
                    }
                }
                // Clearing a candidate after its partner binds suppresses
                // its reaction probability but leaves the random draw.
                if matches!(visit, Visit::Exclusion(_) | Visit::Evaluated(_, 0.)) {
                    scan.skip(&mut trial.rng);
                    continue;
                }
                let key @ [a, b] = visit.endpoints();
                let x = trial.slot(a.particle);
                if i != x && !selected[x] {
                    scan.skip(&mut trial.rng);
                    continue;
                }
                let y = trial.slot(b.particle);
                if (bulk && (cleared[x] || cleared[y]))
                    || blocked(x, &frozen)
                    || blocked(y, &frozen)
                {
                    scan.skip(&mut trial.rng);
                    continue;
                }
                let draw = scan.draw(&mut trial.rng);
                let prob = if let Visit::Evaluated(_, probability) = visit {
                    probability
                } else if matches!(visit, Visit::Reaction(_, _, 0.)) {
                    let product = rule.lookup(&trial, key).ok_or("unknown reaction sites")?;
                    let Some(rate) = product.rate(&trial, key) else {
                        continue;
                    };
                    if rate.on == 0. {
                        continue;
                    }
                    rate.close
                } else {
                    let Some((_, event)) = trial.sites.history.get(&key) else {
                        continue;
                    };
                    event.probability()
                };
                if scan.consider(Association::Pair(key), prob, draw) {
                    break;
                }
            }
            match scan.picked {
                Some(Association::Pair(key @ [a, b])) => {
                    let (x, y) = (trial.slot(a.particle), trial.slot(b.particle));
                    selected[i] = true;
                    // Each compartment proposal starts at the current
                    // visitor, while the history key remains canonical.
                    // Product::order restores the order of distinct sites.
                    // Other containers retain their original pose order.
                    let proposal = if self.model.compartment.is_some() && i == y {
                        [b, a]
                    } else {
                        key
                    };
                    trial.bind_sites(rule, proposal, &mut frozen)?;
                    if trial.partner(a) == Some(b)
                        || (frozen[x]
                            && frozen[y]
                            && (self.model.state_plane()
                                || rule
                                    .lookup(self, key)
                                    .is_some_and(|p| p.contact_change.is_some())))
                    {
                        cleared[x] = true;
                        cleared[y] = true;
                    }
                }
                Some(Association::Surface(plane, contact)) => {
                    trial.attach_site(
                        plane,
                        contact,
                        i,
                        trial.members(i),
                        &mut frozen,
                        &mut free,
                    )?;
                    contacts.cleared = frozen[i];
                }
                None => {}
            }
            if !selected[i] && !visited[i] && !frozen[i] {
                if free_box && !trial.complexes.linked(trial.particles[i].id) {
                    if let Some(center) = crate::rigid::centered_step(
                        &mut monomers,
                        &trial.particles[i],
                        &mut trial.rng,
                    )? {
                        visited[i] = true;
                        point_moves.push((i, center));
                        continue;
                    }
                }
                let indices = trial.members(i);
                for &slot in &indices {
                    visited[slot] = true;
                    // The no-reaction visit makes the complete body mobile.
                    // A later binding can still cancel its proposal.
                    if !self.model.rules.changes.is_empty() {
                        frozen[slot] = false;
                    }
                }
                // Draw a rigid proposal in visit order. Apply it after all
                // reactions so prior proposals cannot change a binding pose.
                let proposed = trial.move_sites(&indices)?;
                moves.push((indices, proposed));
            }
        }
        let mut history = std::mem::take(&mut trial.sites.history);
        history.retain(|&key @ [a, b], (d, event)| {
            if event.probability() >= 1. {
                return false;
            }
            let [x, y] = key.map(|e| self.slot(e.particle));
            if !frozen[x] && !frozen[y] {
                return true;
            }
            // A planar conversion leaves both sites free. The original
            // neighbor list keys its weight by site pair, so a catalyst
            // acting on the new substrate can consume the previous
            // encounter on its next visit (#362, #363).
            if self.model.state_plane()
                && [x, y].into_iter().any(|i| {
                    trial.particles[i].kind == 0
                        && self.particles[i].states != trial.particles[i].states
                })
                && rule
                    .lookup(&trial, key)
                    .is_some_and(|p| p.contact_change.is_some() && p.can_bind())
            {
                return true;
            }
            if bulk {
                return rule.lookup(&trial, key).is_some()
                    && trial.partner(a).is_none()
                    && trial.partner(b).is_none()
                    && (trial.before_join(key, *d)
                        || (trial.complexes.owner(a.particle)
                            != trial.complexes.owner(b.particle)
                            && trial
                                .encounter_mobility(key)
                                .is_ok_and(|now| (now / *d - 1.).abs() < 1e-10)));
            }
            trial.before_join(key, *d) || (!frozen[y] && trial.before_plane_capture(key, *d))
        });
        trial.sites.history = history;
        for (i, center) in point_moves {
            if !frozen[i] {
                trial.particles[i].center = center;
            }
        }
        for (members, next) in moves {
            if !frozen[members[0]] {
                for (i, p) in members.into_iter().zip(next) {
                    trial.particles[i] = p;
                }
            }
        }
        if rule.reservoir.is_some()
            && (self.iteration == 0
                || (self.model.serial_add.is_some() && self.iteration == self.sites.added_at))
        {
            let lipid = &self.model.templates[0];
            let step = trial
                .rng
                .displacement(crate::angles::rod::carrier_diffusion(lipid), self.model.dt);
            if let Some(c) = &mut trial.sites.carrier {
                if let Some(radius) = self.model.sphere_radius() {
                    c.advance(radius, lipid.mass, step)?;
                } else {
                    c.advance_plane(self.model.size, step);
                }
            }
            trial
                .rng
                .displacement(self.model.templates[0].dr, self.model.dt);
            if self.model.sphere_radius().is_some() {
                trial.rng.discard_retry_axes(false);
            }
        }
        // The free switch consumed the monomer's move. It was eligible
        // for association above but cannot be redrawn by another body's
        // collision retry. A linked partner can still move its group.
        for i in switched_monomers {
            if !trial.complexes.linked(trial.particles[i].id) {
                frozen[i] = true;
            }
        }
        if self.model.cluster_overlap && self.model.serial_neighbors {
            for (list, clear) in lists.iter_mut().zip(cleared) {
                list.cleared |= clear;
            }
        }
        if (self.model.cluster_overlap
            && (rule.reservoir.is_some() || self.model.explicit_plane())
            && !trial.sweep_clusters(self, rule, &lists, &frozen)?)
            || (self.model.explicit_network()
                && !self.model.cluster_overlap
                && self.model.serial_neighbors
                && !trial.sweep_plane(self, rule, &lists, &frozen)?)
            || !trial.resolve_overlaps(self, rule, &frozen, &lists)?
        {
            // If retries failed or a long jump generated a new conflict,
            // reject the physical step and advance only time and RNG.
            self.sites.candidate_rows.0 = lists;
            self.rng = trial.rng;
            self.iteration = trial.iteration;
            self.sites.history.clear();
            self.sites.prior_rates = None;
            return Ok(());
        }
        if !trial.sites.rod_centers.is_empty() {
            trial.sites.rod_centers.retain(|&(slot, pose), _| {
                let p = &trial.particles[slot];
                trial.sites.attached[slot]
                    && !trial.complexes.linked(p.id)
                    && p.center.map(f64::to_bits) == pose
            });
        }
        trial.sites.candidate_rows.0 = lists;
        self.commit_trial(trial);
        Ok(())
    }
    fn resolve_overlaps(
        &mut self,
        before: &Self,
        rule: &Assembly,
        frozen: &[bool],
        lists: &[Candidates],
    ) -> Result<bool> {
        // A losing competitor still checks motion against a site that
        // bound during this step. The new free-site search omits that
        // pair, so keep just those pre-reaction candidates for retries.
        let mut consumed = Vec::new();
        if self.model.fixed_two_site_bulk() || self.model.compartment.is_some() {
            for (i, list) in lists.iter().enumerate() {
                if !frozen[i] {
                    continue;
                }
                for &visit in &list.pairs {
                    let Some(key) = visit.reaction() else {
                        continue;
                    };
                    let [a, b] = key.map(|e| self.slot(e.particle));
                    if frozen[a] == frozen[b] || !key.iter().any(|&e| self.partner(e).is_some()) {
                        continue;
                    }
                    let product = rule.lookup(self, key).ok_or("unknown motion candidate")?;
                    // Exclusion rules already include bound sites in the search.
                    if !product.exclude_bound {
                        let [a, b] = key.map(|e| self.slot(self.complexes.owner(e.particle).0));
                        let (moving, fixed) = if frozen[a] { (b, a) } else { (a, b) };
                        consumed.push((moving, fixed, key[0], key[1], product.radius));
                    }
                }
            }
        }
        let clashes =
            |sim: &Self, (_, _, x, y, radius)| distance(sim.position(x), sim.position(y)) < radius;
        // The two free ends of a three-particle chain can already be
        // touching when a different edge breaks. They had one owner
        // before the split but were never directly bonded to each other.
        let split = |[a, b]: Key| {
            before.model.fixed_two_site_box()
                && before.complexes.owner(a.particle) == before.complexes.owner(b.particle)
                && frozen[before.slot(a.particle)]
                && frozen[before.slot(b.particle)]
        };
        // Redraw the earliest movable component and later partners, from
        // their pre-step coordinates. A rigid group gets one draw per pass.
        for _ in 0..10 {
            let mut conflicts = Vec::new();
            for c in self.assembly_contacts(rule.radius)? {
                let Some(rule) = rule.lookup(self, [c.a, c.b]) else {
                    continue;
                };
                let [a, b] = [c.a, c.b].map(|e| self.complexes.owner(e.particle).0);
                if a == b || c.distance >= rule.radius * (1. - 1e-8) {
                    continue;
                }
                let (a, b) = (self.slot(a.min(b)), self.slot(a.max(b)));
                if frozen[a] && frozen[b] {
                    if self
                        .sites
                        .released
                        .contains_key(&[c.a.particle, c.b.particle])
                        || (split([c.a, c.b])
                            && self.touches_after_split([c.a, c.b], rule, c.distance))
                    {
                        continue;
                    }
                    return Ok(false);
                }
                let (first, second) = if frozen[a] { (b, a) } else { (a, b) };
                conflicts.push((first, second, c.a, c.b, rule.radius));
            }
            conflicts.extend(consumed.iter().copied().filter(|&pair| clashes(self, pair)));
            if conflicts.is_empty() {
                return Ok(true);
            }
            conflicts.sort_unstable_by_key(|&(a, b, ..)| (a, b));
            let mut moved = vec![false; self.population()];
            for (a, b, x, y, radius) in conflicts {
                // A prior redraw can clear a later neighbor's overlap.
                if rule.reservoir.is_some()
                    && (moved[a] || moved[b])
                    && distance(self.position(x), self.position(y)) >= radius * (1. - 1e-8)
                {
                    continue;
                }
                let retry = rule
                    .reservoir
                    .as_ref()
                    .filter(|_| self.model.sphere_radius().is_none())
                    .map(|plane| (self.model.dt, plane.shift(self, &self.members(a))));
                for i in [a, b] {
                    if frozen[i] || moved[i] {
                        continue;
                    }
                    let indices = self.members(i);
                    for &k in &indices {
                        self.particles[k].restore_pose(&before.particles[k]);
                        moved[k] = true;
                    }
                    let moved_group = self.propose_sites(&indices, retry)?;
                    for (&slot, p) in indices.iter().zip(moved_group) {
                        self.particles[slot] = p;
                    }
                    // Spherical surface motion already drew the three
                    // rotation components in move_bound or move_group.
                    let surface_draw = rule.reservoir.is_some()
                        && self.model.sphere_radius().is_some()
                        && self.anchors(&indices) > 0;
                    if retry.is_none()
                        && !surface_draw
                        && indices
                            .iter()
                            .any(|&j| self.model.templates[self.particles[j].kind].dr == [0.; 3])
                    {
                        self.rng.discard_retry_axes(false);
                    }
                }
            }
        }
        Ok(!consumed.iter().any(|&pair| clashes(self, pair))
            && !self.overlap_except(rule, |key, p, r| {
                split(key) && self.touches_after_split(key, p, r)
            })?)
    }
    fn has_assembly_overlap(&self, rule: &Assembly) -> Result<bool> {
        self.overlap_except(rule, |_, _, _| false)
    }

    fn overlap_except(
        &self,
        rule: &Assembly,
        allowed: impl Fn(Key, &Product, f64) -> bool,
    ) -> Result<bool> {
        Ok(self.assembly_contacts(rule.radius)?.iter().any(|c| {
            rule.lookup(self, [c.a, c.b]).is_some_and(|p| {
                c.distance < p.radius * (1. - 1e-8) && !allowed([c.a, c.b], p, c.distance)
            }) && self.complexes.owner(c.a.particle) != self.complexes.owner(c.b.particle)
                && !self
                    .sites
                    .released
                    .contains_key(&[c.a.particle, c.b.particle])
        }))
    }
}

impl Simulation<'_> {
    fn projected_bond(&self, p: &Product, a: Endpoint, b: Endpoint) -> bool {
        if (distance(self.position(a), self.position(b)) / p.radius - 1.).abs() > 1e-7 {
            return false;
        }
        let mut pair = [a, b].map(|e| &self.particles[self.slot(e.particle)]);
        if p.sites != [a.site, b.site] {
            pair.reverse();
        }
        crate::angles::validate_surface_dimer(pair, p.sites, &self.model.templates[1], p.angles)
            .is_ok()
    }

    fn in_cycle(&self, a: Endpoint, b: Endpoint) -> bool {
        let mut seen = std::collections::BTreeSet::from([a.particle]);
        let mut pending = vec![a.particle];
        while let Some(id) = pending.pop() {
            for (x, y) in self.links() {
                if (x, y) == (a, b) || (x, y) == (b, a) {
                    continue;
                }
                let other = if x.particle == id {
                    y.particle
                } else if y.particle == id {
                    x.particle
                } else {
                    continue;
                };
                if other == b.particle {
                    return true;
                }
                if seen.insert(other) {
                    pending.push(other);
                }
            }
        }
        false
    }

    pub(crate) fn encounter_mobility(&self, [a, b]: Key) -> Result<f64> {
        let speed = |e: Endpoint| -> Result<(Mobility, f64)> {
            let m = self.mobility(&self.members(self.slot(e.particle)))?;
            Ok((
                m,
                m.diffuse(distance(m.center, self.position(e)), self.model.dt),
            ))
        };
        let (left, x) = speed(a)?;
        let (right, y) = speed(b)?;
        Ok(left.relative(right, x, y))
    }
    // Serial bond geometry can drift a few parts in 1e8 before a split.
    // For a released pair, allow the release tolerance when the two
    // separate components both acquired a clock for the same type this
    // step, and the detached group acquired all of its clocks then.
    fn touches_after_split(&self, key: Key, product: &Product, r: f64) -> bool {
        if self.iteration == 0
            || product.off == 0.
            || !self.model.fixed_two_site_box()
            || r < product.radius * (1. - 1e-7)
            || key.iter().any(|&e| self.partner(e).is_some())
        {
            return false;
        }
        let slots = key.map(|e| self.slot(e.particle));
        let tables = || self.sites.transitions.0.iter().flatten();
        slots
            .iter()
            .any(|&i| tables().all(|t| t.clocks[i] == self.iteration))
            && tables().any(|t| {
                t.last == self.iteration
                    && t.lifetimes.iter().any(|row| !row.is_empty())
                    && slots.iter().all(|&i| t.clocks[i] == self.iteration)
            })
    }

    pub(crate) fn validate_sites(&self, rule: &Assembly) -> Result<()> {
        if let Some(c) = &self.model.compartment {
            if self.particles.iter().any(|p| !c.accepts(p.kind, p.center)) {
                return Err("wrong compartment side".into());
            }
        }
        if self.model.two_sources() && self.iteration > 0 {
            let n = self.model.templates[1].copies;
            let initial = n + self.model.templates[2].copies;
            if self.population() < initial
                || self.next_id != self.population() as u64
                || self.sites.attached.contains(&true)
                || self.particles.iter().enumerate().any(|(i, p)| {
                    p.id != ParticleId(i as u64)
                        || (i < initial && p.kind != 1 + usize::from(i >= n))
                        || (i >= initial
                            && !self
                                .model
                                .rules
                                .sources
                                .iter()
                                .any(|(pattern, mean)| pattern.kind == p.kind && *mean > 0.))
                })
            {
                return Err("invalid two-source population".into());
            }
        } else if self.model.bulk_population()
            && (self.iteration > 0 || !self.sites.batch_starts.is_empty())
        {
            if !self.particles.windows(2).all(|w| w[0].id < w[1].id)
                || !self.model.bulk_ids_valid(
                    self.next_id,
                    &self.sites.batch_starts,
                    0,
                    1,
                    self.particles.iter().map(|p| (p.id.0, p.kind)),
                )
            {
                return Err("invalid variable assembly population".into());
            }
        } else if self.model.multi_anchor() && self.iteration > 0 {
            let kind = 1;
            let initial = self.model.templates[kind].copies as u64;
            if self
                .particles
                .iter()
                .any(|p| p.kind != kind || p.id.0 >= self.next_id)
                || !self.particles.windows(2).all(|w| w[0].id < w[1].id)
                || self.next_id < initial
                || (self.model.rules.sources.is_empty() && self.next_id != initial)
                || (self.model.rules.removal.is_empty() && self.population() as u64 != self.next_id)
            {
                return Err("invalid variable assembly population".into());
            }
        } else {
            let mut particles = self.particles.iter().enumerate();
            for (kind, template) in self.model.templates.iter().enumerate() {
                if template.implicit {
                    continue;
                }
                for _ in 0..template.copies {
                    let (i, p) = particles.next().ok_or("missing assembly particle")?;
                    if p.id != ParticleId(i as u64)
                        || !self.model.assembly_kind_at(self.iteration, kind, p.kind)
                    {
                        return Err("invalid assembly population".into());
                    }
                }
            }
            if particles.next().is_some() || self.next_id != self.population() as u64 {
                return Err("extra assembly particle".into());
            }
        }
        if rule.reservoir.is_some() {
            self.validate_anchors()?;
        }
        if self
            .sites
            .sizes
            .iter()
            .try_fold(0u64, |a, &b| a.checked_add(b))
            != Some(self.association_count())
            || self.association_count() < (self.population() - self.complex_count()) as u64
            || self
                .sites
                .rejected
                .iter()
                .any(|&n| n > self.iteration.saturating_mul(self.next_id))
        {
            return Err("invalid assembly counters".into());
        }
        let paths = self
            .model
            .state_plane()
            .then(|| rule.plane_paths(&self.model.templates[0]))
            .transpose()?;
        for p in &self.particles {
            let template = &self.model.templates[p.kind];
            if template.planar {
                if let Some(paths) = &paths {
                    let mut state = p.states[0];
                    let mut elapsed = self.iteration;
                    let initial = template.initial_plane_state(p.id.0)?;
                    while state != initial {
                        elapsed = elapsed
                            .checked_sub(1)
                            .ok_or("plane conversion history exceeds elapsed steps")?;
                        state = paths
                            .previous(initial, state)
                            .ok_or("unreachable terminal plane state")?
                            .0;
                    }
                }
                p.validate_plane_anchor(self.model)?;
                continue;
            }
            if self.model.surface_network() && crate::angles::principal_axis(template) {
                crate::angles::validate_axis(template, &p.offsets)?;
                continue;
            }
            if template.sites.len() == 1 {
                let radius = distance(template.sites[0].offset, [0.; 3]);
                if (distance(p.offsets[0], [0.; 3]) - radius).abs() > 1e-8 * radius.max(1.) {
                    return Err("distorted transmission site".into());
                }
                continue;
            }
            if template.sites.len() > 2 {
                crate::angles::validate_pose(template, &p.offsets)?;
                continue;
            }
            let triangle = |a, b| [distance(a, [0.; 3]), distance(b, [0.; 3]), distance(a, b)];
            let actual = triangle(p.offsets[0], p.offsets[1]);
            let expected = triangle(template.sites[0].offset, template.sites[1].offset);
            if actual
                .into_iter()
                .zip(expected)
                .any(|(a, b)| (a - b).abs() > 1e-8 * b.max(1.))
            {
                return Err("distorted site geometry".into());
            }
        }
        if rule.local
            && !self.model.surface_network()
            && self.sites.sizes[9..].iter().any(|&v| v != 0)
        {
            return Err("invalid localization event class".into());
        }
        if self.iteration == 0
            && (self.sites.order.iter().any(|r| !r.is_sorted()) || self.complexes.len() > 0)
        {
            return Err("unexpected initial assembly state".into());
        }
        let mut endpoints = std::collections::BTreeSet::new();
        if !self.sites.opened.is_empty()
            && (!self.model.multi_anchor()
                || self
                    .sites
                    .opened
                    .iter()
                    .any(|&[a, b]| !self.links().any(|edge| edge == (a, b))))
        {
            return Err("unknown former ring edge".into());
        }
        for (a, b) in self.links() {
            if (self.model.surface_network() || self.model.bulk_population())
                && !endpoints.insert((a.particle, b.particle))
            {
                return Err("duplicate network partners".into());
            }
            let p = rule.lookup(self, [a, b]).ok_or("invalid assembly bond")?;
            // Closing a ring adds an edge without projecting the two
            // endpoints. Only an edge with an alternate path can use
            // this exception to the projected dimer geometry.
            let former = self.sites.opened.contains(&[a, b]);
            if former && self.projected_bond(p, a, b) {
                return Err("redundant former ring edge".into());
            }
            let closing = self.model.multi_anchor() && (former || self.in_cycle(a, b));
            let dimer = !closing
                && p.kinds == [1, 1]
                && rule
                    .reservoir
                    .as_ref()
                    .is_some_and(|plane| plane.symmetric_dimer);
            let span = distance(self.position(a), self.position(b));
            if p.contact_change.is_some()
                || (closing && span <= 0.)
                || (!p.can_bind()
                    && !self.model.body_rate_sources().any(|m| {
                        m.assembly
                            .as_ref()
                            .and_then(|rules| rules.lookup(self, [a, b]))
                            .is_some_and(Product::can_bind)
                    }))
                || (rule.local
                    && (!self.model.surface_network() || dimer)
                    && (span / p.radius - 1.).abs() > 1e-7)
                || span > p.loop_cutoff * (1. + 1e-8)
            {
                return Err("invalid assembly bond".into());
            }
            if dimer && self.model.wide_sites() {
                let mut pair = [a, b].map(|e| &self.particles[self.slot(e.particle)]);
                if p.sites != [a.site, b.site] {
                    pair.reverse();
                }
                crate::angles::validate_surface_dimer(
                    pair,
                    p.sites,
                    &self.model.templates[1],
                    p.angles,
                )?;
            }
        }
        if !self.sites.released.is_empty() {
            self.validate_releases(rule)?;
        }
        if self.overlap_except(rule, |key, p, r| self.touches_after_split(key, p, r))? {
            return Err("overlapping assembly sites in checkpoint".into());
        }
        for (&[a, b], &(d, event)) in self.sites.ordered_history() {
            if self.iteration == 0
                || a.particle >= b.particle
                || b.particle.0 >= self.next_id
                || rule.lookup(self, [a, b]).is_none()
                || self.partner(a).is_some()
                || self.partner(b).is_some()
                || event.probability() >= 1.
            {
                return Err("invalid survivor endpoints".into());
            }
            let expected = self.encounter_mobility([a, b])?;
            if ((expected / d - 1.).abs() > 1e-8
                || self.complexes.owner(a.particle) == self.complexes.owner(b.particle))
                && !self.before_capture([a, b], d)
            {
                return Err("invalid encounter mobility".into());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Model;

    #[test]
    fn inactive_free_sites_are_filtered_before_any_draw() {
        let mut model =
            Model::load("../sample_inputs/VALIDATE_SUITE/trimer/parm_hetTri.inp").unwrap();
        for product in &mut model.assembly.as_mut().unwrap().products {
            let site = &mut model.templates[product.kinds[0]].sites[product.sites[0]];
            site.states = vec!["U".into(), "P".into()];
            product.states[0] = Some(1);
            product.exclude_bound = false;
        }
        let mut fast = Simulation::new(&model, 123).unwrap();
        let rule = model.assembly.as_ref().unwrap();
        assert!(!fast.assembly_candidates(24.).unwrap().is_empty());
        assert!(fast.assembly_contacts(24.).unwrap().is_empty());
        let mut eager = fast.clone();
        eager
            .step_sites(rule, Simulation::assembly_contacts)
            .unwrap();
        fast.step_sites(rule, Simulation::assembly_candidates)
            .unwrap();
        assert_eq!(fast.snapshot(), eager.snapshot());
    }

    #[test]
    fn encounter_export_keeps_endpoint_order_across_replacements_and_deletions() {
        let mut sites = SiteState::default();
        let mut ordered = BTreeMap::new();
        let kernel = PairKernel3D::new(10., 0.1, 1., 2.).unwrap();
        for (a, b, site) in [(7, 9, 0), (1, 6, 2), (1, 4, 2), (1, 9, 0), (1, 4, 2)] {
            let key = [Endpoint::new(a, site), Endpoint::new(b, 1)];
            let weight = 1. + 0.01 * ordered.len() as f64;
            let entry = (10., kernel.weighted(1.5, weight).unwrap());
            assert_eq!(sites.history.insert(key, entry), ordered.insert(key, entry));
        }
        let removed = [Endpoint::new(1, 2), Endpoint::new(6, 1)];
        assert_eq!(sites.history.remove(&removed), ordered.remove(&removed));
        assert_eq!(sites.ordered_history(), ordered.iter().collect::<Vec<_>>());
    }

    #[test]
    fn site_diffusion_keeps_the_original_lever_and_rotation_order() {
        let center = [-1.25, 0., 3.5];
        for (flat_rotation, dimensions) in [(false, 3.), (true, 2.)] {
            for dr in [0., 0.01, 2.5] {
                let dt = 0.1;
                let m = Mobility {
                    planar: false,
                    flat_rotation,
                    center,
                    d: 0.05,
                    dr,
                };
                let diffuse = m.site_diffusion(dt);
                for pos in [center, [-1.25, -0., 3.5], [0.1, 2., 0.5], [5., 9., -7.]] {
                    let r = distance(pos, center);
                    let angle = (2. * (dimensions - 1.) * dr * dt).sqrt();
                    let expected = m.d + 2. * r * r * (1. - angle.cos()) / (2. * dimensions * dt);
                    assert_eq!(diffuse(pos).to_bits(), expected.to_bits());
                }
            }
        }
    }

    #[test]
    fn candidate_rows_reuse_space_without_reusing_visits_or_surface_cursors() {
        let key = [Endpoint::new(0, 0), Endpoint::new(1, 0)];
        let mut pool = CandidateRows(vec![
            Candidates {
                pairs: vec![Visit::Evaluated(key, 0.25), Visit::Exclusion(key)],
                surface_at: 1,
                surface_visits: 2,
                cleared: true,
            };
            3
        ]);
        assert!(pool.clone().0.is_empty());
        let capacity = pool.0[0].pairs.capacity();
        for count in [2, 4, 0, 1] {
            let rows = pool.prepare(count);
            assert_eq!(rows.len(), count);
            if count >= 2 {
                assert_eq!(rows[0].pairs.capacity(), capacity);
            }
            for row in &rows {
                assert!(row.pairs.is_empty());
                assert_eq!(
                    (row.surface_at, row.surface_visits, row.cleared),
                    (0, 0, false)
                );
            }
            pool.0 = rows;
        }
    }

    #[test]
    fn serial_sphere_release_moves_the_whole_daughter_only_when_it_fits() {
        let model = Model::load_with_template_dir(
            "tests/fixtures/sphere_assembly/two-cycle.inp",
            "../sample_inputs/VALIDATE_SUITE/homoTrimer",
        )
        .unwrap();
        let dx = 1e-9;
        let mut standard = Simulation::new(&model, 17).unwrap();
        let old = standard.particles[0].center;
        standard.shift_after_split(&[0], dx);
        assert_eq!(standard.particles[0].center, old);
        let serial = model.with_serial_neighbors().unwrap();
        let mut run = Simulation::new(&serial, 17).unwrap();
        // At (60,80,0) the second site lies exactly on the sphere,
        // even though its x coordinate is well inside the bounding box.
        for arm in [0., 1.] {
            run.particles[0].center = [0.; 3];
            run.particles[1].center = [60. - arm, 80., 0.];
            run.particles[1].offsets = vec![[0.; 3], [arm, 0., 0.]];
            run.shift_after_split(&[0, 1], dx);
            assert_eq!(run.particles[0].center, [0.; 3]);
            assert_eq!(run.particles[1].center[0], 60. - arm);
            run.shift_after_split(&[0, 1], -dx);
            assert_eq!(run.particles[0].center[0], -dx);
            assert_eq!(run.particles[1].center[0], 60. - arm - dx);
        }
    }

    #[test]
    fn optimized_passage_removes_visits_before_drawing_for_later_partners() {
        let dir = std::path::Path::new("tests/fixtures/compartment/partners");
        let base = std::env::temp_dir().join(format!("groove-passage-{}", std::process::id()));
        std::fs::create_dir(&base).unwrap();
        let path = base.join("model.inp");
        // Put the transferring B ahead of its resident I partner.
        let input = std::fs::read_to_string(dir.join("model.inp"))
            .unwrap()
            .replace("I : 1\n    B : 1", "B : 1\n    I : 1");
        std::fs::write(&path, input).unwrap();
        let mut model = Model::load_with_template_dir(path, dir).unwrap();
        model.optimized = true;
        assert_eq!(model.templates[0].name, "B");
        let rules = model.assembly.as_ref().unwrap();
        let mut start = Simulation::new(&model, 7).unwrap();
        // B and I are within encounter reach. The independent O/A
        // contact on the opposite side must retain its complete scan.
        for (p, center) in start.particles.iter_mut().zip([
            [23.5, 0., 0.],
            [21., 0., 0.],
            [0., 40., 0.],
            [-37., 0., 0.],
            [0., -10., 0.],
            [-40., 0., 0.],
        ]) {
            p.center = center;
        }
        start.rng = crate::math::Rng::new(7);
        let visits = start.site_candidates(rules).unwrap();
        for i in [0, 1, 3, 5] {
            assert_eq!(visits[i].pairs.len(), 1, "slot {i}");
        }
        assert!(start.clone().try_transmit(0).unwrap());
        let without_source = |s: &Simulation<'_>, r| {
            let mut contacts = s.assembly_contacts(r)?;
            contacts.retain(|pair| pair.a.particle.0 != 0 && pair.b.particle.0 != 0);
            Ok(contacts)
        };
        let mut control = start.clone();
        control.step_sites(rules, without_source).unwrap();
        let mut live = start.clone();
        live.step().unwrap();
        assert_eq!(model.templates[live.particles[0].kind].name, "A");
        println!(
            "transmitted B to A, full cursor={} control={}",
            live.rng.next, control.rng.next
        );
        assert_eq!(live.rng.next, control.rng.next);
        assert_eq!(live.snapshot(), control.snapshot());
        live.save(&base).unwrap();
        let mut resumed = Simulation::restore(&model, base.join("restart.rsdat")).unwrap();
        live.step().unwrap();
        resumed.step().unwrap();
        assert_eq!(live.snapshot(), resumed.snapshot());

        // Outside the passage kernel the earlier pair stays eligible.
        start.particles[0].center[0] = 10.;
        start.particles[1].center[0] = 7.5;
        assert!(!start.clone().try_transmit(0).unwrap());
        let mut omitted = start.clone();
        omitted.step_sites(rules, without_source).unwrap();
        start.step().unwrap();
        assert_eq!(model.templates[start.particles[0].kind].name, "B");
        assert_ne!(start.rng.next, omitted.rng.next);
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn compartment_release_moves_an_entire_component_only_if_it_fits() {
        let m = Model::load("tests/fixtures/compartment/transit/model.inp").unwrap();
        let mut s = Simulation::new(&m, 17).unwrap();
        let dx = 1e-9;
        for (kind, x, offset, delta) in [
            (0, 24., 0., -dx), // outside center would enter
            (0, 47., 1., dx),  // arm at the box face
            (1, 24., 0., dx),  // inside center would exit
            (1, 23., 1., dx),  // inside arm would exit
        ] {
            let free = if kind == 0 { 30. } else { 10. };
            for (i, p) in s.particles.iter_mut().enumerate() {
                p.kind = kind;
                p.center = [if i == 0 { free } else { x }, 0., 0.];
                p.offsets[0] = [offset, 0., 0.];
            }
            s.shift_after_split(&[0, 1], delta);
            assert_eq!(s.particles[0].center[0], free);
            assert_eq!(s.particles[1].center[0], x);
            s.shift_after_split(&[0, 1], -delta);
            assert_eq!(s.particles[0].center[0], free - delta);
            assert_eq!(s.particles[1].center[0], x - delta);
        }
    }

    fn small_model() -> Model {
        let mut m = Model::load("../sample_inputs/VALIDATE_SUITE/hexamer/parms_phex.inp").unwrap();
        m.templates[0].copies = 2;
        m.templates[0].groups[0].0 = 2;
        m
    }
    fn parallel(m: &Model, seed: u32) -> Simulation<'_> {
        let mut sim = Simulation::new(m, seed).unwrap();
        for (i, p) in sim.particles.iter_mut().enumerate() {
            p.center = [0., 0., i as f64];
            p.offsets = m.templates[0].sites.iter().map(|s| s.offset).collect();
        }
        sim.particles[1].offsets.reverse();
        sim.iteration = 1;
        sim.associations.total = 1;
        sim.sites.sizes[0] = 1;
        sim.complexes = Complexes::build(
            m,
            &sim.particles,
            [(Endpoint::new(0, 0), Endpoint::new(1, 1))],
        )
        .unwrap();
        sim
    }
    #[test]
    fn serial_initial_placement_checks_matching_site_names_only_for_random_starts() {
        let model = small_model().with_serial_neighbors().unwrap();
        let rule = model.assembly.as_ref().unwrap();
        let mut sim = Simulation::new(&model, 17).unwrap();
        // Like-named sites coincide. Opposite sites are farther apart
        // than the contact radius, so these cannot bind each other.
        sim.particles[1].center = sim.particles[0].center;
        sim.particles[1].offsets = sim.particles[0].offsets.clone();
        let center = sim.particles[0].center;
        sim.place_sites(rule, &[0, 1]).unwrap();
        assert_eq!(sim.particles[1].center, center);
        sim.place_sites(rule, &[]).unwrap();
        assert_eq!(sim.particles[0].center, center);
        assert_ne!(sim.particles[1].center, center);
    }

    #[test]
    fn opening_a_ring_skips_the_immediate_closure_draw() {
        let load = || {
            Model::load_with_template_dir(
                "tests/fixtures/bound_volume/third-false.inp",
                "../sample_inputs/VALIDATE_SUITE/homoTrimer",
            )
            .unwrap()
        };
        let original = load();
        let mut model = load();
        let product = &mut model.assembly.as_mut().unwrap().products[0];
        product.release = 1. / 3.;
        product.correction = 1.;
        let mut sim = Simulation::import_cpp(
            &original,
            "tests/fixtures/serial_assembly/false-22-5.txt",
            1,
        )
        .unwrap();
        sim.model = &model;
        let mut expected = sim.rng.clone();
        // One bond is selected, then the loop correction is accepted.
        assert_eq!(expected.binomial(3, 1. / 3.), 1);
        expected.uniform();
        expected.uniform();
        sim.step().unwrap();
        assert_eq!(sim.complexes.len(), 2);
        assert_eq!(sim.complex_count(), 1);
        assert_eq!(sim.rng.next, expected.next);
        assert_eq!(sim.rng.words, expected.words);
    }

    #[test]
    fn pending_encounter_must_still_fit_after_two_dimers_join() {
        let mut model = small_model();
        model.optimized = true;
        model.bond_log = true;
        model.templates[0].copies = 4;
        model.templates[0].groups[0].0 = 4;
        let rules = model.assembly.as_ref().unwrap();
        let limit = rules.products[0].loop_cutoff;
        let edges = [
            (Endpoint::new(0, 1), Endpoint::new(1, 0)),
            (Endpoint::new(2, 1), Endpoint::new(3, 0)),
            (Endpoint::new(1, 1), Endpoint::new(2, 0)),
        ];
        let ends = [Endpoint::new(0, 0), Endpoint::new(3, 1)];
        for r in [3., limit, 1.1] {
            let mut sim = parallel(&model, 17);
            sim.particles[3].offsets.reverse();
            // Both dimers, and the bridge between them, have unit bond length.
            let dz = (r - 1.) / 2.;
            sim.particles[2].center = [(1. - dz * dz).sqrt(), 0., 1. + dz];
            sim.particles[3].center = [0., 0., r];
            sim.complexes =
                Complexes::build(&model, &sim.particles, edges[..2].iter().copied()).unwrap();
            let pending = sim.site_candidates(rules).unwrap();
            assert!(pending[0].pairs.iter().any(
                |visit| matches!(visit, Visit::Reaction(key, _, d) if *key == ends && *d > 0.)
            ));
            assert_eq!(sim.complex_count(), 2);

            // The two middle particles react first. A later visit still
            // holds the old diffusive candidate for the two outer sites.
            sim.complexes = Complexes::build(&model, &sim.particles, edges).unwrap();
            let mut frozen = [false; 4];
            let before = sim.snapshot();
            sim.bind_sites(rules, ends, &mut frozen).unwrap();
            let accepted = r < limit;
            println!(
                "stale encounter r={r} limit={limit} bonds={}",
                sim.complexes.len()
            );
            assert_eq!(sim.complex_count(), 1);
            assert_eq!(sim.complexes.len(), 3 + usize::from(accepted));
            assert_eq!(sim.bond_changes.len(), usize::from(accepted));
            assert_eq!(frozen, [accepted; 4]);
            if !accepted {
                assert_eq!(sim.snapshot(), before);
            }
        }
    }

    #[test]
    fn chain_end_recovers_the_rigid_group_before_two_dimers_joined() {
        let mut model = small_model();
        model.templates[0].copies = 5;
        model.templates[0].groups[0].0 = 5;
        let mut sim = parallel(&model, 17);
        let edges = [
            (Endpoint::new(0, 1), Endpoint::new(1, 0)),
            (Endpoint::new(2, 1), Endpoint::new(3, 0)),
            (Endpoint::new(1, 1), Endpoint::new(2, 0)),
        ];
        let keys = [
            [Endpoint::new(0, 0), Endpoint::new(4, 1)],
            [Endpoint::new(3, 1), Endpoint::new(4, 0)],
        ];
        sim.complexes =
            Complexes::build(&model, &sim.particles, edges[..2].iter().copied()).unwrap();
        let prior = keys.map(|key| sim.encounter_mobility(key).unwrap());
        let ends = [keys[0][0], keys[1][0]];
        let old_ends = sim.encounter_mobility(ends).unwrap();
        sim.complexes = Complexes::build(&model, &sim.particles, edges).unwrap();
        for (key, d) in keys.into_iter().zip(prior) {
            assert!(sim.before_join(key, d));
            assert!(!sim.before_join(key, sim.encounter_mobility(key).unwrap()));
            assert!(!sim.before_join(key, d + 1.));
        }
        assert!(sim.before_join(ends, old_ends));
        assert!(!sim.before_join(ends, old_ends + 1.));
    }

    #[test]
    fn dimer_encounter_recovers_the_mobility_before_either_join() {
        let mut model = small_model();
        model.templates[0].copies = 4;
        model.templates[0].groups[0].0 = 4;
        let mut sim = parallel(&model, 17);
        let key = [Endpoint::new(0, 1), Endpoint::new(3, 0)];
        let bonds = [
            (Endpoint::new(0, 0), Endpoint::new(1, 1)),
            (Endpoint::new(2, 0), Endpoint::new(3, 1)),
        ];
        let mut earlier = vec![];
        for prior in [&bonds[..0], &bonds[..1], &bonds[1..]] {
            sim.complexes =
                Complexes::build(&model, &sim.particles, prior.iter().copied()).unwrap();
            earlier.push(sim.encounter_mobility(key).unwrap());
        }
        // Either bond can have been added last. The sampling list
        // places the earlier bond first in the checkpoint.
        for (bonds, d) in [(bonds, earlier[1]), ([bonds[1], bonds[0]], earlier[2])] {
            sim.complexes = Complexes::build(&model, &sim.particles, bonds).unwrap();
            assert!(sim.before_join(key, earlier[0]));
            assert!(sim.before_join(key, d));
        }
        assert!(!sim.before_join(key, sim.encounter_mobility(key).unwrap()));
        assert!(!sim.before_join(key, 1e6));
        assert!(!sim.before_join([key[0], Endpoint::new(2, 0)], 1.));
    }

    #[test]
    fn anchored_disk_adds_missing_visits_without_duplicating_sphere_hits() {
        let mut model =
            Model::load("../sample_inputs/clathrin_coat/flat_clat-ap2-pip2.dir/parms.inp").unwrap();
        for (t, n) in model.templates.iter_mut().zip([2, 2, 1]) {
            t.copies = n;
            t.groups[0].0 = n;
        }
        let mut sim = Simulation::new(&model, 123).unwrap();
        let rule = model.assembly.as_ref().unwrap();
        let key = [Endpoint::new(2, 1), Endpoint::new(4, 5)];
        let links = [
            (Endpoint::new(0, 0), Endpoint::new(2, 0)),
            (Endpoint::new(1, 0), Endpoint::new(3, 0)),
            (Endpoint::new(3, 1), Endpoint::new(4, 3)),
        ];
        sim.complexes = Complexes::build(&model, &sim.particles, links).unwrap();
        // Keep each body's geometry fixed while separating the two
        // groups in z. Test candidate construction alone, before posing.
        for p in &mut sim.particles {
            p.offsets = model.templates[p.kind]
                .sites
                .iter()
                .map(|s| s.offset)
                .collect();
        }
        for (height, expected) in [(0., 1), (40., 1)] {
            for (p, center) in sim.particles.iter_mut().zip([
                [0., 0., 0.],
                [7., 4., height],
                [0., 0., 3.],
                [7., 4., height + 3.],
                [6.5, 0., height + 10.],
            ]) {
                p.center = center;
            }
            let candidates = sim
                .find_candidates(rule, &mut CandidateRows::default(), |s, cutoff| {
                    let pairs = s.assembly_contacts(cutoff)?;
                    assert_eq!(pairs.iter().any(|c| [c.a, c.b] == key), height == 0.);
                    Ok(pairs)
                })
                .unwrap();
            for slot in [2, 4] {
                assert_eq!(
                    candidates[slot]
                        .pairs
                        .iter()
                        .filter(|v| matches!(v,Visit::Reaction(k,..) if *k==key))
                        .count(),
                    expected
                );
            }
        }
        // A soluble partner still uses the physical separation.
        sim.complexes = Complexes::build(&model, &sim.particles, [links[0]]).unwrap();
        assert!(!sim.site_candidates(rule).unwrap()[2]
            .pairs
            .iter()
            .any(|v| matches!(v,Visit::Reaction(k,..) if *k==key)));
    }

    fn competing_model() -> Model {
        Model::load_with_template_dir(
            "tests/fixtures/trimers/shared-cycle.inp",
            "../sample_inputs/VALIDATE_SUITE/hetTrimer",
        )
        .unwrap()
    }

    #[test]
    fn competing_join_rejects_external_overlap_at_an_inactive_site() {
        let model = competing_model();
        let rules = model.assembly.as_ref().unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 123, "tests/fixtures/trimers/intrinsic-cycle.txt")
                .unwrap();
        let key = [Endpoint::new(0, 0), Endpoint::new(1, 1)];
        let mut pose = sim.clone();
        pose.bind_sites(rules, key, &mut [false; 3]).unwrap();
        assert_eq!(pose.links().count(), 1);
        // Translate C so its unused second site would coincide with A's
        // unused second site after the A+B join. The centers stay apart.
        let target = pose.position(Endpoint::new(0, 1));
        let offset = sim.particles[2].offsets[1];
        sim.particles[2].center = std::array::from_fn(|i| target[i] - offset[i]);
        for p in &pose.particles[..2] {
            assert!(distance(p.center, sim.particles[2].center) > rules.separation);
        }
        let centers = sim.particles.iter().map(|p| p.center).collect::<Vec<_>>();
        sim.bind_sites(rules, key, &mut [false; 3]).unwrap();
        assert_eq!(sim.links().count(), 0);
        assert_eq!(sim.sites.rejected[1], 1);
        assert!(sim.particles.iter().map(|p| p.center).eq(centers));
    }

    #[test]
    fn competing_motion_retries_against_a_site_consumed_this_step_only() {
        let model = competing_model();
        let rules = model.assembly.as_ref().unwrap();
        let before =
            Simulation::with_coordinates(&model, 123, "tests/fixtures/trimers/shared-both.txt")
                .unwrap();
        let candidates = before.site_candidates(rules).unwrap();
        let mut joined = before.clone();
        joined.step().unwrap();
        let a = Endpoint::new(0, 0);
        let b = Endpoint::new(1, 1);
        assert_eq!(joined.partner(a), Some(Endpoint::new(2, 0)));
        // B loses to C. Its proposed position overlaps the now bound A.
        let target = joined.position(a);
        let offset = joined.particles[1].offsets[1];
        joined.particles[1].center = std::array::from_fn(|i| target[i] - offset[i]);
        let frozen = [true, false, true];
        let mut later = joined.clone();
        let after = joined.site_candidates(rules).unwrap();
        assert!(later
            .resolve_overlaps(&joined, rules, &frozen, &after)
            .unwrap());
        assert_eq!(later.position(b), joined.position(b));
        assert!(joined
            .resolve_overlaps(&before, rules, &frozen, &candidates)
            .unwrap());
        assert!(distance(joined.position(a), joined.position(b)) >= 1.);
        assert_eq!(joined.position(a), target);
        assert_eq!(joined.particles[2].center, later.particles[2].center);
    }

    #[test]
    fn only_a_current_split_can_explain_small_contact_drift() {
        let model = Model::load_with_template_dir(
            "tests/fixtures/trimers/intrinsic-cycle.inp",
            "../sample_inputs/VALIDATE_SUITE/hetTrimer",
        )
        .unwrap();
        let rule = model.assembly.as_ref().unwrap();
        let mut s = Simulation::import_cpp_with_rng(
            &model,
            "tests/fixtures/serial_assembly/cb-1.txt",
            "tests/fixtures/serial_assembly/cb-1.bin",
        )
        .unwrap();
        let bound = s.clone();
        s.step().unwrap();
        assert_eq!(s.links().count(), 0);
        let [a, b] = [Endpoint::new(1, 0), Endpoint::new(2, 1)].map(|e| s.position(e));
        let center = s.particles[2].center;
        let shift = |target: f64| {
            std::array::from_fn(|i| center[i] + (b[i] - a[i]) * (target / distance(a, b) - 1.))
        };
        s.particles[2].center = shift(0.99999997568116);
        assert!(s.has_assembly_overlap(rule).unwrap());
        s.validate_sites(rule).unwrap();
        let released = s.clone();
        assert!(s
            .resolve_overlaps(&bound, rule, &[false, true, true], &[])
            .unwrap());
        assert!(!s
            .resolve_overlaps(&released, rule, &[false, true, true], &[])
            .unwrap());
        // A-B and A-C held B and C in one group without a B-C bond.
        let ab = (Endpoint::new(0, 0), Endpoint::new(1, 1));
        let ac = (Endpoint::new(0, 1), Endpoint::new(2, 0));
        let mut chain = released.clone();
        chain.complexes = Complexes::build(&model, &chain.particles, [ab, ac]).unwrap();
        let mut split = released.clone();
        split.complexes = Complexes::build(&model, &split.particles, [ab]).unwrap();
        assert!(split
            .resolve_overlaps(&chain, rule, &[true; 3], &[])
            .unwrap());
        let mut stale = s.clone();
        for table in stale.sites.transitions.0.iter_mut().flatten() {
            table.clocks[1] = 1;
        }
        assert!(stale.validate_sites(rule).is_err());
        s.particles[2].center = shift(0.999999);
        assert!(s.validate_sites(rule).is_err());
        assert!(!s
            .resolve_overlaps(&bound, rule, &[false, true, true], &[])
            .unwrap());
    }

    #[test]
    fn serial_neighbors_exclude_a_second_direct_bond() {
        let model = small_model().with_serial_neighbors().unwrap();
        let sim = parallel(&model, 17);
        let lists = sim
            .site_candidates(model.assembly.as_ref().unwrap())
            .unwrap();
        assert!(lists.iter().all(|list| list.pairs.is_empty()));
    }
    #[test]
    fn bound_volume_blocks_an_external_site_but_not_the_bond_itself() {
        for enabled in [false, true] {
            let mut model = small_model();
            model.templates[0].copies = 3;
            model.templates[0].groups[0].0 = 3;
            model.assembly.as_mut().unwrap().products[0].exclude_bound = enabled;
            let rules = model.assembly.as_ref().unwrap();
            let mut sim = parallel(&model, 17);
            sim.particles[2].center = [40.; 3];
            sim.validate_sites(rules).unwrap();
            let lists = sim.site_candidates(rules).unwrap();
            for list in &lists[..2] {
                let exclusions = list
                    .pairs
                    .iter()
                    .filter(|v| matches!(v, Visit::Exclusion(_)))
                    .count();
                assert_eq!(exclusions, if enabled { 2 } else { 0 });
                assert!(matches!(list.pairs[0], Visit::Reaction(_, _, _)));
            }
            let before = sim.clone();
            let target = sim.position(Endpoint::new(0, 0));
            let offset = sim.particles[2].offsets[1];
            sim.particles[2].center = std::array::from_fn(|i| target[i] - offset[i]);
            assert_eq!(sim.has_assembly_overlap(rules).unwrap(), enabled);
            assert_eq!(sim.validate_sites(rules).is_err(), enabled);
            let mut frozen = sim.clone();
            assert_eq!(
                frozen
                    .resolve_overlaps(&before, rules, &[true; 3], &[])
                    .unwrap(),
                !enabled
            );
            assert!(sim
                .resolve_overlaps(&before, rules, &[true, true, false], &[])
                .unwrap());
            sim.validate_sites(rules).unwrap();
            assert_eq!(sim.particles[2].center[0] > 20., enabled);
            assert_eq!(sim.particles[0].center, before.particles[0].center);
        }
    }

    #[test]
    fn optimized_loop_uses_both_poisson_factors() {
        let mut m = small_model();
        let dt = m.dt;
        let p = &mut m.assembly.as_mut().unwrap().products[0];
        let forward = (1. - (-3.01f64).exp()) / 3.01;
        for (back, expected) in [
            (0., forward),
            (1e-16, forward),
            (1., forward / (1. - (-1f64).exp())),
            (3.01, 1.),
            (50., 1.),
        ] {
            p.off = back * 1e6 / dt;
            assert!(
                (p.loop_acceptance(dt) - expected).abs() < 2e-15,
                "mean={back}"
            );
        }
    }

    #[test]
    fn optimized_populated_ring_and_ordinary_release() {
        let run = |optimized: bool, closed: bool| {
            let mut model = small_model();
            model.optimized = optimized;
            let p = &mut model.assembly.as_mut().unwrap().products[0];
            p.off = 50e6 / model.dt;
            p.release = -(-50f64).exp_m1();
            let rules = model.assembly.as_ref().unwrap();
            let mut sim = parallel(&model, 1);
            if closed {
                let candidates = sim.site_candidates(rules).unwrap();
                let Visit::Reaction(key, _, _) = candidates[0].pairs[0] else {
                    panic!()
                };
                sim.bind_sites(rules, key, &mut [false; 2]).unwrap();
                assert_eq!(sim.complexes.len(), 2);
            }
            // After the binomial and bond choices, draws three and five
            // both exceed the forward-only acceptance for this ring.
            sim.rng = crate::math::Rng::new(42);
            let release = |s: &mut Simulation<'_>| {
                s.release_product(
                    &rules.products[0],
                    &s.complexes.dynamic_bonds.clone(),
                    &mut [false; 2],
                    &mut BTreeSet::new(),
                )
                .unwrap();
            };
            let mut resumed = sim.clone();
            if closed && optimized {
                let file =
                    std::env::temp_dir().join(format!("groove-ring-{}.rsdat", std::process::id()));
                std::fs::write(&file, sim.snapshot()).unwrap();
                resumed = Simulation::restore(&model, &file).unwrap();
                std::fs::remove_file(file).unwrap();
            }
            release(&mut sim);
            release(&mut resumed);
            assert_eq!(sim.snapshot(), resumed.snapshot());
            (sim.complexes.len(), sim.rng.next)
        };
        let old = run(false, true);
        let new = run(true, true);
        println!("ring remaining bonds and draw cursor historical={old:?} optimized={new:?}");
        assert_eq!(old.0, 2);
        assert_eq!(new.0, 1);
        assert_eq!(run(false, false), run(true, false));
        assert_eq!(run(true, false).0, 0);
    }

    #[test]
    fn loop_geometry_and_release_correction() {
        let mut model = small_model();
        model.bond_log = true;
        let mut sim = parallel(&model, 1);
        let rules = model.assembly.as_ref().unwrap();
        let candidates = sim.site_candidates(rules).unwrap();
        assert_eq!(candidates[0].pairs.len(), 1);
        let Visit::Reaction(key, _, d) = candidates[0].pairs[0] else {
            panic!()
        };
        assert_eq!(d, 0.);
        let expected = 1. - (-3.01f64).exp();
        assert!((rules.products[0].rate(&sim, key).unwrap().close - expected).abs() < 1e-14);
        assert!((rules.products[0].correction - expected / 3.01).abs() < 1e-14);
        let before = sim.particles.iter().map(|p| p.center).collect::<Vec<_>>();
        sim.bind_sites(rules, key, &mut [false; 2]).unwrap();
        assert_eq!(sim.complex_count(), 1);
        assert_eq!(sim.complexes.len(), 2);
        assert_eq!(sim.bond_changes.len(), 1);
        assert_eq!(sim.association_count(), 1);
        assert_eq!(
            before,
            sim.particles.iter().map(|p| p.center).collect::<Vec<_>>()
        );
        assert!(sim.site_candidates(rules).unwrap()[0].pairs.is_empty());
        sim.validate_sites(rules).unwrap();
        let mut other = small_model();
        let reverse = &mut other.assembly.as_mut().unwrap().products[0];
        reverse.release = 1.;
        reverse.correction = 0.;
        sim.release_product(
            reverse,
            &sim.complexes.dynamic_bonds.clone(),
            &mut [false; 2],
            &mut BTreeSet::new(),
        )
        .unwrap();
        assert_eq!(sim.complexes.len(), 2);
        assert_eq!(sim.bond_changes.len(), 1);
        reverse.correction = 1.;
        sim.release_product(
            reverse,
            &sim.complexes.dynamic_bonds.clone(),
            &mut [false; 2],
            &mut BTreeSet::new(),
        )
        .unwrap();
        // Both links share endpoints. On this step only the ring
        // opens, and the remaining bond can break on the next step.
        assert_eq!(sim.complex_count(), 1);
        assert_eq!(sim.complexes.len(), 1);
        assert_eq!(sim.bond_changes.len(), 2);
        sim.release_product(
            reverse,
            &sim.complexes.dynamic_bonds.clone(),
            &mut [false; 2],
            &mut BTreeSet::new(),
        )
        .unwrap();
        assert_eq!(sim.complex_count(), 2);
        assert_eq!(sim.complexes.len(), 0);
        assert_eq!(sim.bond_changes.len(), 3);
    }
    #[test]
    #[ignore = "PBS only, 4096 seeds"]
    fn ring_ensemble() {
        let mut model = small_model();
        model.assembly.as_mut().unwrap().products[0].release = 0.;
        let expected = 1. - (-3.01f64).exp();
        let mut closed = 0;
        for seed in 1..=4096 {
            let mut s = parallel(&model, seed);
            s.step().unwrap();
            assert_eq!(s.complex_count(), 1);
            assert_eq!(s.association_count(), 1);
            closed += usize::from(s.links().count() == 2);
        }
        let observed = closed as f64 / 4096.;
        eprintln!("ring closures {closed}/4096 expected {expected}");
        assert!((observed - expected).abs() < 6. * (expected * (1. - expected) / 4096.).sqrt());
    }
}

#[cfg(test)]
mod trimer_rules {
    use super::*;
    use crate::Model;
    #[test]
    fn partner_occupancy_changes_on_rate_in_both_orders() {
        let mut model =
            Model::load("../sample_inputs/VALIDATE_SUITE/trimer/parm_hetTri.inp").unwrap();
        for t in &mut model.templates {
            t.copies = 1;
            t.groups[0].0 = 1;
        }
        let mut sim = Simulation::new(&model, 123).unwrap();
        let rules = model.assembly.as_ref().unwrap();
        assert_eq!(rules.products.len(), 3);
        let ac = [Endpoint::new(0, 1), Endpoint::new(2, 0)];
        let ab = [Endpoint::new(0, 0), Endpoint::new(1, 1)];
        let cb = [Endpoint::new(2, 1), Endpoint::new(1, 0)];
        let product = rules.lookup(&sim, ac).unwrap();
        let expected = |on| crate::reaction::intrinsic_rates(on, 0., 1., 44.).unwrap().0;
        assert_eq!(product.rate(&sim, ac).unwrap().on, expected(1.));
        for bonds in [vec![ab], vec![cb], vec![ab, cb]] {
            sim.complexes = Complexes::build(
                &model,
                &sim.particles,
                bonds.into_iter().map(|[a, b]| (a, b)),
            )
            .unwrap();
            for key in [ac, [ac[1], ac[0]]] {
                let product = rules.lookup(&sim, key).unwrap();
                assert_eq!(product.rate(&sim, key).unwrap().on, expected(0.5));
            }
        }
        assert!(rules.lookup(&sim, [ac[0], ab[0]]).is_none());
    }
}

#[cfg(test)]
mod localization_tests {
    use super::*;
    use crate::Model;
    fn model() -> Model {
        let mut model = Model::load(
            "../sample_inputs/VALIDATE_SUITE/mem_localization/SmallBox/FastDsol/EL/parms.inp",
        )
        .unwrap();
        for (t, n) in model.templates.iter_mut().zip([1, 1, 2]) {
            t.copies = n;
            t.groups[0].0 = n;
        }
        model
    }
    #[test]
    fn mixed_macro_conversion() {
        let model = model();
        let s = Simulation::new(&model, 123).unwrap();
        let rules = model.assembly.as_ref().unwrap();
        for (p, (on, off)) in rules.products.iter().zip([
            (0.08303243937425, 1.000067121324553),
            (3.356323936789946, 1.01061381641736),
        ]) {
            let k = p
                .rate(&s, [Endpoint::new(0, 0), Endpoint::new(1, 0)])
                .unwrap();
            assert!((k.on - on).abs() < 1e-12, "{}", k.on);
            assert!((-(-p.release).ln_1p() * 1e6 / model.dt - off).abs() < 1e-12);
        }
    }
    #[test]
    #[ignore = "PBS only, 2048 seeds"]
    fn mixed_contact_ensemble() {
        let mut model = model();
        let rules = model.assembly.as_mut().unwrap();
        let p = &mut rules.products[1];
        // Check a resolvable probability at mixed contact.
        p.rates_for_test(500.);
        let expected = PairKernel3D::new(50. + 1. / 3., 0.1, 1., 1000.)
            .unwrap()
            .association(1.002)
            .unwrap();
        let mut bound = 0;
        for seed in 1..=2048 {
            let mut s = Simulation::new(&model, seed).unwrap();
            let leg = s.particles[0].offsets[1];
            s.particles[0].center = [
                -leg[0] + 0.002,
                -leg[1],
                -375.9999 + (1.002_f64.powi(2) - 0.002_f64.powi(2)).sqrt() - leg[2],
            ];
            s.particles[1].center = [100., 100., 0.];
            s.particles[2].center = [0., 0., -376.];
            s.particles[3].center = [100., 100., -376.];
            s.step().unwrap();
            bound += s.links().count();
            s.validate_sites(model.assembly.as_ref().unwrap()).unwrap();
        }
        let fraction = bound as f64 / 2048.;
        eprintln!("mixed captures {bound}/2048 expected {expected}");
        assert!((fraction - expected).abs() < 6. * (expected * (1. - expected) / 2048.).sqrt());
    }
    fn implicit_model() -> Model {
        let mut model = Model::load(
            "../sample_inputs/VALIDATE_SUITE/mem_localization/SmallBox/FastDsol/IL/parms.inp",
        )
        .unwrap();
        for t in &mut model.templates[1..] {
            t.copies = 1;
            t.groups[0].0 = 1;
        }
        let rules = model.assembly.as_mut().unwrap();
        for p in &mut rules.products[1..] {
            p.off = 1e15;
        }
        rules.reservoir = Some(
            crate::reservoir::Reservoir::new(
                &model.templates,
                model.dt,
                model.size,
                &rules.products,
                false,
            )
            .unwrap(),
        );
        model
    }

    #[test]
    #[ignore = "PBS only, 2048 seeds"]
    fn implicit_capture_ensemble() {
        let mut model = implicit_model();
        model.templates[0].copies = 11900;
        model.templates[0].groups[0].0 = 11900;
        let rules = model.assembly.as_mut().unwrap();
        for p in &mut rules.products[1..] {
            p.rates_for_test(1e7);
        }
        rules.reservoir = Some(
            crate::reservoir::Reservoir::new(
                &model.templates,
                model.dt,
                model.size,
                &rules.products,
                false,
            )
            .unwrap(),
        );
        let kernel = crate::SurfaceKernel3D::new(50. + 1. / 3., 0.1, 1., 1e7).unwrap();
        let expected = kernel.planar(1.5, 11900. / (470. * 470.)).unwrap();
        let mut bound = 0;
        for seed in 1..=2048 {
            let mut sim = Simulation::new(&model, seed).unwrap();
            sim.particles[0].center = [
                0.,
                0.,
                -374.5 + model.templates[0].sites[0].offset[2] - sim.particles[0].offsets[1][2],
            ];
            sim.particles[1].center = [50., 50., 0.];
            sim.step().unwrap();
            sim.validate_sites(model.assembly.as_ref().unwrap())
                .unwrap();
            bound += sim.surface_bound();
            assert_eq!(sim.surface_free(), Some(11900 - sim.surface_bound()));
        }
        eprintln!("implicit captures {bound}/2048 expected {expected}");
        assert!(
            (bound as f64 / 2048. - expected).abs()
                < 6. * (expected * (1. - expected) / 2048.).sqrt()
        );
    }
    #[test]
    #[ignore = "PBS only, 4096 seeds"]
    fn rotating_dimer_planar_displacement_and_spin() {
        let mut model = Model::load("../sample_inputs/clathrin_pioneer/ffl/parmsffl.inp").unwrap();
        model.templates[1].copies = 2;
        model.templates[1].groups[0].0 = 2;
        let rules = model.assembly.as_ref().unwrap();
        let plane = rules.reservoir.as_ref().unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        let mut free = sim.surface_free().unwrap();
        for (i, particle) in sim.particles.iter_mut().enumerate() {
            particle.center = [i as f64 * 11., 0., -490.];
        }
        sim.iteration = 1;
        sim.bind_sites(
            rules,
            [Endpoint::new(0, 1), Endpoint::new(1, 1)],
            &mut [false; 2],
        )
        .unwrap();
        assert_eq!(sim.links().count(), 1);
        let group = [0, 1];
        for anchors in 1..=2 {
            sim.iteration += 1;
            sim.attach(
                plane,
                anchors - 1,
                group.to_vec(),
                &mut [false; 2],
                &mut free,
            )
            .unwrap();
            assert_eq!(sim.surface_bound(), anchors);
            sim.validate_sites(rules).unwrap();
            let position = |ps: &[crate::simulation::Particle]| -> Vec3 {
                std::array::from_fn(|k| 0.5 * (ps[0].center[k] + ps[1].center[k]))
            };
            let start = position(&sim.particles);
            let a = sim.particles[0].offsets[1];
            let mut msd = 0.;
            let mut spin = 0.;
            const N: u32 = 4096;
            for seed in 1..=N {
                sim.rng = crate::math::Rng::new(seed);
                let proposed = sim.move_sites(&group).unwrap();
                let after = position(&proposed);
                assert_eq!(after[2], start[2]);
                msd += distance(after, start).powi(2);
                let b = proposed[0].offsets[1];
                let angle = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]);
                spin += angle * angle;
            }
            let n = f64::from(N);
            // The lateral coefficients round to 0.48 and 0.25 nm^2/us.
            let translation = 4. * [0.48, 0.25][anchors - 1] * model.dt;
            let drag = 2. * 0.5f64.cbrt().recip() + anchors as f64 * 0.01f64.cbrt().recip();
            let rotation = 2. * model.dt * drag.powi(-3);
            eprintln!(
                "anchors={anchors} MSD {} expected {translation}, spin {} expected {rotation}",
                msd / n,
                spin / n
            );
            assert!((msd / n / translation - 1.).abs() < 6. / n.sqrt());
            assert!((spin / n / rotation - 1.).abs() < 6. * (2. / n).sqrt());
        }
    }

    #[test]
    fn rotating_dimer_preserves_anchors_in_each_binding_order() {
        let mut model = Model::load("../sample_inputs/clathrin_pioneer/ffl/parmsffl.inp").unwrap();
        model.templates[1].copies = 2;
        model.templates[1].groups[0].0 = 2;
        let rules = model.assembly.as_ref().unwrap();
        let plane = rules.reservoir.as_ref().unwrap();
        for order in [
            [0, 1, 2],
            [1, 0, 2],
            [2, 0, 1],
            [1, 2, 0],
            [2, 1, 0],
            [0, 2, 1],
        ] {
            let mut sim = Simulation::new(&model, 123).unwrap();
            let mut free = sim.surface_free().unwrap();
            sim.particles[0].center = [0., 0., -490.];
            sim.particles[1].center = [11., 0., -490.];
            for event in order {
                sim.iteration += 1;
                let mut frozen = [false; 2];
                if event == 0 {
                    sim.bind_sites(
                        rules,
                        [Endpoint::new(0, 1), Endpoint::new(1, 1)],
                        &mut frozen,
                    )
                    .unwrap();
                    assert_eq!(sim.links().count(), 1, "{order:?}");
                } else {
                    let i = event - 1;
                    sim.attach(plane, i, sim.members(i), &mut frozen, &mut free)
                        .unwrap();
                    assert!(sim.sites.attached[i], "{order:?}");
                }
                sim.validate_sites(rules).unwrap();
            }
            assert_eq!(sim.surface_bound(), 2);
            assert_eq!(sim.association_count(), 3);
            let group = [0, 1];
            let body = sim.component_body(&group).unwrap();
            assert_eq!(body.dr[..2], [0.; 2]);
            let drag = 2. * (0.5f64.cbrt().recip() + 0.01f64.cbrt().recip());
            assert!((body.dr[2] - drag.powi(-3)).abs() < 1e-16);
            for _ in 0..16 {
                sim.particles = sim.move_sites(&group).unwrap();
                sim.validate_sites(rules).unwrap();
            }
        }
    }

    #[test]
    fn implicit_dimer_capture_in_both_orders_and_release() {
        let model = implicit_model();
        let rules = model.assembly.as_ref().unwrap();
        let plane = rules.reservoir.as_ref().unwrap();
        for bind_first in [true, false] {
            let mut sim = Simulation::new(&model, 123).unwrap();
            let mut free = sim.surface_free().unwrap();
            let ab = [Endpoint::new(0, 0), Endpoint::new(1, 0)];
            let bind = |sim: &mut Simulation<'_>| {
                sim.iteration += 1;
                sim.bind_sites(rules, ab, &mut [false; 2]).unwrap();
                assert_eq!(sim.links().count(), 1);
                sim.validate_sites(rules).unwrap();
            };
            for (i, p) in sim.particles.iter_mut().enumerate() {
                p.center = [i as f64 * 1.32, 0., -374.95];
            }
            if bind_first {
                bind(&mut sim);
            }
            for i in 0..2 {
                sim.iteration += 1;
                let mut frozen = [false; 2];
                sim.attach(plane, i, sim.members(i), &mut frozen, &mut free)
                    .unwrap();
                assert!(frozen[i]);
                assert_eq!(frozen[1 - i], bind_first);
                assert_eq!(sim.surface_free(), Some(free));
                assert_eq!(sim.surface_bound(), i + 1);
                sim.validate_sites(rules).unwrap();
            }
            if !bind_first {
                bind(&mut sim);
            }
            let before = sim.particles.clone();
            let moved = sim.move_sites(&[0, 1]).unwrap();
            for i in 0..2 {
                assert_eq!(moved[i].center[2], before[i].center[2]);
                assert_ne!(moved[i].center[0], before[i].center[0]);
            }
            assert_eq!(sim.association_count(), 3);
            assert_eq!(sim.sites.sizes[if bind_first { 7 } else { 6 }], 1);
            sim.particles = moved;
            sim.validate_sites(rules).unwrap();
            sim.step().unwrap();
            assert_eq!(sim.surface_bound(), 0);
            assert_eq!(sim.surface_free(), Some(free + 2));
            assert_eq!(sim.links().count(), 1);
            sim.validate_sites(rules).unwrap();
        }
    }

    #[test]
    fn surface_draw_between_incoming_and_outgoing_contacts() {
        let mut model = implicit_model();
        model.size[0] = 400.;
        let mut sim = Simulation::new(&model, 123).unwrap();
        let rules = model.assembly.as_ref().unwrap();
        // Same cell follows particle index. Across the x=0 boundary,
        // the left cell visits first even if its particle has a higher ID.
        for (a, b, expected) in [(2., 6., [0, 1]), (2., -2., [1, 0]), (-2., 2., [0, 1])] {
            sim.particles[0].center = [a, 0., -374.];
            sim.particles[1].center = [b, 0., -374.];
            let lists = sim.site_candidates(rules).unwrap();
            assert_eq!([lists[0].surface_at, lists[1].surface_at], expected);
            assert!(lists.iter().all(|list| list.pairs.len() == 1));
        }
    }

    #[test]
    fn rotating_sphere_preserves_bound_group() {
        let mut m = Model::load("../sample_inputs/gagsphere/parms.inp").unwrap();
        m.templates[1].copies = 2;
        m.templates[1].groups[0].0 = 2;
        let rule = m.assembly.as_ref().unwrap();
        let surface = rule.reservoir.as_ref().unwrap();
        for first in [0, 1] {
            let mut sim = Simulation::new(&m, 123).unwrap();
            sim.iteration = 1;
            sim.particles[0].center = [0.; 3];
            sim.particles[1].center = [1.110, -0.248, 1.344];
            sim.bind_sites(
                rule,
                [Endpoint::new(0, 0), Endpoint::new(1, 0)],
                &mut [false; 2],
            )
            .unwrap();
            assert_eq!(sim.links().count(), 1);
            let width = distance(sim.particles[0].center, sim.particles[1].center);
            for p in &mut sim.particles {
                p.center[2] += 62.;
            }
            let mut free = sim.surface_free().unwrap();
            sim.attach(
                surface,
                first,
                sim.members(first),
                &mut [false; 2],
                &mut free,
            )
            .unwrap();
            assert_eq!(sim.surface_bound(), 1, "first {first}");
            assert_eq!(free, 499);
            for _ in 0..20 {
                sim.validate_sites(rule).unwrap();
                assert!(
                    (distance(sim.particles[0].center, sim.particles[1].center) - width).abs()
                        < 1e-9
                );
                sim.particles = sim.move_sites(&[0, 1]).unwrap();
            }
            sim.validate_sites(rule).unwrap();
        }
    }

    #[test]
    fn sphere_pair_binding_transport_and_release() {
        let dir = std::path::Path::new("../sample_inputs/testAdd/sphere/1");
        let mut model = Model::load_with_add(dir.join("parms.inp"), dir.join("add.inp")).unwrap();
        for t in &mut model.templates[1..] {
            t.copies = 1;
            t.groups[0].0 = 1;
        }
        let base = model.before_add.as_mut().unwrap();
        base.templates[1] = model.templates[1].clone();
        let rules = model.assembly.as_mut().unwrap();
        for p in rules.products.iter_mut().filter(|p| p.kinds[1] == 0) {
            p.off = 1e15;
        }
        rules.reservoir = Some(
            crate::reservoir::Reservoir::new(
                &model.templates,
                model.dt,
                model.size,
                &rules.products,
                true,
            )
            .unwrap(),
        );
        let rules = model.assembly.as_ref().unwrap();
        let surface = rules.reservoir.as_ref().unwrap();
        for anchors in 0..=2 {
            let mut sim = Simulation::new(model.before_add.as_ref().unwrap(), 123)
                .unwrap()
                .extend_surface(&model)
                .unwrap();
            let mut free = sim.surface_free().unwrap();
            for (i, p) in sim.particles.iter_mut().enumerate() {
                p.center = [i as f64 * 1.5, 0., 68.];
            }
            let attach = |sim: &mut Simulation<'_>, i, free: &mut usize| {
                sim.iteration += 1;
                sim.attach(surface, i, sim.members(i), &mut [false; 2], free)
                    .unwrap();
                sim.validate_sites(rules).unwrap();
            };
            for i in 0..anchors {
                attach(&mut sim, i, &mut free);
            }
            sim.iteration += 1;
            sim.bind_sites(
                rules,
                [Endpoint::new(0, 0), Endpoint::new(1, 0)],
                &mut [false; 2],
            )
            .unwrap();
            assert_eq!(sim.links().count(), 1);
            sim.validate_sites(rules).unwrap();
            for i in anchors..2 {
                sim.particles = sim.move_sites(&[0, 1]).unwrap();
                sim.validate_sites(rules).unwrap();
                attach(&mut sim, i, &mut free);
            }
            assert_eq!(sim.surface_bound(), 2);
            for _ in 0..10 {
                sim.particles = sim.move_sites(&[0, 1]).unwrap();
                sim.validate_sites(rules).unwrap();
            }
            sim.release_anchors(surface, &mut [false; 2]).unwrap();
            assert_eq!(sim.surface_free(), Some(free + 2));
            assert_eq!(sim.links().count(), 1);
            sim.validate_sites(rules).unwrap();
        }
    }
    #[test]
    fn both_components_anchored() {
        let mut model = model();
        model.assembly.as_mut().unwrap().products[0].surface_length = 5.;
        let mut s = Simulation::new(&model, 123).unwrap();
        let rules = model.assembly.as_ref().unwrap();
        for (p, x) in s.particles.iter_mut().zip([1., 2.05, 0., 3.05]) {
            let t = &model.templates[p.kind];
            p.center = [x, 0., -376. + if t.planar { 0. } else { 0.1001 }];
            p.offsets = t.sites.iter().map(|v| v.offset).collect();
        }
        let ab = [Endpoint::new(0, 0), Endpoint::new(1, 0)];
        for i in 0..2 {
            s.iteration += 1;
            s.bind_sites(
                rules,
                [Endpoint::new(i, 1), Endpoint::new(2 + i, 0)],
                &mut [false; 4],
            )
            .unwrap();
            assert_eq!(s.surface_count(ab), i as usize + 1);
            s.validate_sites(rules).unwrap();
        }
        let Visit::Reaction(_, r, d) = s.site_candidates(rules).unwrap()[0].pairs[0] else {
            panic!()
        };
        assert!((r - 1.05).abs() < 1e-7);
        assert_eq!(d, 1.);
        let p = &rules.products[0];
        let on = p.rate(&s, ab).unwrap().on;
        assert!(s.site_kernel(p, ab, d * 2., on).is_err());
        assert!(p.planar.is_empty());
        let k = s.site_kernel(p, ab, d, on).unwrap();
        let event = k.encounter(r, None).unwrap().unwrap();
        assert!(event.probability() > 0.);
        let expected = crate::plane::Plane::new(p.radius, d, model.dt, on / 5.)
            .unwrap()
            .encounter(r, None)
            .unwrap()
            .unwrap();
        assert_eq!(event.probability(), expected.probability());
        s.sites.history.insert(ab, (d, event));
        s.validate_sites(rules).unwrap();
        s.sites.history.clear();
        s.iteration += 1;
        s.bind_sites(rules, ab, &mut [false; 4]).unwrap();
        assert_eq!(s.complex_count(), 1);
        assert_eq!(s.sites.sizes[8], 1);
        assert_eq!(s.sites.sizes[3], 2);
        s.validate_sites(rules).unwrap();
        s.step().unwrap();
        s.validate_sites(rules).unwrap();
    }
}
