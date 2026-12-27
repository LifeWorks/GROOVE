//! Population edits for point models. Preserve survivor order and never
//! reuse an ID. All edits run on a staged simulation, including RNG draws.
mod slots;
use crate::{
    complex::Complexes,
    reaction::{Birth, PairRules, Parent},
    simulation::{population::apply_delta, Particle},
    spatial::distance,
    Endpoint, ParticleId, Result, Simulation,
};
pub(crate) use slots::PointSlots;

// Point models keep IDs sorted, so deleting the first particle never
// requires allocating an index proportional to the total number of births.
pub(crate) fn point_slot(points: &[Particle], id: ParticleId) -> Option<usize> {
    if let Ok(i) = usize::try_from(id.0) {
        if points.get(i).is_some_and(|p| p.id == id) {
            return Some(i);
        }
    }
    points.binary_search_by_key(&id, |p| p.id).ok()
}

impl Birth {
    // The same placement stream is used with and without contact rules.
    // A contact model also rejects sites inside another free partner's radius.
    pub(crate) fn place(
        &self,
        model: &crate::Model,
        id: ParticleId,
        center: [f64; 3],
        rng: &mut crate::math::Rng,
        allowed: impl Fn(&Particle) -> bool,
    ) -> Result<Particle> {
        self.place_with(model, id, center, || rng.uniform(), allowed)
    }

    pub(crate) fn place_with(
        &self,
        model: &crate::Model,
        id: ParticleId,
        center: [f64; 3],
        mut uniform: impl FnMut() -> f64,
        allowed: impl Fn(&Particle) -> bool,
    ) -> Result<Particle> {
        let mut child = Particle {
            id,
            kind: self.child.kind,
            center: [0.; 3],
            offsets: vec![[0.; 3]],
            states: vec![self.child.state.unwrap_or(0)],
        };
        for _ in 0..1024 {
            let (sin, cos) = (uniform() * std::f64::consts::TAU).sin_cos();
            let (r, z) = (uniform() * 2. - 1.).acos().sin_cos();
            let direction = [cos * r, sin * r, z];
            child.center = std::array::from_fn(|i| center[i] + self.radius * direction[i]);
            if child.inside(model.size)
                && model
                    .sphere_radius()
                    .is_none_or(|r| crate::sphere::inside(&child, r))
                && allowed(&child)
            {
                return Ok(child);
            }
        }
        Err("failed to place a child after 1024 trials".into())
    }
}

impl Simulation<'_> {
    pub(crate) fn slot(&self, id: ParticleId) -> usize {
        point_slot(&self.particles, id).expect("validated point endpoint")
    }

    pub(crate) fn validate_population(&self, rules: &PairRules) -> Result<()> {
        let mut live = self.particles.iter().peekable();
        let mut first = 0u64;
        // Births can precede an addition or fall between two additions.
        // Each added block has fixed counts and consecutive fresh IDs.
        let batches = if !rules.population.has_births() {
            Vec::new()
        } else {
            self.model.point_batches().collect::<Vec<_>>()
        };
        let original = batches
            .last()
            .map_or(self.model.templates.len(), |r| r.start);
        for (kind, t) in self.model.templates[..original].iter().enumerate() {
            let end = first
                .checked_add(t.copies as u64)
                .ok_or("invalid population size")?;
            let mut count = 0u64;
            while live.peek().is_some_and(|p| p.id.0 < end) {
                let p = live.next().unwrap();
                if p.id.0 < first || p.kind != kind {
                    return Err("invalid dynamic particle identity".into());
                }
                count += 1;
            }
            if count != end - first
                && (self.iteration == 0
                    || !rules.population.deaths.iter().any(|(x, _)| x.kind == kind))
            {
                return Err("missing initial particle".into());
            }
            first = end;
        }
        let born = |kind| rules.population.can_create(kind);
        for batch in batches.into_iter().rev() {
            while live.peek().is_some_and(|p| born(p.kind)) {
                live.next();
            }
            let start = live.peek().ok_or("missing point addition")?.id.0;
            if start < first || (start != first && self.iteration == 0) {
                return Err("invalid point addition order".into());
            }
            first = start;
            for kind in batch {
                for _ in 0..self.model.templates[kind].copies {
                    let p = live.next().ok_or("missing added point")?;
                    if p.id.0 != first || p.kind != kind {
                        return Err("invalid added point identity".into());
                    }
                    first = first.checked_add(1).ok_or("invalid population size")?;
                }
            }
        }
        if self.next_id < first
            || (self.next_id != first && (self.iteration == 0 || !rules.population.has_births()))
        {
            return Err("invalid dynamic population".into());
        }
        if live.any(|p| !born(p.kind)) {
            return Err("unexpected dynamic particle type".into());
        }
        if self.particles.windows(2).any(|w| w[0].id >= w[1].id)
            || self
                .particles
                .iter()
                .any(|p| p.offsets != [self.model.templates[p.kind].sites[0].offset])
        {
            return Err("invalid dynamic particle identity or offset".into());
        }
        Ok(())
    }

    pub(crate) fn compact_points(&mut self, removed: &[bool]) -> Result<()> {
        if !removed.contains(&true) {
            return Ok(());
        }
        for table in self.sites.transitions.0.iter_mut().flatten() {
            let mut flags = removed.iter();
            table.clocks.retain(|_| !flags.next().unwrap());
        }
        let mut flags = removed.iter();
        self.particles.retain(|_| !flags.next().unwrap());
        self.history.retain(|(a, b), _| {
            point_slot(&self.particles, *a).is_some() && point_slot(&self.particles, *b).is_some()
        });
        self.complexes = Complexes::build(
            self.model,
            &self.particles,
            self.complexes.dynamic_bonds.iter().copied(),
        )?;
        Ok(())
    }

    fn remove_free(&mut self, rules: &PairRules) -> Result<()> {
        let mut removed = vec![false; self.population()];
        let edits = rules.population.serial.iter().filter(|r| r.child.is_none());
        for (&(pattern, p), edit) in rules.population.deaths.iter().zip(edits) {
            let pool: Vec<_> = (0..self.population())
                .map(|rank| self.sites.point_slots.slot(rank))
                .filter(|&i| {
                    let x = &self.particles[i];
                    !removed[i] && x.matches(pattern) && !self.complexes.linked(x.id)
                })
                .collect();
            let sampled = self.rng.binomial(pool.len(), p);
            let mut n = if edit.rate == -1. {
                pool.len()
                    .saturating_sub(self.model.templates[pattern.kind].copies)
            } else {
                sampled
            };
            if let Some(label) = &edit.observable {
                apply_delta(&mut self.sites.switches, label, -(n as i64))?;
            }
            while n > 0 {
                let i = pool[(self.rng.uniform() * pool.len() as f64) as usize];
                if !removed[i] {
                    removed[i] = true;
                    if self.model.serial_point_deletions() {
                        self.sites.point_slots.retired.push(i);
                    }
                    n -= 1;
                }
            }
        }
        if self.model.serial_point_deletions() {
            // Defer compaction through motion so free and coupled removals
            // share one vacancy stack, including any cancelled releases.
            Ok(())
        } else {
            self.compact_points(&removed)
        }
    }

    fn place_child(&mut self, parent: usize, birth: &Birth, rules: &PairRules) -> Result<()> {
        let child = birth.place(
            self.model,
            ParticleId(self.next_id),
            self.particles[parent].center,
            &mut self.rng,
            |child| {
                !self.particles.iter().any(|p| {
                    !self.complexes.linked(p.id)
                        && rules.lookup(child, p).is_some_and(|rule| {
                            distance(child.center, p.center) < rule.kernel.radius()
                        })
                })
            },
        )?;
        self.next_id = self
            .next_id
            .checked_add(1)
            .ok_or("particle ID exhaustion")?;
        self.particles.push(child);
        Ok(())
    }

    fn birth_pool(&self, birth: &Birth, rules: &PairRules, used: &[bool]) -> Vec<usize> {
        self.particles
            .iter()
            .enumerate()
            .filter_map(|(i, p)| {
                if used[i] {
                    return None;
                }
                let eligible = match &birth.parent {
                    Parent::Free(pattern) => !self.complexes.linked(p.id) && p.matches(*pattern),
                    Parent::Bound(_) => self.partner(Endpoint::new(p.id.0, 0)).is_some_and(|q| {
                        p.id < q.particle
                            && rules.matches_parent(
                                &birth.parent,
                                p,
                                &self.particles[self.slot(q.particle)],
                            )
                    }),
                };
                eligible.then_some(i)
            })
            .collect()
    }

    fn create_children(&mut self, rules: &PairRules) -> Result<Vec<bool>> {
        let mut used = vec![false; self.population()];
        let edits = rules
            .population
            .serial
            .iter()
            .filter(|r| r.child.is_some() && !r.parents.is_empty());
        for (birth, edit) in rules.population.births.iter().zip(edits) {
            let pool = self.birth_pool(birth, rules, &used);
            let mut n = self.rng.binomial(pool.len(), birth.probability);
            if let Some(label) = &edit.observable {
                apply_delta(&mut self.sites.switches, label, n as i64)?;
            }
            self.particles.try_reserve(n).map_err(|e| e.to_string())?;
            while n > 0 {
                let i = pool[(self.rng.uniform() * pool.len() as f64) as usize];
                if !used[i] {
                    self.place_child(i, birth, rules)?;
                    used[i] = true;
                    used.push(true);
                    n -= 1;
                }
            }
        }
        // The serial motion pass still translates the intact pair after
        // a birth from its lower-ID member. Free parents stay stationary.
        for (i, p) in self.particles.iter().enumerate() {
            if self.complexes.linked(p.id) {
                used[i] = false;
            }
        }
        Ok(used)
    }

    // The stock population phase releases existing bonds before the
    // zeroth-order draw. The trial graph is rebuilt only after selection,
    // so use the current occupied mask to exclude retained bonds and losses.
    pub(crate) fn create_free_points(
        &mut self,
        rules: &PairRules,
        occupied: &mut Vec<bool>,
    ) -> Result<()> {
        // An independent source follows all parent decisions. Its target
        // counts free points, including earlier births, without a sink list.
        let records = rules
            .population
            .serial
            .iter()
            .filter(|r| r.parents.is_empty());
        for (&(pat, mean), row) in rules.population.sources.iter().zip(records) {
            let drawn = self.rng.poisson(mean);
            let n = if row.rate == -1. {
                let free = self
                    .particles
                    .iter()
                    .enumerate()
                    .filter(|(i, p)| p.kind == pat.kind && !occupied[*i])
                    .count();
                self.model.templates[pat.kind].copies.saturating_sub(free)
            } else {
                drawn
            };
            if let Some(label) = &row.observable {
                apply_delta(&mut self.sites.switches, label, n as i64)?;
            }
            self.particles.try_reserve(n).map_err(|e| e.to_string())?;
            // A stationary source can add thousands of identical points.
            // Select its possible partners once per batch, including any
            // earlier sources at this step. Use the rule's actual radius.
            let state = (pat.kind, pat.state.unwrap_or(0));
            let mut fixed = (rules.stationary() && n > 0).then(|| {
                self.particles
                    .iter()
                    .filter_map(|p| {
                        let i = rules.state_index(state, (p.kind, p.states[0]))?;
                        Some((p.center, rules.entries[i].kernel.radius()))
                    })
                    .collect::<Vec<_>>()
            });
            for _ in 0..n {
                let id = ParticleId(self.next_id);
                let mut placed = None;
                for _ in 0..1024 {
                    let mut point = Particle::place(id, pat.kind, self.model, &mut self.rng)?;
                    point.states[pat.site] = pat.state.unwrap_or(0);
                    let overlaps = if let Some(centers) = &fixed {
                        centers
                            .iter()
                            .any(|&(center, radius)| distance(point.center, center) < radius)
                    } else {
                        self.particles.iter().enumerate().any(|(i, p)| {
                            !occupied[i]
                                && rules.lookup(&point, p).is_some_and(|rule| {
                                    distance(point.center, p.center) < rule.kernel.radius()
                                })
                        })
                    };
                    if overlaps {
                        continue;
                    }
                    if let Some(centers) = &mut fixed {
                        if let Some(i) = rules.state_index(state, state) {
                            centers.push((point.center, rules.entries[i].kernel.radius()));
                        }
                    }
                    placed = Some(point);
                    break;
                }
                self.particles
                    .push(placed.ok_or("failed to place a free point source")?);
                self.next_id = self
                    .next_id
                    .checked_add(1)
                    .ok_or("particle ID exhaustion")?;
                occupied.push(false);
            }
        }
        Ok(())
    }

    // Stationary unlinked points cannot gain new neighbors by diffusion.
    // Only births can change this population. Roll back the appended
    // particles and the corresponding random stream on a failed placement.
    fn step_stationary(&mut self, rules: &PairRules) -> Result<()> {
        if !self.history.is_empty() || self.complexes.len() != 0 {
            return Err("stationary point placement requires unbound particles".into());
        }
        let count = self.population();
        let next = self.next_id;
        let rng = self.rng.clone();
        let counters = self.sites.switches.clone();
        if let Err(error) = self.create_free_points(rules, &mut vec![false; count]) {
            self.particles.truncate(count);
            self.next_id = next;
            self.rng = rng;
            self.sites.switches = counters;
            return Err(error);
        }
        self.iteration += 1;
        for table in self.sites.transitions.0.iter_mut().flatten() {
            table.clocks.resize(self.particles.len(), self.iteration);
        }
        Ok(())
    }

    // Run only on a staged copy. Free removals precede child placement
    // and each birth consumes the same stream as the subsequent motion.
    pub(crate) fn edit_points(&mut self, rules: &PairRules) -> Result<Vec<bool>> {
        self.remove_free(rules)?;
        self.create_children(rules)
    }

    pub(crate) fn step_pair(
        &mut self,
        rules: &PairRules,
        search: impl FnOnce(&Self, f64, &[bool]) -> Result<Vec<crate::Contact>>,
    ) -> Result<()> {
        self.step_pair_by(rules, search, None)
    }
    pub(crate) fn step_pair_by(
        &mut self,
        rules: &PairRules,
        search: impl FnOnce(&Self, f64, &[bool]) -> Result<Vec<crate::Contact>>,
        decide: Option<crate::binding::Batch<'_>>,
    ) -> Result<()> {
        if rules.stationary() {
            return self.step_stationary(rules);
        }
        if !rules.population.active() {
            return self.move_pairs(rules, vec![false; self.population()], search, decide);
        }
        let mut stage = self.clone();
        let frozen = stage.edit_points(rules)?;
        stage.move_pairs(rules, frozen, search, decide)?;
        *self = stage;
        Ok(())
    }
}
