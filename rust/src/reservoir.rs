//! Finite surface coupled to explicit rigid bodies. A virtual contact
//! contributes drag and occupancy without allocating a particle or an ID.
use crate::{angles::rod, assembly::rotational_diffusion, events::Action, spatial::distance};
use crate::{
    input::{Template, Vec3},
    plane::quantize,
    simulation::Particle,
    site_rules::Product,
    Result, Simulation, SurfaceKernel3D,
};
use std::f64::consts::PI;

#[derive(Debug)]
pub(crate) struct Reservoir {
    numerics: crate::numerics::Numerics,
    area: f64,
    floor: f64,
    dt: f64,
    bodies: usize,
    pub stateful: bool,
    pub side_anchor: bool,
    pub symmetric_dimer: bool,
    contacts: Vec<Vec<Contact>>,
}
#[derive(Debug)]
pub(crate) struct Contact {
    product: usize,
    variant: usize,
    pool: Option<usize>,
    site: usize,
    sphere: Option<crate::sphere::Sphere>,
    kernel: SurfaceKernel3D,
    shift: f64,
    release: f64,
    rate: f64,
    surface_length: f64,
    off: f64,
    radius: f64,
    disk: crate::plane::TableCache<[f64; 2]>,
}
pub(crate) fn valid_height(height: f64, shift: f64, offset: f64) -> bool {
    let low = shift + (shift - offset - 0.01).max(0.);
    let high = (2. * shift - offset).max(offset + 0.01);
    (low - 1e-6..=high + 1e-6).contains(&height)
}

// The serial surface join tests all interface pairs inside the sum of
// template radii. Its fixed 1 nm cutoff includes nonreactive sites.
fn capture_overlap(p: &Particle, q: &Particle, separation: f64) -> bool {
    let centers = distance(p.center, q.center);
    if centers < separation {
        return true;
    }
    let reach = |body: &Particle| {
        body.offsets
            .iter()
            .map(|&v| distance([0.; 3], v))
            .fold(0., f64::max)
    };
    if centers >= reach(p) + reach(q) {
        return false;
    }
    let site = |body: &Particle, v: Vec3| std::array::from_fn(|k| body.center[k] + v[k]);
    p.offsets.iter().any(|&v| {
        q.offsets
            .iter()
            .any(|&w| distance(site(p, v), site(q, w)) < 1.)
    })
}

impl Reservoir {
    pub(crate) fn serial_rod_offsets(&mut self, templates: &[Template]) {
        for (t, contacts) in templates[1..].iter().zip(&mut self.contacts) {
            for c in contacts {
                c.shift = rod::reflection_shift(t, &templates[0], c.radius, c.rate, c.shift);
                if let Some(sphere) = &mut c.sphere {
                    sphere.shift = c.shift;
                }
            }
        }
    }

    pub fn new(
        t: &[Template],
        dt: f64,
        size: Vec3,
        products: &[Product],
        spherical: bool,
    ) -> Result<Self> {
        Self::build(t, dt, size, products, spherical, false)
    }

    pub(super) fn build(
        t: &[Template],
        dt: f64,
        size: Vec3,
        products: &[Product],
        spherical: bool,
        stateful: bool,
    ) -> Result<Self> {
        let area = if spherical {
            PI * size[0] * size[0]
        } else {
            size[0] * size[1]
        };
        if !area.is_finite() || area <= 0. {
            return Err("invalid reservoir area".into());
        }
        let side_anchor = products
            .iter()
            .any(|p| p.kinds == [1, 0] && p.angles.theta == [Some(0.); 2]);
        let multi = !stateful && products.iter().filter(|p| p.kinds == [1, 0]).count() > 1;
        let contact = |kind: usize,
                       product: usize,
                       p: &Product,
                       variant: usize,
                       [rate, off]: [f64; 2]|
         -> Result<Contact> {
            let site = p.sites[0];
            let leg = distance(t[kind].sites[site].offset, [0.; 3]);
            let d = t[kind].d[0] + 2. * t[0].d[0] / 3.;
            let base = SurfaceKernel3D::new(d, dt, p.radius, rate)?;
            let rotation = rotational_diffusion(
                leg,
                t[kind].dr[2],
                dt,
                t[kind].numerics.flat(t[kind].d[2], true, false),
            ) + rotational_diffusion(
                t[0].sites[0].offset[2],
                t[0].dr[2],
                dt,
                t[0].numerics.flat(t[0].d[2], true, true),
            );
            let kernel = SurfaceKernel3D::new(d + rotation, dt, p.radius, rate)?;
            let shift = base.reflection_offset();
            if t[kind].sites.len() > 2 {
                let reach = t[kind]
                    .sites
                    .iter()
                    .map(|s| distance([0.; 3], s.offset))
                    .fold(0., f64::max);
                if size[0].min(size[1]).min(size[2] - 2. * shift) <= 2. * reach {
                    return Err("insufficient clearance for surface body".into());
                }
            }
            if side_anchor {
                let height = t[0].sites[0].offset[2] - p.radius - shift;
                let tip = t[kind].sites.iter().map(|s| s.offset[0]).fold(0., f64::max);
                if height < 0. || height + leg + tip + 0.01 >= size[2] {
                    return Err("side anchor would leave the box".into());
                }
            }
            // A disabled two-site anchor never attempts capture. A rod
            // already held at the old height can still dissociate.
            let inactive = rate == 0. && t[kind].sites.len() == 2;
            if (!inactive && !side_anchor && !multi && shift < t[0].sites[0].offset[2])
                || 2. * (shift + leg) >= size[2]
            {
                return Err("insufficient clearance at implicit surface".into());
            }
            kernel.planar(p.radius, t[0].copies as f64 / area)?;
            let sphere = spherical.then_some(crate::sphere::Sphere {
                site,
                radius: size[0] * 0.5,
                leg,
                lipid: crate::sphere::length(t[0].sites[0].offset),
                contact: p.radius,
                shift,
                staged: Some(p.angles),
            });
            if sphere
                .as_ref()
                .is_some_and(|s| s.radius <= s.shift + 2. * s.leg + s.contact)
            {
                return Err("insufficient sphere radius for rod pair".into());
            }
            Ok(Contact {
                product,
                variant,
                pool: if stateful { p.states[1] } else { None },
                site,
                sphere,
                kernel,
                shift,
                rate,
                surface_length: p.surface_length,
                release: base.dissociation(off)?,
                off,
                radius: p.radius,
                disk: Default::default(),
            })
        };
        Ok(Self {
            numerics: t[0].numerics,
            stateful,
            side_anchor,
            symmetric_dimer: !spherical
                && !side_anchor
                && products
                    .iter()
                    .any(|p| p.kinds == [1, 1] && p.angles.theta == [Some(PI); 2]),
            area,
            floor: -size[2] / 2.,
            dt,
            bodies: t[1..]
                .iter()
                .try_fold(0usize, |n, t| n.checked_add(t.copies))
                .ok_or("body count overflow")?,
            contacts: (1..t.len())
                .map(|k| {
                    let mut entries = Vec::new();
                    for (idx, p) in products
                        .iter()
                        .enumerate()
                        .filter(|(_, p)| p.kinds == [k, 0])
                    {
                        if stateful {
                            for (variant, (rates, _)) in p.serial_rates().enumerate() {
                                entries.push(contact(k, idx, p, variant, rates)?);
                            }
                        } else {
                            entries.push(contact(k, idx, p, 0, [p.base_rate(), p.off])?);
                        }
                    }
                    Ok(entries)
                })
                .collect::<Result<_>>()?,
        })
    }
    pub(crate) fn has_parked_contacts(&self) -> bool {
        !self.multi()
            && !self.side_anchor
            && self
                .contacts
                .iter()
                .flatten()
                .any(|c| c.rate == 0. && c.sphere.is_none())
    }

    pub(crate) fn multi(&self) -> bool {
        !self.stateful && self.contacts.first().is_some_and(|v| v.len() > 1)
    }
    pub(crate) fn for_site(&self, kind: usize, site: usize) -> Option<usize> {
        self.contacts
            .get(kind.checked_sub(1)?)?
            .iter()
            .find(|c| c.site == site)
            .map(|c| c.product)
    }
    pub fn site(&self, kind: usize) -> usize {
        self.contact(kind).site
    }
    pub fn product(&self, kind: usize) -> usize {
        self.contact(kind).product
    }
    pub fn bound_product(&self, sim: &Simulation<'_>, i: usize) -> usize {
        if self.stateful {
            sim.sites.lipid_products[i].expect("validated bound lipid")
        } else {
            self.product(sim.particles[i].kind)
        }
    }

    fn current_contact(&self, sim: &Simulation<'_>, i: usize) -> Option<&Contact> {
        let kind = sim.particles[i].kind;
        if !self.stateful {
            return self.optional(kind);
        }
        let product = sim.sites.lipid_products[i]?;
        let variant = sim.model.assembly.as_ref()?.products[product].lipid_rate(sim, i)?;
        self.contacts[kind - 1]
            .iter()
            .find(|c| c.product == product && c.variant == variant)
    }
    pub fn sphere(&self, kind: usize) -> Option<&crate::sphere::Sphere> {
        self.optional(kind)?.sphere.as_ref()
    }
    fn optional(&self, kind: usize) -> Option<&Contact> {
        self.contacts.get(kind.checked_sub(1)?)?.first()
    }
    fn contact(&self, kind: usize) -> &Contact {
        self.optional(kind).expect("validated direct anchor")
    }
    pub(crate) fn shift(&self, sim: &Simulation<'_>, group: &[usize]) -> f64 {
        group
            .iter()
            .filter_map(|&i| self.optional(sim.particles[i].kind).map(|c| c.shift))
            .fold(0., f64::max)
    }
}

// The serial blocking-distance search equates the excluded capture flux
// times kb/ka to the escape probability. Invert this equality directly,
// limited by the total capture area when no annulus is excluded.
fn planar_rates(
    k: f64,
    off: f64,
    d: f64,
    sigma: f64,
    dt: f64,
    area_per_site: f64,
    optimized: bool,
) -> (f64, f64) {
    // At a tiny positive reverse rate the peer disables dissociation,
    // but the blocking equation still has a positive reverse coefficient.
    // The lower area then applies. Exactly zero means no blocking.
    if optimized && off > 0. && off * 1e-6 < 1e-15 {
        return (0., 0.);
    }
    let b = 2. * (area_per_site / PI + sigma * sigma).sqrt();
    let u = 1. - (sigma / b).powi(2);
    let resistance = (4. * (b / sigma).ln() / u.powi(2) - 2. / u - 1.) / (8. * PI * d);
    let factor = 1. / (1. + k * resistance);
    let release = -(-dt * off * 1e-6 * factor).exp_m1();
    let capture = if off == 0. || (!optimized && off < 1e-9) {
        f64::INFINITY
    } else {
        release * k / (off * 1e-6)
    };
    (capture, release)
}

// The serial dissociation routine removes one carrier's drag from the
// stored (rounded) complex mobility. Rounding the result again, or
// reconstructing it from the template alone, changes release draws.
fn anchor_release_diffusion(body: f64, lipid: f64, bound: f64, links: usize) -> f64 {
    let remaining = if (bound - lipid).abs() < 1e-10 || bound > lipid {
        if links == 1 {
            body
        } else {
            lipid
        }
    } else {
        (bound.recip() - lipid.recip()).recip()
    };
    let lateral = remaining + lipid;
    if links == 1 {
        // Normal diffusion reverts to the soluble template on final release.
        (2. * lateral + body) / 3.
    } else {
        lateral
    }
}

impl Contact {
    fn rates(&self, plane: &Reservoir, d: f64, free: usize) -> Result<(f64, f64)> {
        if d <= 0. || !d.is_finite() {
            return Err("invalid planar mobility".into());
        }
        let (capture, release) = planar_rates(
            self.rate / self.surface_length,
            self.off,
            d,
            self.radius,
            plane.dt,
            plane.area / free.max(plane.bodies).max(1) as f64,
            plane.numerics.enabled,
        );
        if !(0.0..=1.).contains(&release) {
            return Err("invalid planar release probability".into());
        }
        Ok((capture, release))
    }
    fn planar(&self, plane: &Reservoir, d: f64, free: usize) -> Result<(f64, f64)> {
        let d = quantize(d);
        let (capture, release) = self.rates(plane, d, free)?;
        let k = self.rate / self.surface_length;
        // Only capture uses this table. The reverse transition may have
        // different mobility when the dimer can rotate in the plane.
        let [maximum, minimum] = self.disk.resolve(d, k, || {
            crate::plane::Plane::configured(
                self.radius,
                d,
                plane.dt,
                k,
                &plane.numerics.integration,
            )
            .and_then(|p| {
                if plane.numerics.enabled {
                    p.capture_limits()
                } else {
                    Ok([p.capture_area(), 0.])
                }
            })
        })?;
        let probability = free as f64 / plane.area * capture.clamp(minimum, maximum);
        if !(0.0..=1.).contains(&probability) {
            return Err("invalid planar capture probability".into());
        }
        Ok((probability, release))
    }
}

impl crate::Model {
    // Only the serial cell comparison for two-site, nonspinning rods
    // needs the old virtual leg for the next absolute bend (#192).
    pub(crate) fn assembly_rod_sphere(&self) -> Option<&crate::sphere::Sphere> {
        if !self.serial_neighbors || !self.rod_assembly() {
            return None;
        }
        let plane = self.reservoir()?;
        let first = plane.sphere(1)?;
        for (i, t) in self.templates.iter().enumerate().skip(1) {
            let s = plane.sphere(i)?;
            let a = s.staged?;
            if t.dr != [0.; 3]
                || s.contact != first.contact
                || a.omega != Some(PI)
                || a.phi != [None; 2]
                || a.theta.iter().any(Option::is_none)
            {
                return None;
            }
        }
        Some(first)
    }

    pub(crate) fn planar_rod_carrier(&self) -> bool {
        if !self.serial_neighbors || self.sphere_radius().is_some() || !self.rod_assembly() {
            return false;
        }
        let plane = self.reservoir().unwrap();
        let template = &self.templates[0];
        !plane.side_anchor
            && !plane.multi()
            && template.dr == [0.; 3]
            && template.sites[0].offset[2] > 0.
            && self.templates.iter().enumerate().skip(1).all(|(i, t)| {
                let Some(contact) = plane.optional(i) else {
                    return false;
                };
                let a = self.assembly.as_ref().unwrap().products[contact.product].angles;
                t.dr == [0.; 3]
                    && t.d[0] >= template.d[0]
                    && a.omega == Some(PI)
                    && a.phi == [None; 2]
                    && a.theta.iter().all(Option::is_some)
            })
    }

    pub(crate) fn initial_rod_carrier(&self) -> bool {
        self.single_fixed_rod() || self.planar_rod_carrier() || self.assembly_rod_sphere().is_some()
    }

    pub(crate) fn initial_rod_sphere(&self) -> Option<&crate::sphere::Sphere> {
        self.spherical_rod().or_else(|| self.assembly_rod_sphere())
    }
}

impl<'a> Simulation<'a> {
    pub(crate) fn rod_center(&self, slot: usize, mass: f64) -> Vec3 {
        let center = self.particles[slot].center;
        self.sites
            .rod_centers
            .get(&(slot, center.map(f64::to_bits)))
            .copied()
            .unwrap_or_else(|| center.map(|x| x * mass / mass))
    }

    pub(crate) fn record_rod_center(
        &mut self,
        slot: usize,
        point: Vec3,
        center: Vec3,
    ) -> Result<()> {
        let mass = self.model.templates[self.particles[slot].kind].mass;
        let expected = point.map(|x| x * mass / mass);
        if distance(center, expected) > 128. * f64::EPSILON * self.model.size[0] {
            return Err("inconsistent spherical rod center".into());
        }
        let key = (slot, point.map(f64::to_bits));
        if center == expected {
            self.sites.rod_centers.remove(&key);
        } else {
            self.sites.rod_centers.insert(key, center);
        }
        Ok(())
    }

    /// Continue a serial placement comparison as a plain restart. The
    /// ordinary model must have the same input, ordered changes and
    /// neighbor policy. Existing placements and generator state are kept.
    pub fn finish_serial_add(&mut self, ordinary: &'a crate::Model) -> Result<()> {
        let mode = self.model.serial_add.ok_or("no active serial addition")?;
        if ordinary.serial_add.is_some()
            || ordinary.last_rod_parent().is_none()
            || self.model.fingerprint ^ mode.mask() != ordinary.fingerprint
            || self.iteration > ordinary.last_iteration()
        {
            return Err("expected the same rod history without serial placement".into());
        }
        // Source records can refer to an edit before or after the first
        // addition. Only stages after that first insertion have a mode.
        if let Some(source) = self.sites.prior_rates {
            let identity = self
                .model
                .body_rate_sources()
                .zip(ordinary.body_rate_sources())
                .find_map(|(a, b)| (a.fingerprint == source).then_some(b.fingerprint))
                .ok_or("missing prior rod rate table")?;
            self.sites.prior_rates = Some(identity);
        }
        self.model = ordinary;
        Ok(())
    }

    // The first addition upgrades single-rod flags to a full assembly.
    // Further additions append slots without replaying past events.
    pub(crate) fn extend_surface(mut self, model: &'a crate::Model) -> Result<Self> {
        if self.iteration > model.last_iteration() {
            return Err("add duration precedes checkpoint".into());
        }
        if model.templates.len() == self.model.templates.len() {
            if let Some(surface) = &model.implicit {
                self.model = model;
                self.validate_implicit(surface)?;
                return Ok(self);
            }
            return self.extend_bulk(model);
        }
        let rules = model.assembly.as_ref().ok_or("missing added rules")?;
        let old = self.population();
        let first = self.model.implicit.is_some();
        let first_kind = self.model.templates.len();
        let added = model.templates[first_kind..]
            .iter()
            .try_fold(0usize, |n, t| n.checked_add(t.copies))
            .ok_or("invalid added population")?;
        let saved_rng = self.rng.clone();
        self.model = model;
        self.particles
            .try_reserve(added)
            .map_err(|e| e.to_string())?;
        self.sites
            .attached
            .try_reserve(added)
            .map_err(|e| e.to_string())?;
        if model.planar_rod_carrier() {
            if first && self.sites.carrier.is_none() {
                // A v8 prefix retained no virtual position. Its planar
                // arm length is fixed by the template and the wall.
                self.sites.carrier = Some(rod::Carrier::plane(model, 0., 0.));
            }
        } else if model.assembly_rod_sphere().is_none() {
            self.sites.carrier = None;
            self.sites.rod_centers.clear();
        }
        self.sites.added_at = self.iteration;
        if first {
            self.sites.sizes.resize(model.event_bins(), 0);
            self.sites.sizes[3] = self.association_count();
        }
        // Draw the complete batch before separating new sites. The
        // serial placement option restores the stream once per file.
        for (kind, template) in model.templates.iter().enumerate().skip(first_kind) {
            for _ in 0..template.copies {
                let id = crate::ParticleId(self.next_id);
                let mut p = Particle::place(id, kind, model, &mut self.rng)?;
                // Before #4 the serial restart left xLeft and xRight at zero.
                if model.serial_add == Some(crate::input::SerialAdd::Legacy)
                    && model.sphere_radius().is_none()
                {
                    p.center[0] = 0.;
                }
                self.next_id += 1;
                self.particles.push(p);
                self.sites.attached.push(false);
            }
        }
        // Rejection sampling may only replace a new particle.
        if first {
            self.place_sites(rules, &(0..old).collect::<Vec<_>>())?;
        } else {
            self.sites
                .order
                .extend((old..self.population()).map(|_| vec![0, 1]));
            let mut fixed = vec![false; self.population()];
            fixed[..old].fill(true);
            self.separate_sites(rules, &fixed, old)?;
        }
        self.validate_sites(rules)?;
        if model.serial_add.is_some() {
            self.rng = saved_rng;
        }
        Ok(self)
    }
}

impl Simulation<'_> {
    pub(crate) fn surface_occupied(&self, plane: &Reservoir, i: usize, site: usize) -> bool {
        if plane.multi() {
            self.sites.anchor_sites[i].contains(&site)
        } else {
            self.sites.attached[i] && plane.site(self.particles[i].kind) == site
        }
    }

    pub(crate) fn anchors(&self, members: &[usize]) -> usize {
        if self.model.multi_anchor() {
            return members
                .iter()
                .map(|&i| self.sites.anchor_sites[i].len())
                .sum();
        }
        members
            .iter()
            .filter(|&&i| {
                self.sites.attached.get(i) == Some(&true)
                    || self.model.templates[self.particles[i].kind].planar
            })
            .count()
    }
    pub(crate) fn reservoir_diffusion(&self, members: &[usize], n: usize) -> f64 {
        let t = &self.model.templates;
        let drag = members
            .iter()
            .map(|&i| t[self.particles[i].kind].d[0].recip())
            .sum::<f64>()
            + n as f64 / t[0].d[0];
        if n == 0 {
            drag.recip()
        } else {
            quantize(drag.recip())
        }
    }
    pub(crate) fn release_anchors(&mut self, plane: &Reservoir, frozen: &mut [bool]) -> Result<()> {
        for i in 0..self.population() {
            if !self.sites.attached[i] {
                continue;
            }
            // The reference advances the bound list cursor even after an
            // erase. A contact shifted into that slot waits until next step.
            let mut cursor = 0;
            while let Some(contact) = if plane.multi() {
                self.sites.anchor_sites[i]
                    .get(cursor)
                    .and_then(|s| plane.contacts[0].iter().find(|c| c.site == *s))
            } else if cursor == 0 {
                plane.current_contact(self, i)
            } else {
                None
            } {
                cursor += 1;
                let members = self.members(i);
                let n = self.anchors(&members);
                let serial_rod = self.model.serial_neighbors && self.model.rod_assembly();
                let probability = if members.len() == 1 && (plane.multi() || serial_rod) {
                    let d = anchor_release_diffusion(
                        self.model.templates[self.particles[i].kind].d[0],
                        self.model.templates[0].d[0],
                        self.reservoir_diffusion(&members, n),
                        n,
                    );
                    if n == 1 {
                        SurfaceKernel3D::new(d, plane.dt, contact.radius, contact.rate)?
                            .dissociation(contact.off)?
                    } else {
                        contact.rates(plane, d, self.surface_free().unwrap())?.1
                    }
                } else if n > 1 {
                    let d =
                        self.reservoir_diffusion(&members, n - 1) + self.model.templates[0].d[0];
                    contact
                        .rates(
                            plane,
                            quantize(d),
                            contact.pool.map_or_else(
                                || self.surface_free().unwrap(),
                                |s| self.sites.free_lipids[s],
                            ),
                        )?
                        .1
                } else if members.len() == 1 {
                    contact.release
                } else {
                    SurfaceKernel3D::new(
                        self.reservoir_diffusion(&members, 0)
                            + 2. * self.model.templates[0].d[0] / 3.,
                        plane.dt,
                        contact.radius,
                        contact.rate,
                    )?
                    .dissociation(contact.off)?
                };
                if self.rng.uniform() < probability || self.model.force_dissoc {
                    if plane.multi() {
                        self.sites.anchor_sites[i].remove(cursor - 1);
                        let order = &mut self.sites.order[i];
                        let rank = order[contact.site];
                        for r in order.iter_mut() {
                            if *r > rank {
                                *r -= 1
                            }
                        }
                        order[contact.site] = order.len() - 1;
                        self.sites.attached[i] = !self.sites.anchor_sites[i].is_empty();
                    } else {
                        self.sites.attached[i] = false;
                        if let Some(state) = contact.pool {
                            self.sites.free_lipids[state] += 1;
                            self.sites.lipid_products[i] = None;
                        }
                    }
                    self.log_surface(Action::Break, i, contact.site);
                    if let Some(sphere) = &contact.sphere {
                        if n == 1 {
                            let before = self.particles[i].center;
                            if self.sites.carrier.is_some() && members.len() == 1 {
                                rod::release(&mut self.particles[i], sphere)?;
                            } else {
                                sphere.release(&mut self.particles[i])?;
                            }
                            let after = self.particles[i].center;
                            for &j in &members {
                                if j != i {
                                    let center = &mut self.particles[j].center;
                                    for k in 0..3 {
                                        center[k] += after[k] - before[k];
                                    }
                                }
                            }
                        }
                        for j in members {
                            frozen[j] = true;
                        }
                        continue;
                    }
                    if self.sites.carrier.is_some() && members.len() == 1 && n == 1 {
                        rod::plane::release(
                            &mut self.particles[i],
                            contact.site,
                            self.model.size,
                            contact.shift,
                        )?;
                        frozen[i] = true;
                        continue;
                    }
                    let p = &self.particles[i];
                    let mut dz = plane.floor + plane.shift(self, &members)
                        - p.offsets[contact.site][2]
                        - p.center[2];
                    // The last released site is placed at the reflecting
                    // boundary. Reflect the full body about the lowest tip.
                    if (plane.multi() || plane.stateful) && n == 1 {
                        let tip = p.center[2] + p.offsets[contact.site][2];
                        let bottom = members
                            .iter()
                            .flat_map(|&j| {
                                let q = &self.particles[j];
                                q.offsets
                                    .iter()
                                    .map(|v| q.center[2] + v[2])
                                    .chain(plane.stateful.then_some(q.center[2]))
                            })
                            .fold(tip, f64::min);
                        dz += 2. * (tip - bottom);
                    }
                    for j in members {
                        frozen[j] = true;
                        if n == 1 {
                            self.particles[j].center[2] += dz;
                        }
                    }
                }
            }
        }
        Ok(())
    }
    pub(crate) fn scan_capture<'a>(
        &mut self,
        plane: &'a Reservoir,
        i: usize,
        frozen: bool,
        free: usize,
        scan: &mut crate::selection::Selection<crate::assembly::Association<'a>>,
    ) -> Result<bool> {
        if plane.stateful {
            if self.sites.attached[i] {
                return Ok(false);
            }
            let (kind, id) = (self.particles[i].kind, self.particles[i].id);
            let rule = self.model.assembly.as_ref().unwrap();
            for c in &plane.contacts[kind - 1] {
                let available = self.sites.free_lipids[c.pool.unwrap()];
                if available > 0
                    && self
                        .partner(crate::Endpoint {
                            particle: id,
                            site: c.site,
                        })
                        .is_none()
                    && rule.products[c.product].lipid_rate(self, i) == Some(c.variant)
                    && self.scan_site(plane, c, i, frozen, available, scan)?
                {
                    return Ok(true);
                }
            }
        } else if plane.multi() {
            // After partial release the planar path skips all reaction
            // draws. Releasing the last site switches to the bulk path.
            if frozen && self.sites.attached[i] {
                return Ok(false);
            }
            let mut contacts: Vec<_> = plane.contacts[0]
                .iter()
                .filter(|c| !self.sites.anchor_sites[i].contains(&c.site))
                .collect();
            contacts.sort_by_key(|c| self.sites.order[i][c.site]);
            for c in contacts {
                if self.scan_site(plane, c, i, frozen, free, scan)? {
                    return Ok(true);
                }
            }
        } else if !self.sites.attached[i] {
            if let Some(c) = plane.optional(self.particles[i].kind) {
                return self.scan_site(plane, c, i, frozen, free, scan);
            }
        }
        Ok(false)
    }
    fn scan_site<'a>(
        &mut self,
        plane: &'a Reservoir,
        contact: &'a Contact,
        i: usize,
        frozen: bool,
        free: usize,
        scan: &mut crate::selection::Selection<crate::assembly::Association<'a>>,
    ) -> Result<bool> {
        let p = &self.particles[i];
        let leg = p.offsets[contact.site];
        let z = if let Some(sphere) = &contact.sphere {
            sphere.gap(p)
        } else {
            (p.center[2] + leg[2] - plane.floor - self.model.templates[0].sites[0].offset[2]).abs()
        };
        let group = self.member_slice(&i);
        let single = group.len() == 1;
        let n = self.anchors(group);
        let lipid = &self.model.templates[0];
        let d = self.reservoir_diffusion(group, n);
        let body = self.component_body(group)?;
        let anchor = std::array::from_fn(|k| p.center[k] + leg[k]);
        let rotation = rotational_diffusion(
            distance(body.center, anchor),
            body.dr[2],
            plane.dt,
            n > 0 || plane.numerics.flat(body.d[2], true, false),
        ) + rotational_diffusion(
            lipid.sites[0].offset[2],
            lipid.dr[2],
            plane.dt,
            n > 0 || plane.numerics.flat(lipid.d[2], true, true),
        );
        // The serial search uses the carrier complex after its mobility
        // was rounded. Reflection and release use the template values.
        let serial = self.model.serial_neighbors && self.model.rod_assembly();
        let carrier_d = if serial {
            rod::carrier_diffusion(lipid)[0]
        } else {
            lipid.d[0]
        };
        let relative = d + 2. * carrier_d / 3. + rotation;
        if n == 0 && z >= contact.radius + 3. * (6. * relative * plane.dt).sqrt() {
            return Ok(false);
        }
        let draw = scan.draw(&mut self.rng);
        if frozen || free == 0 || contact.rate == 0. {
            return Ok(false);
        }
        let probability = if n > 0 {
            contact.planar(plane, d + lipid.d[0] + rotation, free)?.0
        } else {
            let kernel = if single && carrier_d == lipid.d[0] {
                contact.kernel
            } else {
                SurfaceKernel3D::new(relative, plane.dt, contact.radius, contact.rate)?
            };
            kernel.planar(z, free as f64 / plane.area)?
        };
        // An invalid additional anchor leaves the other contacts available
        // in the ordinary scan. Forced selection validates the chosen site
        // only after the scan has finished.
        if !self.model.force_assoc
            && draw < probability
            && n > 0
            && self.model.surface_network()
            && !self.valid_anchor(i)
        {
            self.sites.rejected[2] += 1;
            return Ok(false);
        }
        Ok(scan.consider(
            crate::assembly::Association::Surface(plane, contact),
            probability,
            draw,
        ))
    }
    #[cfg(test)]
    pub(crate) fn attach(
        &mut self,
        plane: &Reservoir,
        i: usize,
        group: Vec<usize>,
        frozen: &mut [bool],
        free: &mut usize,
    ) -> Result<()> {
        self.attach_site(
            plane,
            plane.contact(self.particles[i].kind),
            i,
            group,
            frozen,
            free,
        )
    }
    pub(crate) fn attach_site(
        &mut self,
        plane: &Reservoir,
        contact: &Contact,
        i: usize,
        group: Vec<usize>,
        frozen: &mut [bool],
        free: &mut usize,
    ) -> Result<()> {
        let n = self.anchors(&group);
        if *free == 0
            || self.surface_occupied(plane, i, contact.site)
            || contact.pool.is_some_and(|s| self.sites.free_lipids[s] == 0)
        {
            return Err("unavailable surface site".into());
        }
        if n == 0 {
            if let Some(sphere) = &contact.sphere {
                if self.model.rotating_sphere() {
                    let mut slots = group.clone();
                    let pos = slots
                        .iter()
                        .position(|&j| j == i)
                        .ok_or("missing capturing body")?;
                    slots.swap(0, pos);
                    let mut next = slots
                        .iter()
                        .map(|&j| self.particles[j].clone())
                        .collect::<Vec<_>>();
                    let separation = self.model.assembly.as_ref().unwrap().separation;
                    if crate::angles::capture_spherical_group(
                        &mut next,
                        &self.model.templates,
                        sphere,
                    )
                    .is_err()
                        || next
                            .iter()
                            .enumerate()
                            .any(|(k, p)| sphere.validate(p, k == 0).is_err())
                    {
                        self.sites.rejected[2] += 1;
                        frozen[i] = true;
                        return Ok(());
                    }
                    if self.model.templates[next[0].kind].check_overlap
                        && next.iter().any(|p| {
                            self.particles.iter().enumerate().any(|(k, q)| {
                                !slots.contains(&k) && capture_overlap(p, q, separation)
                            })
                        })
                    {
                        self.sites.rejected[1] += 1;
                        frozen[i] = true;
                        return Ok(());
                    }
                    for (j, p) in slots.into_iter().zip(next) {
                        self.particles[j] = p;
                    }
                } else if group.len() == 1 {
                    if let Some(carrier) = &mut self.sites.carrier {
                        let center = rod::attach(
                            &mut self.particles[i],
                            sphere,
                            &self.model.templates,
                            carrier,
                            true,
                        )?;
                        self.record_rod_center(i, self.particles[i].center, center)?;
                    } else {
                        sphere.attach(&mut self.particles[i], &self.model.templates)?;
                    }
                } else {
                    sphere.align_pair(&mut self.particles, group[0], group[1], plane)?;
                }
            } else {
                let rule = self.model.assembly.as_ref().unwrap();
                let check = self.model.templates[self.particles[i].kind].check_overlap;
                let saved =
                    (check || plane.side_anchor || plane.multi() || plane.stateful).then(|| {
                        group
                            .iter()
                            .map(|&j| (j, self.particles[j].clone()))
                            .collect::<Vec<_>>()
                    });
                if let Some(carrier) = self.sites.carrier.as_mut().filter(|_| group.len() == 1) {
                    rod::plane::attach(
                        &mut self.particles[i],
                        self.model,
                        contact.site,
                        rule.products[contact.product].angles.theta,
                        contact.radius,
                        contact.shift,
                        carrier,
                    )?;
                } else {
                    self.align_capture_at(i, contact.shift, contact.site, Some(contact.product))?;
                }
                if let Some(original) = saved {
                    let overlap = check
                        && group.iter().any(|&j| {
                            self.particles.iter().enumerate().any(|(k, q)| {
                                !group.contains(&k)
                                    && self.model.templates[q.kind].check_overlap
                                    && if self.model.multi_anchor() && self.model.serial_neighbors {
                                        self.external_overlap(rule, j, k, false)
                                    } else {
                                        capture_overlap(&self.particles[j], q, rule.separation)
                                    }
                            })
                        });
                    // The first capture must obey the same pose invariant as
                    // later anchors and the native checkpoint reader.
                    let invalid = (plane.side_anchor || plane.multi() || plane.stateful)
                        && !self.valid_anchor(i);
                    if overlap || invalid {
                        for (j, p) in original {
                            self.particles[j] = p;
                        }
                        self.sites.rejected[if overlap { 1 } else { 2 }] += 1;
                        frozen[i] = true;
                        return Ok(());
                    }
                }
            }
        }
        if n > 0 && self.model.surface_network() && !self.valid_anchor(i) {
            self.sites.rejected[2] += 1;
            return Ok(());
        }
        if let Some(state) = contact.pool {
            self.sites.free_lipids[state] -= 1;
            let product = &self.model.assembly.as_ref().unwrap().products[contact.product];
            if let Some(change) = product.contact_change {
                self.sites.free_lipids[change.target] += 1;
                for j in group {
                    frozen[j] = true;
                }
                return Ok(());
            }
            self.sites.lipid_products[i] = Some(contact.product);
        }
        if plane.multi() {
            let order = &mut self.sites.order[i];
            let bound = &mut self.sites.anchor_sites[i];
            let last = (0..order.len())
                .filter(|site| !bound.contains(site))
                .max_by_key(|&site| order[site])
                .unwrap();
            order.swap(last, contact.site);
            bound.push(contact.site);
        }
        self.sites.attached[i] = true;
        self.log_surface(Action::Bond, i, contact.site);
        *free -= 1;
        self.sites.sizes[(1 + usize::from(n > 0)) * self.model.event_stride()
            + usize::from(group.len() > 1)] += 1;
        self.associations.total = self
            .associations
            .total
            .checked_add(1)
            .ok_or("surface counter overflow")?;
        for j in group {
            frozen[j] = true;
        }
        Ok(())
    }
    pub(crate) fn move_sites(&mut self, indices: &[usize]) -> Result<Vec<Particle>> {
        self.propose_sites(indices, None)
    }
    pub(crate) fn propose_sites(
        &mut self,
        indices: &[usize],
        retry: Option<(f64, f64)>,
    ) -> Result<Vec<Particle>> {
        let mut proposed: Vec<_> = indices.iter().map(|&i| self.particles[i].clone()).collect();
        // Spherical propagation works directly on the proposed group.
        let slots = || (0..indices.len()).collect::<Vec<_>>();
        if let Some(plane) = self.model.reservoir() {
            let n = self.anchors(indices);
            let d = self.reservoir_diffusion(indices, n);
            if let Some(sphere) = plane.sphere(proposed[0].kind) {
                let dt = retry.map_or(plane.dt, |(dt, _)| dt);
                if self.sites.carrier.is_some() && proposed.len() == 1 {
                    let p = &mut proposed[0];
                    let mass = self.model.templates[p.kind].mass;
                    if n == 0 {
                        let step = self.rng.displacement([d; 3], dt);
                        if retry.is_some() {
                            self.rng.discard_retry_axes(false);
                        }
                        rod::diffuse(p, sphere, mass, step)?;
                    } else {
                        let step = self.rng.displacement([d, d, 0.], dt);
                        self.rng.discard_retry_axes(false);
                        let current = self.rod_center(indices[0], mass);
                        let next = rod::move_bound(p, sphere, mass, step, Some(current))?;
                        self.record_rod_center(indices[0], p.center, next)?;
                    }
                } else if n == 0 {
                    let step = self.rng.displacement([d; 3], dt);
                    if self.model.rotating_sphere() {
                        let body = self.component_body(indices)?;
                        let angles = self.rng.displacement(body.dr, dt);
                        crate::sphere::rotate_group(&mut proposed, body.center, angles);
                    } else if retry.is_some() {
                        // A soluble partner in a spherical cluster consumes
                        // three angular draws even when Dr is zero. Bound
                        // groups already draw their angles in move_bound
                        // or move_group, and ordinary diffusion skips them.
                        self.rng.discard_retry_axes(false);
                    }
                    crate::sphere::reflect_group(
                        &mut proposed,
                        step,
                        sphere.radius - plane.shift(self, indices),
                    )?;
                } else if self.model.rotating_sphere() && proposed.len() > 1 {
                    let body = self.component_body(indices)?;
                    sphere.move_group(&mut proposed, body.center, d, dt, &mut self.rng)?;
                } else if proposed.len() == 1 {
                    sphere.move_bound(&mut proposed[0], d, dt, &mut self.rng)?;
                } else {
                    sphere.move_pair(&mut proposed, d, dt, &mut self.rng)?;
                }
                return Ok(proposed);
            }
            let draw = if retry.is_some() {
                crate::math::Rng::cluster_displacement
            } else {
                crate::math::Rng::displacement
            };
            // A retry uses the initiating complex's reflecting offset for
            // every partner, even one with no direct surface product.
            let (dt, shift) = retry.unwrap_or_else(|| (plane.dt, plane.shift(self, indices)));
            let step = draw(&mut self.rng, [d, d, if n == 0 { d } else { 0. }], dt);
            if self.sites.carrier.is_some() && proposed.len() == 1 {
                if retry.is_some() {
                    self.rng.discard_retry_axes(false);
                }
                rod::plane::propagate(
                    &mut proposed[0],
                    self.model.size,
                    if n == 0 { shift } else { 0. },
                    step,
                )?;
                return Ok(proposed);
            }
            let mut size = self.model.size;
            let mid = if n == 0 { 0.5 * shift } else { 0. };
            size[2] -= 2. * mid;
            for p in &mut proposed {
                p.center[2] -= mid;
            }
            let body = self.component_body(indices)?;
            let mut origin = body.center;
            origin[2] -= mid;
            let angles = draw(&mut self.rng, body.dr, dt);
            crate::rigid::apply(&mut proposed, &slots(), origin, size, step, angles)?;
            for p in &mut proposed {
                p.center[2] += mid;
            }
        } else if let Some((dt, _)) = retry {
            // Real membrane molecules contribute to the component's
            // mobility. Sample all axes, including those fixed by the plane.
            let slots = slots();
            let body = crate::rigid::component(self.model, &proposed, &slots)?;
            let step = self.rng.cluster_displacement(body.d, dt);
            let angles = self.rng.cluster_displacement(body.dr, dt);
            crate::rigid::move_component(
                self.model,
                &mut proposed,
                &slots,
                body.center,
                step,
                angles,
            )?;
        } else {
            crate::rigid::propagate(self.model, &mut proposed, &slots(), &mut self.rng)?;
        }
        Ok(proposed)
    }
}

impl Simulation<'_> {
    pub(crate) fn valid_anchor(&self, i: usize) -> bool {
        let Some(plane) = self.model.reservoir() else {
            return false;
        };
        let p = &self.particles[i];
        let Some(contact) = plane.optional(p.kind) else {
            return false;
        };
        if let Some(sphere) = &contact.sphere {
            return sphere.validate(p, true).is_ok();
        }
        let site = contact.site;
        let height = p.center[2] + p.offsets[site][2] - plane.floor;
        if plane.stateful {
            // An unconstrained arm keeps its tilt. The wall correction
            // can push the attaching tip up by the reach of the body.
            let reach = p.offsets.iter().map(|v| v[2]).fold(0., f64::min);
            return plane.contacts[p.kind - 1].iter().any(|c| {
                self.sites.lipid_products[i].is_none_or(|idx| c.product == idx)
                    && (-1e-6..=(c.radius + c.shift).max(p.offsets[site][2] - reach) + 1e-6)
                        .contains(&height)
            });
        }
        // A second capture can inherit the first site's height.
        let offset = self.model.templates[0].sites[0].offset[2];
        if self.model.two_anchors() {
            // After the first bond is released the other site may keep the
            // original pose. Check both orientations against the wall.
            return plane.contacts[0].iter().any(|c| {
                let v = p.offsets[c.site];
                let leg = distance(self.model.templates[p.kind].sites[c.site].offset, [0.; 3]);
                // Both polar angles are pi. The two opposed sites are
                // separated by sigma plus the reflecting offset, before
                // any small upward carrier displacement at the wall.
                let delta = p.center[2] + v[2] - plane.floor - offset - c.radius - c.shift;
                distance(v, [0., 0., -leg]) <= 1e-7 && (-1e-6..=0.010001).contains(&delta)
            });
        }
        if plane.multi() {
            return plane.contacts[0].iter().all(|c| {
                let v = p.offsets[c.site];
                (v[2] - self.model.templates[p.kind].sites[c.site].offset[2]).abs() < 1e-4
                    && (p.center[2] + v[2] - plane.floor - offset).abs() <= 0.0101
            });
        }
        if plane.side_anchor {
            let length = distance(self.model.templates[p.kind].sites[site].offset, [0.; 3]);
            let target = offset - contact.radius - contact.shift;
            if (target - 1e-6..=target + 0.010001).contains(&height)
                && distance(p.offsets[site], [0., 0., -length]) <= 1e-7
            {
                return true;
            }
            let delta = p.center[2] - plane.floor - target - length;
            return self.model.optimized
                && p.offsets[site][2] < 0.
                && height >= 0.
                && self
                    .model
                    .assembly
                    .iter()
                    .flat_map(|a| &a.products)
                    .any(|rule| {
                        crate::angles::side_join(&self.model.templates[p.kind], p, rule, delta)
                            .unwrap_or(false)
                    });
        }
        // A rate change updates the next capture and release kernels
        // without moving a previously attached rigid group.
        let valid = |surface: &Reservoir| {
            surface
                .contacts
                .iter()
                .flatten()
                .any(|c| c.rate > 0. && valid_height(height, c.shift, offset))
        };
        // For an inputless cut the original rate is unknown. A disabled
        // contact can retain only its own recorded height. A physical
        // shift s is between the surface offset and the radius. After
        // reflection h = 2*s - offset - jitter, so the upper endpoint
        // of the admissible h interval is achieved at s = (h+offset)/2.
        // Intersect this interval with the original geometry checks.
        let parked = |source: &crate::Model| {
            let Some(&z) = source.archive_anchors.get(&(p.id.0, site)) else {
                return false;
            };
            let Some(old) = source.reservoir().and_then(|r| r.optional(p.kind)) else {
                return false;
            };
            let shift = (0.5 * (height + offset)).max(offset).min(old.radius);
            old.rate == 0.
                && old.site == site
                && shift >= offset
                && (height - (z - plane.floor)).abs() <= 1e-7
                && valid_height(height, shift, offset)
        };
        (valid(plane)
            || parked(self.model)
            || self.model.body_rate_sources().any(parked)
            || (p.kind == 1 && self.model.matches_surface_height(p))
            || self
                .model
                .body_rate_sources()
                .filter_map(|m| m.reservoir())
                .any(valid))
            && distance(
                p.offsets[site],
                self.model.templates[p.kind].sites[site].offset,
            ) <= 1e-7
    }
    pub(crate) fn validate_anchors(&self) -> Result<()> {
        let plane = self.model.reservoir().ok_or("missing shared plane")?;
        let bound = self.surface_bound();
        if plane.stateful {
            self.validate_lipid_pools()?;
        }
        if plane.multi()
            && (self.sites.anchor_sites.len() != self.population()
                || self
                    .sites
                    .anchor_sites
                    .iter()
                    .zip(&self.sites.attached)
                    .any(|(sites, &attached)| {
                        sites.is_empty() == attached
                            || sites.iter().enumerate().any(|(i, &site)| {
                                plane.for_site(1, site).is_none() || sites[..i].contains(&site)
                            })
                    }))
        {
            return Err("invalid per-site carrier occupancy".into());
        }
        if self.sites.attached.len() != self.population()
            || bound > self.model.templates[0].copies
            || (!self.model.surface_network()
                && [1, 2, 5, 8].into_iter().any(|i| self.sites.sizes[i] != 0))
            || self.association_count() < (bound + self.population() - self.complex_count()) as u64
            || self.sites.sizes[self.model.event_stride()..]
                .iter()
                .try_fold(0u64, |v, &n| v.checked_add(n))
                .is_none_or(|n| n < bound as u64)
        {
            return Err("invalid surface balance".into());
        }
        for (i, (p, &attached)) in self.particles.iter().zip(&self.sites.attached).enumerate() {
            if let Some(sphere) = plane.sphere(p.kind) {
                sphere.validate(p, attached)?;
                continue;
            }
            if !attached {
                continue;
            }
            if !self.valid_anchor(i) {
                return Err("invalid attached pose".into());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plane::Plane;

    #[test]
    fn single_body_release_uses_rounded_complex_drag() {
        // Direct observations from the serial single-body controls.
        for (body, links, bound, free, expected) in [
            (10., 1, 0.48, 6999., 0.09737315920481282),
            (13., 1, 0.48, 8999., 0.10468512273447561),
            (10., 2, 0.24, 6998., 0.12310082351647267),
            (13., 2, 0.25, 8998., 0.13435270270206945),
            (13., 3, 0.16, 8997., 0.10313977281492392),
        ] {
            let d = anchor_release_diffusion(body, 0.5, bound, links);
            let prob = if links == 1 {
                SurfaceKernel3D::new(d, 3., 1., 1000.)
                    .unwrap()
                    .dissociation(500000.)
                    .unwrap()
            } else {
                planar_rates(1000. / 30., 500000., d, 1., 3., 1e6 / free, false).1
            };
            assert!((prob - expected).abs() < 1e-14, "{links} links, p={prob}");
        }
        let draw = 0.09617225895635784;
        let old = SurfaceKernel3D::new(10. + 1. / 3., 3., 1., 1000.)
            .unwrap()
            .dissociation(500000.)
            .unwrap();
        assert!(old < draw && draw < 0.09737315920481282);
        assert_eq!(anchor_release_diffusion(10., 0.5, 0.5, 1), 10. + 1. / 3.);
        assert_eq!(anchor_release_diffusion(10., 0.5, 0.5, 2), 1.);
    }

    #[test]
    fn custom_surface_length_scales_disk_capture_and_release() {
        let model = crate::Model::load(
            "../sample_inputs/VALIDATE_SUITE/mem_localization/SmallBox/FastDsol/IL/parms.inp",
        )
        .unwrap();
        let mut rules = model.assembly.unwrap();
        rules.products[1].surface_length = 10.;
        let reservoir = Reservoir::new(
            &model.templates,
            model.dt,
            model.size,
            &rules.products,
            false,
        )
        .unwrap();
        let c = reservoir.contact(1);
        let k = c.rate / 10.;
        let free = 3754;
        let (capture, release) = c.planar(&reservoir, 1., free).unwrap();
        let (area, expected) = planar_rates(
            k,
            c.off,
            1.,
            c.radius,
            model.dt,
            reservoir.area / free as f64,
            false,
        );
        let max = Plane::new(c.radius, 1., model.dt, k)
            .unwrap()
            .capture_area();
        assert!((release - expected).abs() < 1e-16);
        assert!((capture - area.min(max) * free as f64 / reservoir.area).abs() < 1e-14);
    }
    #[test]
    #[ignore = "PBS planar quadrature"]
    fn high_rate_anchor_flux_against_refined_quadrature() {
        // The stock 1e-5 absolute tolerance is comparable to the
        // unscaled integrals. Use both mobilities measured at 1e-10.
        for (d, free, refined, stock) in [
            (1.08, 8999., 0.1905342241649609, 0.16577049234542707),
            (0.84, 8998., 0.16101058659549985, 0.1853662795032197),
        ] {
            let disk = Plane::new(1., d, 3., 1e7 / 30.).unwrap();
            let probability = disk.capture_area() * free / 1e6;
            eprintln!("anchor flux D={d} probability={probability:.17}");
            assert!((probability - refined).abs() < 5e-6);
            assert!((probability - stock).abs() > 0.02);
        }
    }

    #[test]
    #[ignore = "Pinned 1.4 implicit lipid integral references on PBS"]
    fn upstream_planar_lipid_samples() {
        let source =
            std::fs::read_to_string(std::env::var("GROOVE_LIPID_VALUES").unwrap()).unwrap();
        let decimal = std::fs::read_to_string(std::env::var("GROOVE_DECIMAL").unwrap()).unwrap();
        assert_eq!(decimal.lines().count(), 14);
        let mut failures = Vec::new();
        for (index, line) in source.lines().enumerate() {
            let [id, a, d, k, off, dt, area, count, free, expected_off, hi, lo, expected, branch]:[f64;14] =
                line.split_whitespace().map(|v| v.parse().unwrap()).collect::<Vec<_>>().try_into().unwrap();
            assert_eq!(index, id as usize);
            let started = std::time::Instant::now();
            let (capture, release) = planar_rates(k, off, d, a, dt, area / free.max(count), true);
            let [maximum, minimum] = match Plane::new(a, d, dt, k).and_then(|p| p.capture_limits())
            {
                Ok(limits) => limits,
                Err(e) => {
                    println!("lipid {id} {e}");
                    failures.push(index);
                    continue;
                }
            };
            let actual = capture.clamp(minimum, maximum);
            let [key, precise_off, precise, reference_gap]: [f64; 4] = decimal
                .lines()
                .nth(index)
                .unwrap()
                .split_whitespace()
                .map(|v| v.parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            assert_eq!(id, key);
            let literal = (actual - expected).abs() / hi;
            let error = (actual - precise).abs() / hi;
            let high_error = (hi - maximum).abs() / hi;
            let low_error = (lo - minimum).abs() / hi;
            let off_error = (release - expected_off).abs();
            assert!((release - precise_off).abs() < 1e-14);
            // The peer uses 1-exp(-x) for a tiny x on key 6. Keep its exact
            // result and reproduce the entire difference independently.
            let matches_peer = if index == 6 {
                assert_eq!(branch, 1.);
                assert!((release - precise_off).abs() < 1e-25);
                assert!((k * expected_off / (off * 1e-6) - expected).abs() < 1e-14);
                reference_gap > 1e-8 && (literal - reference_gap).abs() < 1e-14
            } else {
                literal <= 1e-8
            };
            println!("lipid {id} branch={branch} p={actual:.15e} ref={expected:.15e} raw_err={literal:.4e} p_err={error:.4e} upper_err={high_error:.4e} lower_err={low_error:.4e} off_err={off_error:.4e} cost={:?}",started.elapsed());
            if !matches_peer
                || !error.is_finite()
                || !high_error.is_finite()
                || !low_error.is_finite()
                || error > 1e-8
                || high_error > 1e-8
                || low_error > 1e-8
                || off_error > 1e-14
            {
                failures.push(index);
            }
        }
        assert_eq!(source.lines().count(), 14);
        assert!(failures.is_empty(), "implicit planar keys {failures:?}");
    }

    #[test]
    fn disk_flux_and_release_against_serial_quadrature() {
        let data = include_str!("../tests/fixtures/localization/disk.tsv");
        assert_eq!(data.lines().count(), 18);
        for row in data.lines() {
            let [d, k, off, expected_release, expected_area]: [f64; 5] = row
                .split_whitespace()
                .map(|s| s.parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let (capture, release) = planar_rates(k, off, d, 1., 0.1, 470. * 470. / 3754., false);
            let maximum = Plane::new(1., d, 0.1, k).unwrap().capture_area();
            let area = capture.min(maximum);
            assert!(
                (release - expected_release).abs() < 1e-14,
                "{row} got {release}"
            );
            let tolerance = if k < 2. { 0.0002 } else { 0.005 };
            assert!((area - expected_area).abs() < tolerance, "{row} got {area}");
            if off == 0. {
                assert_eq!(release, 0.);
                assert_eq!(area, maximum);
            }
        }
    }
}
