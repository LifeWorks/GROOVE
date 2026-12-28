//! Experimental serial dynamics for reversible pairs of single-site points.
//! Point IDs are stable across removal and storage compaction.
use crate::events::Action;
use crate::{
    complex::Complexes,
    input::{Template, Vec3},
    reaction::{PairRule, PairRules, ReleaseAction},
    spatial::distance,
    Contact, Encounter, Endpoint, ParticleId, Result, Simulation,
};
use std::collections::BTreeMap;

// A conversion restores the mass center along shared mobile axes.
// Only the soluble partner takes the height correction for a mixed
// encounter. Neither lipid can leave the plane.
pub(crate) fn switch_fraction(here: &Template, peer: &Template, axis: usize) -> f64 {
    if axis == 2 && (here.planar || peer.planar) {
        if here.planar {
            0.
        } else {
            1.
        }
    } else {
        peer.mass / (here.mass + peer.mass)
    }
}

// Candidate probabilities depend on the frozen geometry and previous
// history. Selection and motion still consume draws in serial order.
pub(crate) type Job = (usize, Contact, Option<Encounter>);
pub(crate) enum Evaluation {
    Ready(Option<Encounter>),
    // An earlier binding may hide this candidate. Reevaluate errors
    // in serial only if the candidate is actually visited.
    Deferred,
}

pub(crate) type Resolve<'a> = &'a mut dyn FnMut(usize, &[(f64, f64)]) -> Result<Option<usize>>;
pub(crate) struct Batch<'a> {
    pub resolve: Option<Resolve<'a>>,
    pub competing: bool,
    pub evaluate: &'a mut dyn FnMut(&[Job]) -> Result<Vec<Evaluation>>,
}

pub(crate) type History = BTreeMap<(ParticleId, ParticleId), Encounter>;

impl PairRule {
    pub(crate) fn track_range(&self, model: &crate::Model) -> Option<([usize; 2], f64)> {
        let crate::pair::Kernel::Fiber(kernel) = self.kernel else {
            return None;
        };
        let [a, b] = self.reactants.map(|p| p.kind);
        let d = model.templates[a].d[0] + model.templates[b].d[0];
        Some(([a, b], kernel.radius() + 3. * (6. * d * model.dt).sqrt()))
    }
}

// Unique transverse positions by species. The axial search is
// independent of x, including across partitions far apart along x.
pub(crate) fn track_lines(
    model: &crate::Model,
    particles: impl Iterator<Item = (usize, [f64; 3])>,
) -> Vec<Vec<[f64; 2]>> {
    let mut lines = vec![Vec::new(); model.templates.len()];
    for (kind, [_, y, z]) in particles {
        if model.templates[kind].fiber && lines[kind].last() != Some(&[y, z]) {
            lines[kind].push([y, z]);
        }
    }
    for group in &mut lines {
        group.sort_unstable_by(|a, b| a.partial_cmp(b).expect("finite positions"));
        group.dedup();
    }
    lines
}

pub(crate) fn check_tracks(
    model: &crate::Model,
    entries: &[PairRule],
    left: &[Vec<[f64; 2]>],
    right: &[Vec<[f64; 2]>],
) -> Result<()> {
    for entry in entries {
        let Some(([a, b], cutoff)) = entry.track_range(model) else {
            continue;
        };
        for &[y, z] in &left[a] {
            let first = right[b].partition_point(|p| p[0] < y - cutoff);
            for &[v, w] in &right[b][first..] {
                if v > y + cutoff {
                    break;
                }
                if (y != v || z != w) && (y - v).hypot(z - w) <= cutoff {
                    return Err(format!("distinct fiber lines must be farther than {cutoff} nm apart for this reaction"));
                }
            }
        }
    }
    Ok(())
}

impl crate::Model {
    // Post-association checks use the proposed centers. Free-site sweeps
    // run later and cannot undo a bond that was already accepted.
    pub(crate) fn point_rejection(
        &self,
        kinds: [usize; 2],
        before: [Vec3; 2],
        joined: [Vec3; 2],
        others: impl Iterator<Item = (usize, Vec3)>,
    ) -> Option<usize> {
        let t = kinds.map(|k| &self.templates[k]);
        let (limit, scale) = self.point_limits;
        if limit > 0. && (t[0].check_overlap || t[1].check_overlap) {
            if t[0].check_overlap && t[1].check_overlap && distance(joined[0], joined[1]) < limit {
                return Some(0);
            }
            for (kind, position) in others {
                if self.templates[kind].check_overlap
                    && (0..2).any(|i| t[i].check_overlap && distance(joined[i], position) < limit)
                {
                    return Some(1);
                }
            }
        }
        // measure_complex_displacement uses the x diffusion, axial spin
        // and the radius of each unbound partner, including planar sites.
        for (i, template) in t.iter().enumerate() {
            let dimensions = if template.fiber {
                1.
            } else if template.planar {
                2.
            } else {
                3.
            };
            let angle = (2. * (dimensions - 1.) * template.dr[2] * self.dt).sqrt();
            let rotation = 2. * template.serial_radius().powi(2) * (1. - angle.cos());
            let mean_square = 2. * dimensions * template.d[0] * self.dt + rotation;
            if distance(before[i], joined[i]).powi(2) > (scale * mean_square.sqrt()).powi(2) + 1e-12
            {
                return Some(3 + usize::from(t[0].planar) + usize::from(t[1].planar));
            }
        }
        None
    }
}

impl Simulation<'_> {
    fn slots(&self, a: Endpoint, b: Endpoint) -> (usize, usize) {
        (self.slot(a.particle), self.slot(b.particle))
    }

    fn bound_points(&self) -> Vec<bool> {
        let mut occupied = vec![false; self.population()];
        for &i in self.complexes.groups.iter().flatten() {
            occupied[i] = true;
        }
        occupied
    }
    // Check compatible free sites after proposals and releases.
    fn conflicts(&self, removed: &[bool]) -> Result<Vec<(usize, usize)>> {
        let rule = self.model.rules.pair.as_ref().expect("pair model");
        let mut conflicts = Vec::new();
        let mut unavailable = self.bound_points();
        for (busy, &dead) in unavailable.iter_mut().zip(removed) {
            *busy |= dead;
        }
        for c in self.free_pair_contacts(rule.max_radius, &unavailable)? {
            let (i, j) = self.slots(c.a, c.b);
            if rule
                .lookup(&self.particles[i], &self.particles[j])
                .is_some_and(|r| r.kernel.overlaps(c.distance))
            {
                conflicts.push((i, j));
            }
        }
        Ok(conflicts)
    }

    // Promoters can move only along x. Compare each distinct line just
    // once per partner type. When the transverse separation exceeds the
    // reference 3D cutoff, no x displacement can yield a cross-line pair.
    pub(crate) fn validate_fiber_lines(&self, rules: &PairRules) -> Result<()> {
        let lines = track_lines(
            self.model,
            self.particles.iter().map(|p| (p.kind, p.center)),
        );
        check_tracks(self.model, &rules.entries, &lines, &lines)
    }

    pub(crate) fn validate_pairs(&self) -> Result<()> {
        let Some(rule) = &self.model.rules.pair else {
            return Ok(());
        };
        self.validate_population(rule)?;
        if rule.stationary() && (!self.history.is_empty() || self.complexes.len() != 0) {
            return Err(
                "stationary point exclusions require free particles without encounter history"
                    .into(),
            );
        }
        if !self.model.independent_fibers
            && rule
                .entries
                .iter()
                .any(|r| matches!(r.kernel, crate::pair::Kernel::Fiber(_)))
        {
            self.validate_fiber_lines(rule)?;
        }
        if self.particles.iter().any(|p| {
            self.model.templates[p.kind].planar && p.center[2] != -0.5 * self.model.size[2]
        }) {
            return Err("particle outside the lower membrane plane".into());
        }
        let mut live = [0u64; 3];
        for (a, b) in self.links() {
            let (i, j) = self.slots(a, b);
            let (p, q) = (&self.particles[i], &self.particles[j]);
            let bond = rule.lookup(p, q).ok_or("invalid dynamic bond geometry")?;
            if bond.state_product.is_some()
                || (distance(p.contact_position(), q.contact_position()) / bond.kernel.radius()
                    - 1.)
                    .abs()
                    > 1e-10
            {
                return Err("invalid dynamic bond geometry".into());
            }
            live[bond.dimer_class(&self.model.templates)] += 1;
        }
        if rule.multiple_dimer_classes()
            && self.association_origin() == 0
            && live
                .into_iter()
                .zip(self.associations.dimers)
                .any(|(n, all)| n > all)
        {
            return Err("live point bonds exceed their association class".into());
        }
        self.validate_point_history(rule)?;
        if !self.conflicts(&[])?.is_empty() {
            return Err("overlapping free pair".into());
        }
        Ok(())
    }

    pub(crate) fn validate_point_history(&self, rule: &PairRules) -> Result<()> {
        for (&(a, b), encounter) in &self.history {
            if a >= b
                || b.0 >= self.next_id
                || self.complexes.linked(a)
                || self.complexes.linked(b)
                || rule
                    .history_index(&self.particles[self.slot(a)], &self.particles[self.slot(b)])
                    .is_none()
                || encounter.probability() >= 1.
                || self.iteration == 0
            {
                return Err("invalid dynamic pair history".into());
            }
        }
        Ok(())
    }

    // Share the contraction along each mobile axis in proportion to its
    // diffusivities. The membrane endpoint never moves along z.
    fn join(&mut self, i: usize, j: usize, r: f64, radius: f64) {
        let a = self.particles[i].contact_position();
        let b = self.particles[j].contact_position();
        let d = |k: usize| self.model.templates[self.particles[k].kind].d;
        let (da, db) = (d(i), d(j));
        let shift = 1. - radius / r;
        for axis in 0..3 {
            let (da, db) = (da[axis], db[axis]);
            if da + db == 0. {
                continue;
            }
            let delta = (b[axis] - a[axis]) * shift;
            self.particles[i].center[axis] += delta * (da / (da + db));
            self.particles[j].center[axis] -= delta * (db / (da + db));
        }
    }

    fn switch_position(&mut self, i: usize, j: usize, r: f64, radius: f64) {
        let a = &self.model.templates[self.particles[i].kind];
        let b = &self.model.templates[self.particles[j].kind];
        let shift = (r - radius) / r;
        for axis in 0..3 {
            let delta = (self.particles[j].center[axis] - self.particles[i].center[axis]) * shift;
            self.particles[i].center[axis] += delta * switch_fraction(a, b, axis);
            self.particles[j].center[axis] -= delta * switch_fraction(b, a, axis);
        }
    }

    fn propose(&mut self, i: usize) -> Result<()> {
        self.particles[i].diffuse_bulk(self.model, &mut self.rng)
    }

    fn retry_point(&mut self, before: &Self, i: usize) -> Result<()> {
        self.particles[i].center = before.particles[i].center;
        self.propose(i)?;
        let t = &self.model.templates[self.particles[i].kind];
        // The fiber sweep draws both immobile axes and all rotations.
        if t.fiber {
            self.rng.discard_fiber_retry_axes();
        } else if t.dr == [0.; 3] {
            // An isotropically rotating point already drew all three
            // angular components in propose. A retry uses six draws total.
            self.rng.discard_retry_axes(t.planar);
        }
        Ok(())
    }

    fn sweep(
        &mut self,
        before: &Self,
        candidates: &[Vec<Contact>],
        frozen: &[bool],
        removed: &mut [bool],
    ) -> Result<()> {
        let rules = self.model.rules.pair.as_ref().expect("pair model");
        let mut committed = (self.model.cluster_overlap
            && self.model.templates.iter().any(|t| t.planar))
        .then(|| frozen.to_vec());
        // Visit one mobile endpoint at a time. Only later mobile partners
        // can be redrawn. A newly bound endpoint is a stationary obstacle
        // for its former candidates during this sweep.
        for rank in 0..candidates.len() {
            let i = self.sites.point_slots.slot(rank);
            let contacts = &candidates[i];
            if frozen[i] || contacts.is_empty() {
                continue;
            }
            if let Some(fixed) = &mut committed {
                if fixed[i] {
                    continue;
                }
                if self.model.templates[self.particles[i].kind].planar {
                    self.sweep_point_cluster(before, candidates, fixed, i)?;
                    continue;
                }
                // A bulk sweep can precede the first planar member.
                fixed[i] = true;
            }
            let attempts = if self.model.templates[self.particles[i].kind].fiber {
                50
            } else {
                10
            };
            for _ in 0..attempts {
                let mut overlaps = Vec::new();
                for c in contacts {
                    let (a, b) = self.slots(c.a, c.b);
                    let j = if a == i { b } else { a };
                    // A promoter defers a mixed contact to the bulk sweep.
                    // When the bulk partner comes second it can redraw
                    // only itself, leaving the axial proposal untouched.
                    if self.model.templates[self.particles[i].kind].fiber
                        && !self.model.templates[self.particles[j].kind].fiber
                    {
                        continue;
                    }
                    // An earlier contact can change a free partner's
                    // state and remove the old encounter channel.
                    let Some(rule) = rules.lookup(&self.particles[i], &self.particles[j]) else {
                        continue;
                    };
                    let radius = rule.kernel.radius();
                    let a = &self.particles[i];
                    let b = &self.particles[j];
                    // The serial surface sweep tests the partner's current
                    // complex. A soluble candidate can have joined another
                    // planar point since the candidate list was built (#212).
                    let projected = self.model.serial_neighbors
                        && self.model.templates[a.kind].planar
                        && !self.model.templates[b.kind].planar
                        && self.complexes.linked(b.id);
                    let collision = if projected {
                        let dx = a.center[0] - b.center[0];
                        let dy = a.center[1] - b.center[1];
                        dx * dx + dy * dy < radius * radius
                    } else {
                        distance(a.contact_position(), b.contact_position()) < radius
                    };
                    if collision {
                        overlaps.push(j);
                    }
                }
                if overlaps.is_empty() {
                    break;
                }
                self.retry_point(before, i)?;
                for j in overlaps {
                    if self.sites.point_slots.rank(j) > rank
                        && !committed.as_deref().unwrap_or(frozen)[j]
                    {
                        self.retry_point(before, j)?;
                    }
                }
            }
        }
        // Also detect long jumps from outside the candidate zone. If a free
        // conflict remains, reject the whole free move. Rolling back just one
        // endpoint could create another overlap elsewhere.
        if !self.conflicts(removed)?.is_empty() {
            for (i, p) in self.particles.iter_mut().enumerate() {
                if !frozen[i] {
                    p.center = before.particles[i].center;
                }
            }
            // A third free point can initially overlap a bound site. Give
            // it the normal sweep first. If rollback exposes that overlap
            // again, cancel the affected releases in original bond order.
            let mut cancel = vec![false; self.population()];
            for (i, j) in self.conflicts(removed)? {
                cancel[i] = true;
                cancel[j] = true;
            }
            if cancel.contains(&true) {
                for &(a, b) in &before.complexes.dynamic_bonds {
                    let (i, j) = self.slots(a, b);
                    if cancel[i] || cancel[j] {
                        removed[i] = false;
                        removed[j] = false;
                        self.particles[i].clone_from(&before.particles[i]);
                        self.particles[j].clone_from(&before.particles[j]);
                    }
                }
                let old = before.complexes.dynamic_bonds.iter().filter(|&&(a, b)| {
                    let (i, j) = self.slots(a, b);
                    self.complexes.linked(a.particle) || cancel[i] || cancel[j]
                });
                let new = self
                    .complexes
                    .dynamic_bonds
                    .iter()
                    .filter(|(a, _)| !before.complexes.linked(a.particle));
                self.complexes =
                    Complexes::build(self.model, &self.particles, old.chain(new).copied())?;
                self.discard_canceled_breaks();
            }
        }
        Ok(())
    }

    fn release(
        &self,
        trial: &mut Self,
        rule: &PairRule,
        edges: &[(Endpoint, Endpoint)],
        occupied: &mut [bool],
        frozen: &mut [bool],
        removed: &mut [bool],
    ) -> Result<()> {
        let n = trial.rng.binomial(edges.len(), rule.off);
        if n == 0 {
            return Ok(());
        }
        // The serial sampler draws from the original list and retries
        // duplicate picks. Do not reorder surviving bonds.
        let mut selected = vec![false; edges.len()];
        let mut pick = |rng: &mut crate::math::Rng| loop {
            let index = (edges.len() as f64 * rng.uniform()) as usize;
            if !selected[index] {
                selected[index] = true;
                break index;
            }
        };
        // Axial rules have no coupled draws. Both newly freed endpoints
        // would be frozen, so suppress both breaks before moving anything
        // when they would expose an existing cross-pair overlap.
        let mut staged = Vec::new();
        let mut cancel = Vec::new();
        if n > 1 && matches!(rule.kernel, crate::pair::Kernel::Fiber(_)) {
            cancel.resize(edges.len(), false);
            let ends = |k: usize| {
                let (i, j) = self.slots(edges[k].0, edges[k].1);
                if self.particles[i].matches(rule.reactants[0]) {
                    (i, j)
                } else {
                    (j, i)
                }
            };
            let close = |i: usize, j: usize| {
                let (a, b) = (
                    self.particles[i].contact_position(),
                    self.particles[j].contact_position(),
                );
                a[1..] == b[1..] && (a[0] - b[0]).abs() < rule.kernel.radius() * (1. - 1e-10)
            };
            for _ in 0..n {
                let k = pick(&mut trial.rng);
                let (a, b) = ends(k);
                for &previous in &staged {
                    let (c, d) = ends(previous);
                    if close(a, d) || close(c, b) {
                        cancel[k] = true;
                        cancel[previous] = true;
                    }
                }
                staged.push(k);
            }
        }
        for turn in 0..n {
            let index = if let Some(&k) = staged.get(turn) {
                if cancel[k] {
                    continue;
                }
                k
            } else {
                pick(&mut trial.rng)
            };
            let (i, j) = self.slots(edges[index].0, edges[index].1);
            // break_interaction.cpp shifts the first reactant by 1e-9 nm
            // away from contact along x. At a curved wall, keep the
            // original contact if the precision adjustment would leave it.
            let (a, b) = if self.particles[i].matches(rule.reactants[0]) {
                (i, j)
            } else {
                (j, i)
            };
            trial.log_change(
                Action::Break,
                [a, b].map(|k| Endpoint::new(self.particles[k].id.0, 0)),
            );
            let x = self.particles[a].center[0];
            let site = self.particles[a].contact_position();
            let dx = if site[0] > self.particles[b].contact_position()[0] {
                1e-9
            } else {
                -1e-9
            };
            let half = self.model.size[0] * 0.5;
            // A neighboring dimer may release later in the same step.
            // If the numerical nudge creates an overlap, leave this point
            // at contact. The sweep still rejects any genuine conflict.
            let shifted = [site[0] + dx, site[1], site[2]];
            let axial = [a, b]
                .iter()
                .any(|&k| self.model.templates[self.particles[k].kind].fiber);
            let blocked = axial
                && self.particles.iter().enumerate().any(|(other, p)| {
                    if other == a || other == b {
                        return false;
                    }
                    // Another product can use a different contact radius.
                    let rules = self.model.rules.pair.as_ref().expect("pair model");
                    rules.lookup(&self.particles[a], p).is_some_and(|neighbor| {
                        let sigma = neighbor.kernel.radius();
                        distance(site, p.contact_position()) >= sigma * (1. - 1e-10)
                            && distance(shifted, p.contact_position()) < sigma
                    })
                });
            let point = &mut trial.particles[a];
            point.center[0] = if blocked || (site[0] + dx).abs() > half && point.offsets[0][0] != 0.
            {
                x
            } else {
                (x + dx).clamp(-half, half)
            };
            if self
                .model
                .sphere_radius()
                .is_some_and(|r| !crate::sphere::inside(point, r))
            {
                point.center[0] = x;
            }
            if let Some(change) = &rule.coupling {
                // Draw immediately after each successful selection, including
                // the two deterministic endpoints of the probability range.
                if trial.rng.uniform() < change.chance {
                    let index = if self.particles[a].matches(change.source) {
                        a
                    } else {
                        b
                    };
                    let delta = match change.action {
                        ReleaseAction::Change(target) => {
                            trial.particles[index].states[change.source.site] = target;
                            1
                        }
                        ReleaseAction::Remove => {
                            removed[index] = true;
                            if self.model.serial_point_deletions() {
                                trial.sites.point_slots.retired.push(index);
                            }
                            -1
                        }
                    };
                    if let Some(label) = &change.observable {
                        crate::simulation::population::apply_delta(
                            &mut trial.sites.switches,
                            label,
                            delta,
                        )?;
                    }
                }
            }
            occupied[i] = false;
            occupied[j] = false;
            frozen[i] = true;
            frozen[j] = true;
        }
        Ok(())
    }

    // Each reverse rule samples its own population in declaration order.
    // Within a population the stable order is the order of association.
    fn release_groups(
        &self,
        trial: &mut Self,
        rules: &PairRules,
        occupied: &mut [bool],
        frozen: &mut [bool],
        removed: &mut [bool],
    ) -> Result<Vec<(Endpoint, Endpoint)>> {
        let edges = &self.complexes.dynamic_bonds;
        let mut groups = vec![Vec::new(); rules.entries.len()];
        for &(a, b) in edges {
            let (i, j) = self.slots(a, b);
            let index = rules
                .index(&self.particles[i], &self.particles[j])
                .expect("validated bond");
            groups[index].push((a, b));
        }
        for (rule, group) in rules.entries.iter().zip(groups) {
            if rule.reversible && !group.is_empty() {
                self.release(trial, rule, &group, occupied, frozen, removed)?;
            }
        }
        Ok(edges
            .iter()
            .copied()
            .filter(|(a, _)| occupied[self.slot(a.particle)])
            .collect())
    }

    fn candidates(
        &self,
        occupied: &[bool],
        cutoff: f64,
        search: impl FnOnce(&Self, f64, &[bool]) -> Result<Vec<crate::Contact>>,
    ) -> Result<Vec<Vec<Contact>>> {
        let rule = self.model.rules.pair.as_ref().expect("pair model");
        let mut contacts = search(self, cutoff, occupied)?;
        contacts.retain(|c| {
            let (i, j) = self.slots(c.a, c.b);
            !occupied[i]
                && !occupied[j]
                && rule
                    .lookup(&self.particles[i], &self.particles[j])
                    .is_some_and(|r| c.distance < r.kernel.cutoff())
        });
        crate::serial_order::order_points(
            &mut contacts,
            &self.particles,
            self.model.size,
            if self.model.serial_neighbors {
                rule.serial_width
            } else {
                cutoff
            },
            self.model.serial_neighbors,
            &self.sites.point_slots,
        );
        let mut lists = vec![Vec::new(); self.population()];
        for c in contacts {
            let (i, j) = self.slots(c.a, c.b);
            lists[i].push(c);
            lists[j].push(c);
        }
        Ok(lists)
    }

    pub(crate) fn move_pairs(
        &mut self,
        rules: &PairRules,
        mut frozen: Vec<bool>,
        search: impl FnOnce(&Self, f64, &[bool]) -> Result<Vec<crate::Contact>>,
        decide: Option<Batch<'_>>,
    ) -> Result<()> {
        // Stage all RNG draws and moves so a numerical error leaves a
        // checkpointable state with its original random stream.
        let mut trial = Self {
            model: self.model,
            iteration: self.iteration + 1,
            next_id: self.next_id,
            particles: self.stage_particles(),
            rng: self.rng.clone(),
            complexes: Complexes::default(),
            sites: crate::assembly::SiteState {
                rejected: self.sites.rejected,
                point_slots: self.sites.point_slots.clone(),
                switches: self.sites.switches.clone(),
                contact_counts: self.sites.contact_counts.clone(),
                ..Default::default()
            },
            removal_order: Vec::new(),
            time_origin: self.time_origin,
            bond_changes: Vec::new(),
            history: History::new(),
            associations: self.associations,
        };
        let release = crate::phases::measure("dissociation_state");
        let mut occupied = self.bound_points();
        let mut removed = vec![false; self.population()];
        for &i in &self.sites.point_slots.retired {
            removed[i] = true;
            frozen[i] = true;
        }
        let mut retained =
            self.release_groups(&mut trial, rules, &mut occupied, &mut frozen, &mut removed)?;
        for (busy, dead) in occupied.iter_mut().zip(&removed) {
            *busy |= *dead;
        }
        if !rules.population.sources.is_empty() {
            let first = trial.population();
            trial.create_free_points(rules, &mut occupied)?;
            // New points are stationary in their creation step. Keep their
            // initial positions on the staged pre-motion side of the sweep.
            self.particles.extend_from_slice(&trial.particles[first..]);
            frozen.resize(trial.population(), true);
            removed.resize(trial.population(), false);
        }
        // At most one transition per free particle, in slot order. Even
        // a zero independent rate consumes a draw. Newly released sites
        // have already had their chance to change during dissociation.
        // A free change spends the motion proposal, but the new state
        // can still bind during this visit (#273). Keep dissociation
        // and creation in the separate, already frozen set.
        let mut changed = vec![];
        if !rules.free_changes.is_empty() {
            changed.resize(trial.particles.len(), false);
            for rank in 0..trial.particles.len() {
                let i = trial.sites.point_slots.slot(rank);
                if occupied[i] || frozen[i] {
                    continue;
                }
                let p = &mut trial.particles[i];
                if let Some(change) = rules.free_changes.get(&(p.kind, p.states[0])) {
                    if trial.rng.uniform() < change.free_probability {
                        let ReleaseAction::Change(target) = change.action else {
                            return Err("expected a free state change".into());
                        };
                        p.states[0] = target;
                        changed[i] = true;
                        if let Some(label) = &change.observable {
                            crate::simulation::population::apply_delta(
                                &mut trial.sites.switches,
                                label,
                                1,
                            )?;
                        }
                    }
                }
            }
        }
        // The staged graph is empty. The occupancy mask excludes retained
        // dimers, while both released sites take part in zero-rate visits.
        drop(release);
        let finding = crate::phases::measure("candidates");
        let candidates = trial.candidates(&occupied, rules.cutoff, search)?;
        drop(finding);
        let selection = crate::phases::measure("binding");

        // The first endpoint of a candidate can be visited only before
        // either participant moves. If another contact wins, its unused
        // reply is discarded without consuming any additional draws.
        let mut switched = Vec::new();
        // A selected contact spends both visits without forming a bond.
        // Its sites remain free obstacles for later contacts in this scan.
        let mut contact_sites = Vec::new();
        // A free state change may select another channel for this same
        // pair. Survival is conditional on the old absorbing boundary.
        // Retain it for rate changes, never across a change of radius.
        let previous = |i: usize, j: usize, radius: f64| {
            let a = &self.particles[i];
            let b = &self.particles[j];
            let prior = self.history.get(&(a.id, b.id)).copied()?;
            if !changed.is_empty() && (changed[i] || changed[j]) {
                let source = rules.history_index(a, b)?;
                if rules.entries[source].kernel.radius() != radius {
                    return None;
                }
            }
            Some(prior)
        };
        let mut prepared = BTreeMap::new();
        let mut resolve = None;
        if let Some(batch) = decide {
            resolve = batch.resolve;
            let mut jobs = Vec::new();
            for (slot, contacts) in candidates.iter().enumerate() {
                for c in contacts {
                    let (i, j) = self.slots(c.a, c.b);
                    if i != slot || frozen[i] || frozen[j] {
                        continue;
                    }
                    let index = rules
                        .index(&trial.particles[i], &trial.particles[j])
                        .expect("candidate pair");
                    let prior = previous(i, j, rules.entries[index].kernel.radius());
                    // The ordinary batch encodes the current kernel.
                    // Evaluate a switch across rates here so even the
                    // high-probability survival uses the previous kernel.
                    if matches!(rules.entries[index].kernel, crate::pair::Kernel::Bulk(k)
                        if prior.is_some_and(|e| e.kernel != Some(k)) && rules.contact_switches())
                    {
                        continue;
                    }
                    if batch.competing
                        || (contacts.len() == 1
                            && candidates[j].len() == 1
                            && matches!(&rules.entries[index].kernel,crate::pair::Kernel::Bulk(k)
                            if prior.is_none_or(|e|e.kernel==Some(*k))))
                    {
                        jobs.push((index, *c, prior));
                    }
                }
            }
            let answers = (batch.evaluate)(&jobs)?;
            if answers.len() != jobs.len() {
                return Err("incomplete contact batch".into());
            }
            for ((_, c, _), answer) in jobs.into_iter().zip(answers) {
                if let Evaluation::Ready(value) = answer {
                    prepared.insert((c.a.particle, c.b.particle), value);
                }
            }
        }

        // A selected but canceled association consumes this visit without
        // clearing the peer's probability or proposing a Brownian move.
        let mut declined = std::collections::BTreeSet::new();
        // EXEs/nerdss.cpp visits particles in slot order after discovering
        // candidates in cell order. The first member moves an existing dimer.
        for rank in 0..candidates.len() {
            let slot = self.sites.point_slots.slot(rank);
            let contacts = &candidates[slot];
            let first = |i, j| {
                self.sites
                    .point_slots
                    .rank(i)
                    .min(self.sites.point_slots.rank(j))
                    == rank
                    || declined.contains(&if i == slot { j } else { i })
            };
            if occupied[slot] {
                if !frozen[slot] {
                    let a = Endpoint::new(self.particles[slot].id.0, 0);
                    let b = self.partner(a).expect("occupied site has a partner");
                    let (_, j) = self.slots(a, b);
                    crate::rigid::propagate(
                        self.model,
                        &mut trial.particles,
                        &[slot, j],
                        &mut trial.rng,
                    )?;
                    frozen[slot] = true;
                    frozen[j] = true;
                }
                continue;
            }
            // Preview the same variates on a private stream. Only the
            // visited prefix advances the live stream. Deferred kernels
            // and the debug override still use the ordinary serial scan.
            let mut remote = None;
            if let Some(choose) = resolve
                .as_mut()
                .filter(|_| contacts.len() > 1 && !self.model.force_assoc)
            {
                let mut rng = trial.rng.clone();
                let mut preview = crate::selection::Selection::<()>::new(false);
                let mut active = 0;
                let mut rows = Vec::with_capacity(contacts.len());
                for c in contacts {
                    let (i, j) = self.slots(c.a, c.b);
                    let probability = if !first(i, j) || frozen[i] || frozen[j] {
                        0.
                    } else if let Some(event) = prepared.get(&(c.a.particle, c.b.particle)) {
                        active += usize::from(event.is_some());
                        event.map_or(0., Encounter::probability)
                    } else {
                        break;
                    };
                    rows.push((probability, preview.draw(&mut rng)));
                }
                if active >= 2 && rows.len() == contacts.len() {
                    remote = Some(choose(slot, &rows)?);
                }
            }
            let mut scan = crate::selection::Selection::new(self.model.force_assoc);
            for (position, c) in contacts.iter().enumerate() {
                let (i, j) = self.slots(c.a, c.b);
                // A visited or freshly released site consumes a draw even
                // though its probability has been cleared.
                if !first(i, j) || frozen[i] || frozen[j] {
                    scan.skip(&mut trial.rng);
                    continue;
                }
                let draw = scan.draw(&mut trial.rng);
                let key = (c.a.particle, c.b.particle);
                let rule = rules
                    .lookup(&trial.particles[i], &trial.particles[j])
                    .expect("candidate pair");
                let kernel = &rule.kernel;
                let mut prior = previous(i, j, kernel.radius());
                // On the first step after a rate update the serial solver
                // uses the new density ratio with the old survival probability.
                // The overlay cannot change diffusion, geometry or dt.
                if self.model.before_rates.is_some() && !rules.contact_switches() {
                    if let (Some(e), crate::pair::Kernel::Bulk(k)) = (&mut prior, kernel) {
                        e.kernel = Some(*k);
                    }
                }
                let event = if let Some(event) = prepared.remove(&key) {
                    Ok(event)
                } else {
                    kernel.selection_encounter(c.distance, prior)
                };
                let Some(event) =
                    event.map_err(|e| format!("step {} pair {key:?}: {e}", self.iteration + 1))?
                else {
                    continue;
                };
                let probability = event.probability();
                let choice = (c, i, j, rule, event);
                let stop = if let Some(winner) = remote {
                    if winner == Some(position) {
                        scan.picked = Some(choice);
                        true
                    } else {
                        false
                    }
                } else {
                    scan.consider(
                        choice,
                        probability,
                        if probability == 1. { 0. } else { draw },
                    )
                };
                if stop {
                    break;
                }
                trial.history.insert(key, event);
            }
            if let Some((c, i, j, rule, event)) = scan.picked {
                let radius = rule.kernel.radius();
                if let Some(target) = rule.state_product {
                    if contact_sites.is_empty() {
                        contact_sites.resize(occupied.len(), false);
                    }
                    trial.switch_position(i, j, c.distance, radius);
                    let k = if trial.particles[i].kind == target.kind {
                        i
                    } else {
                        j
                    };
                    let old = trial.particles[k].states[0];
                    trial.particles[k].states[0] = target.state.expect("compiled target state");
                    // Switching can expose a new site to a third free
                    // particle. Do not commit a conflicting geometry.
                    let conflict = [i, j].iter().any(|&a| {
                        let p = &trial.particles[a];
                        trial.particles.iter().enumerate().any(|(b, q)| {
                            a != b
                                && (!occupied[b] || contact_sites[b])
                                && rules.lookup(p, q).is_some_and(|r| {
                                    r.kernel.overlaps(distance(
                                        p.contact_position(),
                                        q.contact_position(),
                                    ))
                                })
                        })
                    });
                    if conflict {
                        trial.particles[k].states[0] = old;
                        for t in [i, j] {
                            trial.particles[t].center = self.particles[t].center;
                        }
                    } else if let Some(label) = &rule.observable {
                        let count = trial
                            .sites
                            .contact_counts
                            .get_mut(label)
                            .expect("known contact observable");
                        *count = count
                            .checked_add(if rule.reverse_switch { -1 } else { 1 })
                            .ok_or("contact observable limit reached")?;
                    }
                    // End both visits. A free recovery before the next
                    // scan can reactivate this same contact (#448).
                    if event.probability() < 1.
                        && rules
                            .history_index(&trial.particles[i], &trial.particles[j])
                            .is_some_and(|next| rules.entries[next].kernel.radius() == radius)
                    {
                        switched.push(((c.a.particle, c.b.particle), event));
                    }
                    for t in [i, j] {
                        frozen[t] = true;
                        occupied[t] = true;
                        contact_sites[t] = true;
                    }
                    continue;
                }
                let before = [trial.particles[i].center, trial.particles[j].center];
                trial.join(i, j, c.distance, radius);
                let others = self
                    .particles
                    .iter()
                    .enumerate()
                    .filter(|(k, _)| *k != i && *k != j && !removed[*k])
                    .map(|(k, p)| {
                        // Earlier successful captures are committed. Brownian
                        // proposals are still staged until the free sweep.
                        let center = if occupied[k] && frozen[k] && !self.complexes.linked(p.id) {
                            trial.particles[k].center
                        } else {
                            p.center
                        };
                        (p.kind, center)
                    });
                if let Some(bin) = self.model.point_rejection(
                    [trial.particles[i].kind, trial.particles[j].kind],
                    before,
                    [trial.particles[i].center, trial.particles[j].center],
                    others,
                ) {
                    trial.particles[i].center = before[0];
                    trial.particles[j].center = before[1];
                    trial.sites.rejected[bin] = trial.sites.rejected[bin]
                        .checked_add(1)
                        .ok_or("point rejection count overflow")?;
                    if event.probability() < 1. {
                        trial.history.insert((c.a.particle, c.b.particle), event);
                    }
                    declined.insert(slot);
                    continue;
                }
                trial.associations.total = trial
                    .associations
                    .total
                    .checked_add(1)
                    .ok_or("association counter overflow")?;
                trial.associations.dimers[rule.dimer_class(&self.model.templates)] += 1;
                retained.push((c.a, c.b));
                let ends = if trial.particles[i].matches(rule.reactants[0]) {
                    [c.a, c.b]
                } else {
                    [c.b, c.a]
                };
                trial.log_change(Action::Bond, ends);
                occupied[i] = true;
                occupied[j] = true;
                frozen[i] = true;
                frozen[j] = true;
            }
            if !changed.is_empty() {
                frozen[slot] |= changed[slot];
            }
            if !frozen[slot] {
                trial.propose(slot)?;
            }
        }
        trial
            .history
            .retain(|(a, b), _| !occupied[self.slot(*a)] && !occupied[self.slot(*b)]);
        trial.history.extend(switched);
        for slot in declined {
            frozen[slot] = true;
        }
        trial.complexes = Complexes::build(self.model, &trial.particles, retained)?;
        drop(selection);
        let moving = crate::phases::measure("move_sweep");
        trial.sweep(self, &candidates, &frozen, &mut removed)?;
        drop(moving);
        let tables = self.model.point_transitions();
        let unchanged = trial.bond_changes.is_empty() && !removed.contains(&true);
        if tables && !unchanged {
            trial.record_point_changes(self)?;
        }
        trial.sites.point_slots.finish(&removed)?;
        trial.compact_points(&removed)?;
        if tables && unchanged {
            trial.sites.transitions = std::mem::take(&mut self.sites.transitions);
            for table in trial.sites.transitions.0.iter_mut().flatten() {
                table.clocks.resize(trial.particles.len(), trial.iteration);
            }
        }
        self.commit_trial(trial);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Model;

    fn contact(model: &Model, seed: u32) -> Simulation<'_> {
        let mut sim = Simulation::new(model, seed).unwrap();
        if model.is_mixed() {
            let z = -model.size[2] * 0.5;
            sim.particles[0].center = [0., 0., z + 2.];
            sim.particles[1].center = [0., 0., z];
            return sim;
        }
        let z = if model.is_planar() {
            -model.size[2] * 0.5
        } else {
            0.
        };
        sim.particles[0].center = [-1., 0., z];
        sim.particles[1].center = [1., 0., z];
        sim
    }

    #[test]
    fn two_contact_changes_keep_the_first_free_obstacle() {
        let case = "tests/fixtures/point_types/crowded";
        let m = Model::load(format!("{case}/model.inp")).unwrap();
        let mut sim = Simulation::with_coordinates(&m, 1, format!("{case}/coords")).unwrap();
        sim.step().unwrap();
        sim.step().unwrap();
        let before = sim.clone();
        sim.step().unwrap();
        // In the third scan A0 and B5 move to contact. The proposal for
        // A1 and B6 would leave only 0.823 nm between A1 and B5 (#395).
        assert_eq!(before.sites.contact_counts["net"], 1);
        assert_eq!(sim.sites.contact_counts["net"], 0);
        assert_eq!(sim.particles[0].states[0], 0);
        assert_ne!(sim.particles[5].center, before.particles[5].center);
        for i in [1, 6] {
            assert_eq!(sim.particles[i].states, before.particles[i].states);
            assert_eq!(sim.particles[i].center, before.particles[i].center);
        }
        for (left, right) in [(0, 5), (1, 6)] {
            let event = sim.history[&(ParticleId(left), ParticleId(right))];
            let distance = distance(
                before.particles[left as usize].center,
                before.particles[right as usize].center,
            );
            assert_eq!(event.distance(), distance);
        }
        sim.validate_pairs().unwrap();
    }

    #[test]
    fn free_state_draws_follow_the_tail_after_a_point_removal() {
        for serial in [false, true] {
            let mut model = Model::load("tests/fixtures/point_types/remove_change.inp").unwrap();
            if serial {
                model = model.with_serial_neighbors().unwrap();
            }
            let mut distinct = 0;
            for seed in 1..=64 {
                let mut sim = Simulation::new(&model, seed).unwrap();
                sim.step().unwrap();
                assert_eq!(sim.population(), 2);
                assert_eq!(sim.sites.point_slots.slot(0), usize::from(serial));
                assert_eq!(sim.particles[0].id.0, 1);
                assert_eq!(sim.particles[1].id.0, 2);
                if sim.particles.iter().any(|p| p.states[0] != 0) {
                    continue;
                }
                // B is gone, so its empty removal pool takes no draws.
                // Both remaining A sites have a 50% free transition.
                let mut stream = sim.rng.clone();
                let mut states =
                    std::array::from_fn::<_, 2, _>(|_| usize::from(stream.uniform() < 0.5));
                distinct += usize::from(states[0] != states[1]);
                if serial {
                    states.reverse();
                }
                let saved = sim.snapshot();
                let mut restored = Simulation::decode(&model, &saved).unwrap();
                sim.step().unwrap();
                restored.step().unwrap();
                assert_eq!(sim.snapshot(), restored.snapshot());
                assert_eq!(
                    [sim.particles[0].states[0], sim.particles[1].states[0]],
                    states,
                    "serial={serial}, seed={seed}"
                );
            }
            assert!(distinct > 0);
        }
    }

    #[test]
    fn point_retries_use_six_normals_even_with_rotation() {
        let mut m = Model::load("tests/fixtures/pair/short.inp").unwrap();
        for dr in [0., 0.1] {
            for t in &mut m.templates {
                t.dr = [dr; 3];
            }
            let original = contact(&m, 207);
            let mut trial = original.clone();
            let mut stream = original.rng.clone();
            for i in [0, 1, 1, 0, 1] {
                let d = m.templates[trial.particles[i].kind].d;
                let delta = stream.displacement(d, m.dt);
                stream.displacement([1.; 3], m.dt);
                trial.retry_point(&original, i).unwrap();
                assert_eq!(trial.rng.next, stream.next);
                assert_eq!(trial.rng.words, stream.words);
                let start = original.particles[i].center;
                assert_eq!(
                    trial.particles[i].center,
                    std::array::from_fn(|j| start[j] + delta[j])
                );
            }
        }
    }

    #[test]
    fn mixed_added_partner_uses_projection_only_for_bound_serial_candidates() {
        for (serial, bound) in [(false, true), (true, false), (true, true)] {
            let mut model = Model::load("tests/fixtures/mixed_add/model.inp").unwrap();
            model.templates[1].copies = 2;
            model.templates[1].groups[0].0 = 2;
            if serial {
                model = model.with_serial_neighbors().unwrap();
            }
            let mut before = contact(&model, 17);
            before.particles[2].center = [3., 0., -5.];
            let cutoff = model.rules.pair.as_ref().unwrap().cutoff;
            let candidates = before
                .candidates(&[false; 3], cutoff, Simulation::free_pair_contacts)
                .unwrap();
            assert_eq!(candidates[2].len(), 1);
            let mut trial = before.clone();
            if bound {
                trial.complexes = Complexes::build(
                    &model,
                    &trial.particles,
                    [(Endpoint::new(0, 0), Endpoint::new(1, 0))],
                )
                .unwrap();
            }
            let proposed = [1.5, 0., -5.];
            trial.particles[2].center = proposed;
            trial
                .sweep(&before, &candidates, &[true, true, false], &mut [false; 3])
                .unwrap();
            assert_eq!(trial.particles[2].center != proposed, serial && bound);
            assert_eq!(trial.rng.next != before.rng.next, serial && bound);
            assert_eq!(trial.particles[0].center, before.particles[0].center);
            trial.validate_pairs().unwrap();
        }
    }

    #[test]
    fn serial_grid_width_keeps_the_full_axial_range_for_native_search() {
        for serial in [false, true] {
            let mut model = Model::load("tests/fixtures/fiber/model.inp").unwrap();
            model.size = [128., 16., 8.];
            if serial {
                model = model.with_serial_neighbors().unwrap();
            }
            let rules = model.rules.pair.as_ref().unwrap();
            assert!((rules.serial_width - 10.48528137423857).abs() < 1e-12);
            assert!(rules.cutoff > 13.3);
            let mut sim = contact(&model, 7);
            // After adding the second batch in #215 these points are two
            // serial cells apart, but within the axial encounter radius.
            sim.particles[0].center = [20.3412, 0., 0.];
            sim.particles[1].center = [32.3565, 0., 0.];
            let lists = sim
                .candidates(&[false; 2], rules.cutoff, Simulation::free_pair_contacts)
                .unwrap();
            assert!(lists.iter().all(|list| list.len() == usize::from(!serial)));
        }
    }

    #[test]
    fn planar_cluster_redraws_the_prefix_once_and_keeps_committed_points_fixed() {
        let mut model = Model::load(
            "../sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_2D/parms2D.inp",
        )
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
        model.cluster_overlap = true;
        for (template, count) in model.templates.iter_mut().zip([1, 2]) {
            template.copies = count;
            template.groups[0].0 = count;
        }
        let mut before = Simulation::new(&model, 123).unwrap();
        for (particle, x) in before.particles.iter_mut().zip([0., -5., 5.]) {
            particle.center = [x, 0., -5.];
        }
        let cutoff = model.rules.pair.as_ref().unwrap().cutoff;
        let lists = before
            .candidates(&[false; 3], cutoff, Simulation::free_pair_contacts)
            .unwrap();
        assert_eq!(lists[0].len(), 2);
        let peer = |c: &Contact| {
            let (i, j) = before.slots(c.a, c.b);
            i.max(j)
        };
        let (first, second) = (peer(&lists[0][0]), peer(&lists[0][1]));
        for fixed in [false, true] {
            let mut trial = before.clone();
            let mut frozen = [false; 3];
            frozen[first] = fixed;
            // Only the second edge collides. Its prefix includes the
            // first neighbor, even though that proposal was clear.
            trial.particles[second].center[0] = 0.5;
            let mut expected = before.clone();
            for i in [0, first, second] {
                if !frozen[i] {
                    expected.retry_point(&before, i).unwrap();
                }
            }
            expected.validate_pairs().unwrap();
            trial
                .sweep(&before, &lists, &frozen, &mut [false; 3])
                .unwrap();
            for (a, b) in trial.particles.iter().zip(expected.particles.iter()) {
                assert_eq!(a.center, b.center);
            }
            assert_eq!(trial.rng.next, expected.rng.next);
            assert_eq!(trial.rng.words, expected.rng.words);
            trial.validate_pairs().unwrap();
        }
    }

    #[test]
    fn staged_particles_follow_population_edits_and_retain_no_old_state() {
        let model = Model::load("tests/fixtures/pair/short.inp").unwrap();
        let mut sim = contact(&model, 123);
        let mut next = sim.clone();
        next.particles.remove(0);
        next.particles[0].id = ParticleId(7);
        next.particles[0].center = [2., 1., 0.];
        next.particles[0].offsets = vec![[1.; 3], [2.; 3]];
        next.particles[0].states = vec![1, 2];
        sim.commit_trial(next);
        let staged = sim.stage_particles();
        assert_eq!(staged.len(), 1);
        assert_eq!(staged[0].id, ParticleId(7));
        assert_eq!(staged[0].kind, 1);
        assert_eq!(staged[0].center, [2., 1., 0.]);
        assert_eq!(staged[0].offsets, [[1.; 3], [2.; 3]]);
        assert_eq!(staged[0].states, [1, 2]);
        sim.commit_trial(contact(&model, 123));
        let restored = sim.stage_particles();
        assert_eq!(restored.len(), 2);
        assert_eq!(restored[0].kind, 0);
        assert_eq!(restored[0].states, [0]);
        assert_eq!(restored[1].id, ParticleId(1));
    }

    #[test]
    fn free_point_grid_matches_filtering_after_all_site_search() {
        let model = Model::load(
            "../sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_2D/parms2D.inp",
        )
        .unwrap();
        let mut sim = Simulation::new(&model, 17).unwrap();
        let rules = model.rules.pair.as_ref().unwrap();
        let mut full = sim.clone();
        for _ in 0..8 {
            sim.step().unwrap();
            full.step_pair(rules, |s, r, _| s.nearby_sites(r)).unwrap();
            assert_eq!(sim.snapshot(), full.snapshot());
        }
        let mut busy = sim.bound_points();
        assert!(busy.contains(&true));
        for (i, p) in sim.particles.iter().enumerate() {
            assert_eq!(busy[i], sim.complexes.linked(p.id));
        }
        // Include a retired slot as well as the retained dimers.
        busy[0] = true;
        let mut expected = sim.nearby_sites(rules.cutoff).unwrap();
        expected.retain(|c| !busy[sim.slot(c.a.particle)] && !busy[sim.slot(c.b.particle)]);
        assert!(!expected.is_empty());
        assert_eq!(
            sim.free_pair_contacts(rules.cutoff, &busy).unwrap(),
            expected
        );
    }

    #[test]
    fn serial_grid_width_includes_the_stationary_planar_axis() {
        let model = Model::load(
            "../sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_2D/parms2D.inp",
        )
        .unwrap();
        let rules = model.rules.pair.as_ref().unwrap();
        assert!((rules.serial_width - (2. + 3. * 1.6_f64.sqrt())).abs() < 1e-12);
        assert!(rules.cutoff > rules.serial_width);
    }

    #[test]
    fn exhausted_sweep_restores_free_centers() {
        let model = Model::load("tests/fixtures/pair/short.inp").unwrap();
        let mut narrow = Model::load("tests/fixtures/pair/short.inp").unwrap();
        narrow.size = [2., 1e-6, 1e-6];
        // The exact endpoints fit, but all random proposals in this thin
        // box are too close. Start from a prescribed valid configuration.
        let mut before = contact(&model, 123);
        let mut trial = contact(&model, 123);
        before.model = &narrow;
        trial.model = &narrow;
        trial.particles[0].center = [0.; 3];
        let candidates = before
            .candidates(&[false; 2], 3., Simulation::free_pair_contacts)
            .unwrap();
        let mut expected = trial.rng.clone();
        // Ten rounds at the first point redraw both. At the second point
        // only that point can be redrawn, for a total of 30 new moves.
        for _ in 0..30 {
            expected.displacement([20.; 3], 0.1);
            expected.discard_retry_axes(false);
        }
        trial
            .sweep(&before, &candidates, &[false; 2], &mut [false; 2])
            .unwrap();
        assert_eq!(trial.rng.next, expected.next);
        assert_eq!(trial.rng.words, expected.words);
        for (a, b) in trial.particles.iter().zip(before.particles) {
            assert_eq!(a.center, b.center);
        }
        trial.validate_pairs().unwrap();
    }

    #[test]
    fn frozen_overlapping_releases_restore_previous_bonds() {
        let mut model = Model::load("tests/fixtures/pair/short.inp").unwrap();
        for t in &mut model.templates {
            t.copies = 2;
            t.groups[0].0 = 2;
        }
        model.bond_log = true;
        model.rules.pair.as_mut().unwrap().entries[0].off = 1.;
        let mut sim = Simulation::new(&model, 123).unwrap();
        for (p, x) in sim.particles.iter_mut().zip([-1., 1.5, 1., -0.5]) {
            p.center = [x, 0., 0.];
        }
        let edges = [
            (Endpoint::new(1, 0), Endpoint::new(3, 0)),
            (Endpoint::new(0, 0), Endpoint::new(2, 0)),
        ];
        sim.complexes = Complexes::build(&model, &sim.particles, edges).unwrap();
        sim.validate_pairs().unwrap();
        sim.step().unwrap();
        assert_eq!(sim.complexes.dynamic_bonds, edges);
        assert!(sim.bond_changes.is_empty());
        assert_eq!(sim.iteration(), 1);
        sim.validate_pairs().unwrap();
    }

    #[test]
    fn unequal_diffusivities_preserve_center_of_diffusion() {
        let mut model = Model::load("tests/fixtures/pair/short.inp").unwrap();
        model.templates[0].d = [10.; 3];
        model.templates[1].d = [30.; 3];
        let mut sim = contact(&model, 1);
        sim.particles[0].center = [-3., 0., 0.];
        sim.join(0, 1, 4., 2.);
        assert_eq!(sim.particles[0].center, [-2.5, 0., 0.]);
        assert_eq!(sim.particles[1].center, [-0.5, 0., 0.]);
    }

    #[test]
    fn numerical_error_does_not_advance_rng_or_state() {
        let model = Model::load("tests/fixtures/pair/short.inp").unwrap();
        let mut sim = contact(&model, 123);
        let kernel = &model.rules.pair.as_ref().unwrap().entries[0].kernel;
        // A previous event with zero survival cannot be reweighted.
        let old = Encounter::transferred(kernel, 2., 1., 2.7).unwrap();
        sim.history.insert((ParticleId(0), ParticleId(1)), old);
        let before = sim.snapshot();
        assert!(sim
            .step()
            .unwrap_err()
            .contains("invalid survival probability"));
        assert_eq!(sim.snapshot(), before);
    }

    #[test]
    fn certain_contact_consumes_a_draw_and_retires_the_history() {
        let model = Model::load("tests/fixtures/pair/short.inp").unwrap();
        let mut sim = contact(&model, 123);
        let kernel = &model.rules.pair.as_ref().unwrap().entries[0].kernel;
        let old = kernel.weighted(2., 2.7).unwrap();
        assert!(old.probability() < 1.);
        assert!(kernel.encounter(2., Some(old)).is_err());
        sim.history.insert((ParticleId(0), ParticleId(1)), old);
        let mut expected = sim.rng.clone();
        crate::selection::Selection::<()>::new(false).draw(&mut expected);
        sim.step().unwrap();
        assert_eq!(sim.association_count(), 1);
        assert!(sim.history.is_empty());
        assert_eq!(sim.rng.uniform(), expected.uniform());
    }

    #[test]
    fn symmetric_contact_reference() {
        let model = Model::load("tests/fixtures/symmetric/short.inp").unwrap();
        let rule = &model.rules.pair.as_ref().unwrap().entries[0];
        // C++ passocF with effective k=2*494.095, D=40 and sigma=2.
        let p = rule
            .kernel
            .encounter(2., None)
            .unwrap()
            .unwrap()
            .probability();
        assert!((p - 0.36819736011401283).abs() < 1e-14);
    }

    #[test]
    #[ignore = "PBS only, 8192 seeds per model"]
    fn contact_ensemble() {
        for name in ["pair", "symmetric"] {
            println!("model {name}");
            check_ensemble(
                Model::load(format!("tests/fixtures/{name}/short.inp")).unwrap(),
                0.36819736011401283,
            );
        }
    }

    #[test]
    #[ignore = "PBS only, 8192 seeds"]
    fn planar_ensemble() {
        let mut model = Model::load(
            "../sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_2D/parms2D.inp",
        )
        .unwrap();
        for t in &mut model.templates {
            t.copies = 1;
            t.groups[0].0 = 1;
        }
        check_ensemble(model, 0.59239687293);
    }

    fn mixed_model() -> Model {
        let mut model = Model::load(
            "../sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_3Dto2D/parms3dto2d.inp",
        )
        .unwrap();
        for t in &mut model.templates {
            t.copies = 1;
            t.groups[0].0 = 1;
        }
        model
    }
    #[test]
    fn mixed_projection_and_contact_probability() {
        let model = mixed_model();
        let k = &model.rules.pair.as_ref().unwrap().entries[0].kernel;
        let p = k.encounter(2., None).unwrap().unwrap().probability();
        // At contact, k/(k+kd) * (1 - exp(b*b) erfc(b)), with k=484.82,
        // kd=4 pi (40+4/3) 2 and b=(1+k/kd) sqrt((40+4/3) dt) / 2.
        assert!((p - 0.2153972040464824).abs() < 1e-14);
        for (i, j) in [(0, 1), (1, 0)] {
            let mut sim = contact(&model, 1);
            sim.particles[0].center = [3., 0., -496.];
            sim.join(i, j, 5., 2.);
            let [a, b] = [sim.particles[0].center, sim.particles[1].center];
            assert_eq!(b[2], -500.);
            assert_eq!(a[2], -498.4);
            assert!((a[0] - b[0] - 1.2).abs() < 1e-12);
            assert!((distance(a, b) - 2.).abs() < 1e-12);
            sim.particles[1].center[2] += 0.1;
            assert!(sim.validate_pairs().unwrap_err().contains("membrane plane"));
        }
    }
    #[test]
    #[ignore = "PBS only, 8192 seeds"]
    fn mixed_ensemble() {
        check_ensemble(mixed_model(), 0.2153972040464824);
    }
    fn check_ensemble(mut model: Model, expected: f64) {
        // A deliberately observable release probability for bound samples.
        model.rules.pair.as_mut().unwrap().entries[0].off = 0.5;
        let mut count = 0;
        let mut released = 0;
        for seed in 1..=8192 {
            let mut sim = contact(&model, seed);
            sim.step().unwrap();
            if sim.links().count() == 1 {
                count += 1;
                sim.step().unwrap();
                released += usize::from(sim.links().count() == 0);
            }
        }
        let check = |label: &str, k: usize, n: usize, p: f64| {
            let observed = k as f64 / n as f64;
            println!("{label} {k}/{n} = {observed:.8}, expected {p:.8}");
            assert!((observed - p).abs() < 6. * (p * (1. - p) / n as f64).sqrt());
        };
        check("contact", count, 8192, expected);
        check("release", released, count, 0.5);
    }
    #[test]
    #[ignore = "PBS only, independent coupled release statistics"]
    fn coupled_release_ensemble() {
        let mut model =
            Model::load("../sample_inputs/VALIDATE_SUITE/michaelis_menten/michaelis.inp").unwrap();
        for template in &mut model.templates {
            template.copies = 1;
            template.groups[0].0 = 1;
        }
        // Accelerate time while keeping the two original release rates.
        let rule = &mut model.rules.pair.as_mut().unwrap().entries[0];
        assert!((rule.off - (1. - (-4e-6_f64).exp())).abs() < 1e-16);
        assert_eq!(rule.coupling.as_ref().unwrap().chance, 0.75);
        rule.off = 0.5;
        let mut released = 0;
        let mut converted = 0;
        for seed in 1..=8192 {
            let mut sim = Simulation::new(&model, seed).unwrap();
            sim.particles[0].center = [-0.5, 0., 0.];
            sim.particles[1].center = [0.5, 0., 0.];
            sim.complexes = Complexes::build(
                &model,
                &sim.particles,
                [(Endpoint::new(0, 0), Endpoint::new(1, 0))],
            )
            .unwrap();
            sim.step().unwrap();
            let bound = sim.complexes.len();
            let state = sim.particles[0].states[0];
            assert!(state + bound <= 1);
            released += 1 - bound;
            converted += state;
        }
        for (hits, n, p) in [(released, 8192, 0.5), (converted, released, 0.75)] {
            let observed = hits as f64 / n as f64;
            eprintln!("coupled {hits}/{n} = {observed:.8}, expected {p:.8}");
            assert!((observed - p).abs() < 6. * (p * (1. - p) / n as f64).sqrt());
        }
    }
}
