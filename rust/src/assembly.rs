//! Experimental two-site assembly in a 3D reflecting box.
use crate::{
    complex::Complexes,
    input::{finite, nonnegative, remaining, take, Fields, Reaction, Template, Vec3},
    reaction::Pattern,
    rigid::Body,
    spatial::distance,
    AssociationAngles, Encounter, Endpoint, PairKernel3D, ParticleId, Result, Simulation,
};
use std::{collections::BTreeMap, f64::consts::PI};

#[derive(Debug)]
pub(crate) struct Assembly {
    pub product: String,
    pub sites: [usize; 2],
    pub radius: f64,
    pub angles: AssociationAngles,
    pub rate: f64,
    pub release: f64,
    pub loop_cutoff: f64,
    pub close: f64,
    pub correction: f64,
    pub separation: f64,
    pub max_move: f64,
}

fn numbers<const N: usize>(s: &str) -> Result<[&str; N]> {
    s.strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or("missing square brackets")?
        .split(',')
        .map(str::trim)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| format!("expected {N} components"))
}

impl Assembly {
    pub fn compile(
        rows: Vec<Reaction>,
        templates: &[Template],
        dt: f64,
        separation: f64,
        max_move: f64,
    ) -> Result<Self> {
        let [t] = templates else {
            return Err("two-site assembly requires one particle type".into());
        };
        if t.planar
            || t.mass <= 0.
            || t.sites.len() != 2
            || t.sites
                .iter()
                .any(|s| !s.states.is_empty() || s.offset == [0.; 3])
            || t.d[0] <= 0.
            || t.d != [t.d[0]; 3]
            || t.dr != [t.dr[0]; 3]
        {
            return Err("expected isotropic 3D bodies with two stateless sites".into());
        }
        let [row]: [Reaction; 1] = rows
            .try_into()
            .map_err(|_| "expected one reversible site rule")?;
        let (left, product) = row
            .expression
            .split_once("<->")
            .ok_or("expected reversible binding")?;
        let (a, b) = left.split_once('+').ok_or("expected two reactants")?;
        let sites = [
            Pattern::parse(a, templates)?.site,
            Pattern::parse(b, templates)?.site,
        ];
        if sites[0] == sites[1]
            || product != format!("{}.{}", a.replace(')', "!1)"), b.replace(')', "!1)"))
        {
            return Err("expected two different sites and a single bond".into());
        }
        let mut fields = row.fields;
        let normal = |fields: &mut Fields, key| -> Result<Vec3> {
            let raw = take(fields, key)?;
            let [x, y, z] = numbers(&raw)?;
            Ok([finite(x)?, finite(y)?, finite(z)?])
        };
        let normals = [normal(&mut fields, "norm1")?, normal(&mut fields, "norm2")?];
        let angle = |v: &str| -> Result<Option<f64>> {
            match v.to_ascii_lowercase().as_str() {
                "nan" => Ok(None),
                "m_pi" => Ok(Some(PI)),
                "-m_pi" => Ok(Some(-PI)),
                _ => Ok(Some(finite(v)?)),
            }
        };
        let raw = take(&mut fields, "assocangles")?;
        let [a, b, c, d, e] = numbers(&raw)?;
        let angles = AssociationAngles {
            theta: [angle(a)?, angle(b)?],
            phi: [angle(c)?, angle(d)?],
            omega: angle(e)?,
            normals,
        };
        angles.validate_template(t, sites)?;
        let rate = nonnegative(&take(&mut fields, "onrate3dka")?)?;
        let off = nonnegative(&take(&mut fields, "offratekb")?)?;
        let radius = nonnegative(&take(&mut fields, "sigma")?)?;
        let range = fields
            .remove("bindradsamecom")
            .map(|v| nonnegative(&v))
            .transpose()?
            .unwrap_or(1.1);
        let coop = nonnegative(&take(&mut fields, "loopcoopfactor")?)?;
        remaining(&fields)?;
        PairKernel3D::new(2. * t.d[0], dt, radius, rate)?;
        let mean = 0.602 * rate * dt * coop;
        if !mean.is_finite() || range < 1. || !(range * radius).is_finite() || max_move <= 0. {
            return Err("invalid loop or displacement parameters".into());
        }
        let close = -(-mean).exp_m1();
        Ok(Self {
            product: product.into(),
            sites,
            radius,
            angles,
            rate,
            release: -(-off * dt * 1e-6).exp_m1(),
            loop_cutoff: range * radius,
            close,
            correction: if mean == 0. { 1. } else { close / mean },
            separation,
            max_move,
        })
    }
}

pub(crate) type Key = [Endpoint; 2];
#[derive(Clone, Default)]
pub(crate) struct SiteState {
    pub history: BTreeMap<Key, (f64, Encounter)>,
    pub reverse: Vec<bool>,
    pub sizes: [u64; 20],
    pub rejected: [u64; 4],
}

#[derive(Clone, Copy)]
struct Mobility {
    center: Vec3,
    d: f64,
    dr: f64,
    radius: f64,
}
impl Mobility {
    fn diffuse(self, r: f64, dt: f64) -> f64 {
        self.d + 2. * r * r * (1. - (4. * self.dr * dt).sqrt().cos()) / (6. * dt)
    }
}

impl Simulation<'_> {
    fn members(&self, i: usize) -> Vec<usize> {
        self.complexes
            .members(self.particles[i].id)
            .map_or_else(|| vec![i], |m| m.to_vec())
    }
    fn mobility(&self, indices: &[usize]) -> Result<Mobility> {
        let body = Body::properties(indices.iter().map(|&i| {
            let p = &self.particles[i];
            let t = &self.model.templates[p.kind];
            (p.center, t.mass, t.d, t.dr)
        }))?;
        let radius = indices
            .iter()
            .map(|&i| {
                let p = &self.particles[i];
                distance(body.center, p.center)
                    + p.offsets
                        .iter()
                        .map(|&v| distance([0.; 3], v))
                        .fold(0., f64::max)
            })
            .fold(0., f64::max);
        Ok(Mobility {
            center: body.center,
            d: body.d[0],
            dr: body.dr[2],
            radius,
        })
    }
    fn position(&self, e: Endpoint) -> Vec3 {
        let p = &self.particles[self.slot(e.particle)];
        std::array::from_fn(|k| p.center[k] + p.offsets[e.site][k])
    }
    fn order_sites(&self, rule: &Assembly, a: Endpoint, b: Endpoint) -> Key {
        if a.site == rule.sites[0] {
            [a, b]
        } else {
            [b, a]
        }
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
        self.sites.reverse = vec![false; self.population()];
        for _ in 0..50 {
            let mut moved = false;
            for c in self.all_free_sites(rule.radius)? {
                if distance(self.position(c.a), self.position(c.b)) >= rule.radius {
                    continue;
                }
                let (i, j) = (self.slot(c.a.particle), self.slot(c.b.particle));
                let idx = if fixed[j] { i } else { j };
                if fixed[idx] {
                    return Err("overlapping free sites in supplied coordinates".into());
                }
                self.particles[idx] = crate::simulation::Particle::create(
                    self.particles[idx].id,
                    0,
                    &self.model.templates[0],
                    self.model.size,
                    &mut self.rng,
                )?;
                moved = true;
            }
            if !moved {
                return Ok(());
            }
        }
        Err("failed to place non-overlapping sites".into())
    }

    fn release_sites(&mut self, rule: &Assembly, frozen: &mut [bool]) -> Result<()> {
        let edges = self.complexes.dynamic_bonds.clone();
        if edges.is_empty() {
            return Ok(());
        }
        if rule.release == 0. || rule.release == 1. {
            self.rng.uniform();
        }
        let mut n = self.rng.binomial(edges.len(), rule.release);
        let mut selected = vec![false; edges.len()];
        while n > 0 {
            let idx = (self.rng.uniform() * edges.len() as f64) as usize;
            if selected[idx] {
                continue;
            }
            selected[idx] = true;
            n -= 1;
            let (a, b) = edges[idx];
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
            if cycle && self.rng.uniform() > rule.correction {
                continue;
            }
            let old = self.members(self.slot(a.particle));
            self.complexes = new;
            for e in [a, b] {
                let i = self.slot(e.particle);
                self.sites.reverse[i] = e.site == 0;
            }
            for i in old {
                frozen[i] = true;
            }
            if !cycle {
                let [p, q] = self.order_sites(rule, a, b);
                let (i, j) = (self.slot(p.particle), self.slot(q.particle));
                let dx = if self.particles[i].center[0] > self.particles[j].center[0] {
                    1e-9
                } else {
                    -1e-9
                };
                let members = self.members(i);
                let fits = members.iter().all(|&k| {
                    let x = &self.particles[k];
                    std::iter::once(0.)
                        .chain(x.offsets.iter().map(|v| v[0]))
                        .all(|v| (x.center[0] + v + dx).abs() <= self.model.size[0] / 2.)
                });
                if fits {
                    for k in members {
                        self.particles[k].center[0] += dx;
                    }
                }
            }
        }
        Ok(())
    }

    fn site_candidates(&self, rule: &Assembly) -> Result<Vec<Vec<(Key, f64, f64)>>> {
        let dt = self.model.dt;
        let mut mobilities = Vec::with_capacity(self.population());
        for (i, p) in self.particles.iter().enumerate() {
            let owner = self.slot(self.complexes.owner(p.id).0);
            let m = if i == owner {
                self.mobility(&self.members(i))?
            } else {
                mobilities[owner]
            };
            mobilities.push(m);
        }
        let mut maximum = 0f64;
        let mut speeds = Vec::with_capacity(self.population());
        for (i, m) in mobilities.iter().enumerate() {
            let values = [0, 1].map(|site| {
                let pos = self.position(Endpoint::new(i as u64, site));
                m.diffuse(distance(pos, m.center), dt)
            });
            maximum = maximum.max(values[0]).max(values[1]);
            speeds.push(values);
        }
        let mut lists = vec![vec![]; self.population()];
        if maximum == 0. {
            return Ok(lists);
        }
        let cutoff = rule.radius + 3. * (12. * maximum * dt).sqrt();
        let mut contacts = self.all_free_sites(cutoff.max(rule.loop_cutoff))?;
        let t = &self.model.templates[0];
        let lengths = [0, 1].map(|i| distance(t.sites[i].offset, [0.; 3]));
        let single = Mobility {
            center: [0.; 3],
            d: t.d[0],
            dr: t.dr[0],
            radius: 0.,
        };
        let relative = lengths.iter().map(|&r| single.diffuse(r, dt)).sum::<f64>();
        let cell = rule.radius + 3. * (6. * relative * dt).sqrt() + lengths[0] + lengths[1];
        crate::serial_order::order_sites(
            &mut contacts,
            &self.particles,
            self.model.size,
            cell,
            &self.sites.reverse,
        );
        for c in contacts {
            let (i, j) = (self.slot(c.a.particle), self.slot(c.b.particle));
            let same = self.complexes.owner(c.a.particle) == self.complexes.owner(c.b.particle);
            let d = if same {
                0.
            } else {
                speeds[i][c.a.site] + speeds[j][c.b.site]
            };
            let limit = if same {
                rule.loop_cutoff
            } else {
                rule.radius + 3. * (6. * d * dt).sqrt()
            };
            if c.distance < limit {
                let entry = ([c.a, c.b], c.distance, d);
                lists[i].push(entry);
                lists[j].push(entry);
            }
        }
        Ok(lists)
    }

    fn bind_sites(&mut self, rule: &Assembly, key: Key, frozen: &mut [bool]) -> Result<()> {
        let [a, b] = self.order_sites(rule, key[0], key[1]);
        let (i, j) = (self.slot(a.particle), self.slot(b.particle));
        let left = self.members(i);
        if self.complexes.owner(a.particle) == self.complexes.owner(b.particle) {
            self.complexes = Complexes::build(
                self.model,
                &self.particles,
                self.complexes.dynamic_bonds.iter().copied().chain([(a, b)]),
            )?;
            for i in left {
                frozen[i] = true;
            }
            return Ok(());
        }
        let right = self.members(j);
        let mut trial = self.clone();
        // Pose failures leave every member in its pre-association frame.
        if trial
            .project_link([a, b], rule.radius, rule.angles)
            .is_err()
        {
            self.sites.rejected[2] += 1;
            return Ok(());
        }
        let body = self.complexes.owner(a.particle);
        let other = self.complexes.owner(b.particle);
        for group in [&left, &right] {
            let m = self.mobility(group)?;
            let limit =
                rule.max_move * (6. * self.model.dt * m.diffuse(m.radius, self.model.dt)).sqrt();
            for &idx in group {
                let p = &trial.particles[idx];
                if distance(self.particles[idx].center, p.center) > limit + 1e-12 {
                    self.sites.rejected[3] += 1;
                    return Ok(());
                }
                for q in &trial.particles {
                    let owner = self.complexes.owner(q.id);
                    if owner == self.complexes.owner(p.id) {
                        continue;
                    }
                    if distance(p.center, q.center) < rule.separation {
                        let partner = owner == body || owner == other;
                        self.sites.rejected[usize::from(!partner)] += 1;
                        return Ok(());
                    }
                }
            }
        }
        let mut size = left.len().min(right.len());
        if left.len() == 1 && right.len() == 1 {
            size = 0
        } else if size >= 10 {
            size = (9 + size / 10).min(19)
        }
        trial.sites.sizes[size] += 1;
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

    pub(crate) fn step_sites(&mut self, rule: &Assembly) -> Result<()> {
        let mut trial = self.clone();
        trial.iteration += 1;
        let mut frozen = vec![false; self.population()];
        trial.release_sites(rule, &mut frozen)?;
        let released = frozen.clone();
        let lists = trial.site_candidates(rule)?;
        trial.sites.history.clear();
        let mut moves = Vec::new();
        let mut visited = vec![false; self.population()];
        for (i, contacts) in lists.iter().enumerate() {
            // Just-released endpoints still visit their candidate lists.
            if frozen[i] && !released[i] {
                continue;
            }
            for &(key, r, d) in contacts {
                let [a, b] = key;
                // Clearing a candidate after its partner binds suppresses
                // its reaction probability but leaves the random draw.
                let draw = trial.rng.uniform() + trial.rng.uniform() / 4294967296.;
                let (x, y) = (trial.slot(a.particle), trial.slot(b.particle));
                if i != x || frozen[x] || frozen[y] {
                    continue;
                }
                let prob = if d == 0. {
                    rule.close
                } else {
                    let k = PairKernel3D::new(d, self.model.dt, rule.radius, rule.rate)?;
                    let prior = self
                        .sites
                        .history
                        .get(&key)
                        .filter(|(old, _)| (old / d - 1.).abs() < 1e-10)
                        .map(|(_, v)| k.weighted(v.distance(), v.weight()))
                        .transpose()?;
                    let Some(event) = k.encounter(r, prior)? else {
                        continue;
                    };
                    trial.sites.history.insert(key, (d, event));
                    event.probability()
                };
                if draw < prob {
                    // A selected contact has no surviving-pair weight, even
                    // if a geometry test subsequently cancels the placement.
                    trial.sites.history.remove(&key);
                    trial.bind_sites(rule, key, &mut frozen)?;
                    break;
                }
            }
            if !visited[i] && !frozen[i] {
                let indices = trial.members(i);
                for &slot in &indices {
                    visited[slot] = true;
                }
                // Draw a rigid proposal in visit order. Apply it after all
                // reactions so prior proposals cannot change a binding pose.
                let mut proposed = trial.particles_for_move(&indices);
                let slots: Vec<_> = (0..indices.len()).collect();
                crate::rigid::propagate(self.model, &mut proposed, &slots, &mut trial.rng)?;
                moves.push((indices, proposed));
            }
        }
        trial
            .sites
            .history
            .retain(|[a, b], _| !frozen[a.particle.0 as usize] && !frozen[b.particle.0 as usize]);
        for (members, next) in moves {
            if !frozen[members[0]] {
                for (i, p) in members.into_iter().zip(next) {
                    trial.particles[i] = p;
                }
            }
        }
        if !trial.resolve_overlaps(self, rule, &frozen)? {
            // If retries failed or a long jump generated a new conflict,
            // reject the physical step and advance only time and RNG.
            self.rng = trial.rng;
            self.iteration = trial.iteration;
            self.sites.history.clear();
            return Ok(());
        }
        *self = trial;
        Ok(())
    }
    fn resolve_overlaps(
        &mut self,
        before: &Self,
        rule: &Assembly,
        frozen: &[bool],
    ) -> Result<bool> {
        // Redraw the earliest movable component and later partners, from
        // their pre-step coordinates. A rigid group gets one draw per pass.
        for _ in 0..10 {
            let mut conflicts = Vec::new();
            for c in self.all_free_sites(rule.radius)? {
                let [a, b] = [c.a, c.b].map(|e| self.complexes.owner(e.particle).0);
                if a == b || c.distance >= rule.radius * (1. - 1e-8) {
                    continue;
                }
                let (a, b) = (self.slot(a.min(b)), self.slot(a.max(b)));
                if frozen[a] && frozen[b] {
                    return Ok(false);
                }
                conflicts.push(if frozen[a] { (b, a) } else { (a, b) });
            }
            if conflicts.is_empty() {
                return Ok(true);
            }
            conflicts.sort_unstable();
            let mut moved = vec![false; self.population()];
            for (a, b) in conflicts {
                for i in [a, b] {
                    if frozen[i] || moved[i] {
                        continue;
                    }
                    let indices = self.members(i);
                    for &k in &indices {
                        self.particles[k] = before.particles[k].clone();
                        moved[k] = true;
                    }
                    crate::rigid::propagate(
                        self.model,
                        &mut self.particles,
                        &indices,
                        &mut self.rng,
                    )?;
                    if self.model.templates[0].dr == [0.; 3] {
                        self.rng.discard_retry_axes(false);
                    }
                }
            }
        }
        Ok(!self.has_assembly_overlap(rule)?)
    }
    fn has_assembly_overlap(&self, rule: &Assembly) -> Result<bool> {
        Ok(self.all_free_sites(rule.radius)?.iter().any(|c| {
            c.distance < rule.radius * (1. - 1e-8)
                && self.complexes.owner(c.a.particle) != self.complexes.owner(c.b.particle)
        }))
    }
    fn particles_for_move(&self, indices: &[usize]) -> Vec<crate::simulation::Particle> {
        indices.iter().map(|&i| self.particles[i].clone()).collect()
    }
}

impl Simulation<'_> {
    pub(crate) fn validate_sites(&self, rule: &Assembly) -> Result<()> {
        let t = &self.model.templates[0];
        if self.population() != t.copies
            || self.next_id != t.copies as u64
            || self
                .particles
                .iter()
                .enumerate()
                .any(|(i, p)| p.id != ParticleId(i as u64) || p.kind != 0)
        {
            return Err("invalid two-site population".into());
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
        for p in &self.particles {
            let triangle = |a, b| [distance(a, [0.; 3]), distance(b, [0.; 3]), distance(a, b)];
            let actual = triangle(p.offsets[0], p.offsets[1]);
            let expected = triangle(t.sites[0].offset, t.sites[1].offset);
            if actual
                .into_iter()
                .zip(expected)
                .any(|(a, b)| (a - b).abs() > 1e-8 * b.max(1.))
            {
                return Err("distorted site geometry".into());
            }
        }
        if self.iteration == 0
            && (self.sites.reverse.iter().any(|&b| b) || self.complexes.len() > 0)
        {
            return Err("unexpected initial assembly state".into());
        }
        for (a, b) in self.links() {
            if a.site == b.site
                || distance(self.position(a), self.position(b)) > rule.loop_cutoff * (1. + 1e-8)
            {
                return Err("invalid assembly bond".into());
            }
        }
        if self.has_assembly_overlap(rule)? {
            return Err("overlapping free sites in checkpoint".into());
        }
        for (&[a, b], &(d, event)) in &self.sites.history {
            if self.iteration == 0
                || a.particle >= b.particle
                || b.particle.0 >= self.next_id
                || a.site >= 2
                || b.site >= 2
                || a.site == b.site
                || self.partner(a).is_some()
                || self.partner(b).is_some()
                || self.complexes.owner(a.particle) == self.complexes.owner(b.particle)
                || event.probability() >= 1.
            {
                return Err("invalid survivor endpoints".into());
            }
            let speed = |e: Endpoint| -> Result<f64> {
                let m = self.mobility(&self.members(self.slot(e.particle)))?;
                Ok(m.diffuse(distance(m.center, self.position(e)), self.model.dt))
            };
            let expected = speed(a)? + speed(b)?;
            if (expected / d - 1.).abs() > 1e-8 {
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
    fn loop_geometry_and_release_correction() {
        let model = small_model();
        let mut sim = parallel(&model, 1);
        let rules = model.assembly.as_ref().unwrap();
        let candidates = sim.site_candidates(rules).unwrap();
        assert_eq!(candidates[0].len(), 1);
        assert_eq!(candidates[0][0].2, 0.);
        let expected = 1. - (-3.01f64).exp();
        assert!((rules.close - expected).abs() < 1e-14);
        assert!((rules.correction - expected / 3.01).abs() < 1e-14);
        let before = sim.particles.iter().map(|p| p.center).collect::<Vec<_>>();
        sim.bind_sites(rules, candidates[0][0].0, &mut [false; 2])
            .unwrap();
        assert_eq!(sim.complex_count(), 1);
        assert_eq!(sim.complexes.len(), 2);
        assert_eq!(sim.association_count(), 1);
        assert_eq!(
            before,
            sim.particles.iter().map(|p| p.center).collect::<Vec<_>>()
        );
        assert!(sim.site_candidates(rules).unwrap()[0].is_empty());
        sim.validate_sites(rules).unwrap();
        let mut other = small_model();
        let reverse = other.assembly.as_mut().unwrap();
        reverse.release = 1.;
        reverse.correction = 0.;
        sim.release_sites(reverse, &mut [false; 2]).unwrap();
        assert_eq!(sim.complexes.len(), 2);
        reverse.correction = 1.;
        sim.release_sites(reverse, &mut [false; 2]).unwrap();
        assert_eq!(sim.complex_count(), 2);
        assert_eq!(sim.complexes.len(), 0);
    }
    #[test]
    #[ignore = "PBS only, 4096 seeds"]
    fn ring_ensemble() {
        let mut model = small_model();
        model.assembly.as_mut().unwrap().release = 0.;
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
