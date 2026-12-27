//! A shared surface with finite capacity and one binding leg per soluble rod.
//! No dummy particles or fabricated particle IDs represent the reservoir.
use crate::angles::rod;
use crate::events::Action;
use crate::{
    input::{association_angles, nonnegative, normal, remaining, take, Reaction, Template, Vec3},
    math::reflect,
    plane::quantize,
    reaction::Pattern,
    simulation::Particle,
    Result, Simulation, SurfaceKernel3D,
};
use std::f64::consts::{FRAC_PI_2, PI};

/// A single catalytic channel moves one free lipid per successful visit.
/// The extent and the input distribution determine every state count.
#[derive(Debug)]
pub(crate) struct LipidChange {
    pub source: usize,
    pub target: usize,
    pub initial: Vec<usize>,
    pub label: Option<String>,
    pub reverse: Option<SurfaceKernel3D>,
}

impl LipidChange {
    pub(crate) fn valid_extent(&self, extent: i64) -> bool {
        if extent < 0 {
            self.reverse.is_some() && extent.unsigned_abs() <= self.initial[self.target] as u64
        } else {
            extent as u64 <= self.initial[self.source] as u64
        }
    }

    pub(crate) fn populations(&self, extent: i64) -> Vec<usize> {
        let mut values = self.initial.clone();
        values[self.source] = (values[self.source] as i128 - extent as i128) as usize;
        values[self.target] = (values[self.target] as i128 + extent as i128) as usize;
        values
    }
}

#[derive(Debug)]
pub(crate) struct Surface {
    pub(crate) change: Option<LipidChange>,
    pub(crate) lipid_first: bool,
    pub sphere: Option<crate::sphere::Sphere>,
    pub product: String,
    pub site: usize,
    pub capacity: usize,
    pub(crate) area: f64,
    pub(crate) serial_rates: [f64; 2],
    pub(crate) serial_angles: [Option<f64>; 5],
    pub(crate) surface_length: f64,
    pub radius: f64,
    pub staged: Option<crate::AssociationAngles>,
    pub(crate) limit: f64,
    floor: f64,
    shift: f64,
    pub(crate) height: f64,
    mass_share: f64,
    pub(crate) diffusion: f64,
    kernel: SurfaceKernel3D,
    release: f64,
}

impl Surface {
    pub fn compile(
        templates: &[Template],
        mut rows: Vec<Reaction>,
        dt: f64,
        size: Vec3,
        spherical: bool,
        optimized: bool,
    ) -> Result<Self> {
        let [surface, rod] = templates else {
            return Err("expected one plane and one soluble type".into());
        };
        let single = rod.sites.len() == 1;
        let wide = rod.sites.len() > 2;
        if !surface.implicit
            || rod.implicit
            || rod.planar
            || rows.len() != 1
            || surface.sites.len() != 1
            || !(1..=64).contains(&rod.sites.len())
            || (wide && spherical)
            || (!single && spherical && (rod.dr != [0.; 3] || surface.dr != [0.; 3]))
            || templates.iter().any(|t| t.mass <= 0.)
            || rod.sites.iter().any(|s| !s.states.is_empty())
            || surface.d != [surface.d[0], surface.d[0], 0.]
            || (!spherical && surface.dr != [0.; 3])
            || (spherical
                && (surface.dr != [surface.dr[0], surface.dr[0], 0.]
                    || (rod.dr != [rod.dr[0], rod.dr[0], 0.] && rod.dr != [rod.dr[0]; 3])))
            || surface.d[0] <= 0.
            || rod.d != [rod.d[0]; 3]
            || (!spherical && rod.dr != [rod.dr[0]; 3])
            || rod.d[0] < surface.d[0]
            || (!single && rod.d[0] == surface.d[0])
        {
            return Err("incompatible implicit surface and rod mobility or template".into());
        }
        let mut row = rows.pop().unwrap();
        // A conjugate acts on a free product pool. It has an intrinsic
        // encounter rate and never contributes to the release process.
        let back = if optimized
            && row
                .expression
                .split_once("<->")
                .is_some_and(|(_, rhs)| rhs.contains('+'))
        {
            row.expression = row.expression.replacen("<->", "->", 1);
            Some(nonnegative(&take(&mut row.fields, "offratekb")?)?)
        } else {
            None
        };
        let contact = (!row.expression.contains("<->"))
            .then(|| crate::site_rules::conversion(&mut row, templates, false))
            .transpose()?;
        let (left, product) = row
            .expression
            .split_once("<->")
            .ok_or("expected reversible surface association")?;
        let (a, b) = left
            .split_once('+')
            .ok_or("expected two surface reactants")?;
        let x = Pattern::parse(a, templates)?;
        let y = Pattern::parse(b, templates)?;
        let bound = |s: &str| s.replace(')', "!1)");
        let lipid_first = optimized && x.kind == 0 && y.kind == 1;
        let (x, y) = if lipid_first { (y, x) } else { (x, y) };
        if x.kind != 1 || y.kind != 0 || product != format!("{}.{}", bound(a), bound(b)) {
            return Err("expected soluble leg followed by the implicit site".into());
        }
        let mut change = if let Some(c) = contact {
            if c.side != usize::from(!lipid_first) || wide || (!single && rod.dr == [0.; 3]) {
                return Err("expected a soluble catalyst and a free implicit lipid change".into());
            }
            let mut initial = vec![0; surface.sites[0].states.len()];
            for (copies, state) in &surface.groups {
                initial[state[0]] += *copies;
            }
            let label = row.fields.remove("observelabel");
            if label.as_ref().is_some_and(|s| {
                s.is_empty() || s.contains([',', '#']) || s.contains(char::is_whitespace)
            }) {
                return Err("invalid observable label".into());
            }
            Some(LipidChange {
                source: y.state.ok_or("missing implicit lipid source state")?,
                target: c.target,
                initial,
                label,
                reverse: None,
            })
        } else {
            if !surface.sites[0].states.is_empty() {
                return Err("stateful implicit surface needs a contact conversion".into());
            }
            None
        };
        let half = if wide {
            let offsets = rod.sites.iter().map(|s| s.offset).collect::<Vec<_>>();
            crate::angles::validate_pose(rod, &offsets)?;
            let anchor = offsets[x.site];
            if anchor[0] != 0. || anchor[1] != 0. || offsets.iter().any(|v| v[2] < anchor[2]) {
                return Err("expected the lowest site on the negative z axis as anchor".into());
            }
            -anchor[2]
        } else if single {
            crate::sphere::length(rod.sites[0].offset)
        } else {
            rod.sites[x.site ^ 1].offset[2]
        };
        let lipid = surface.sites[0].offset[2];
        if half <= 0.
            || lipid <= 0.
            || (rod.sites.len() == 2
                && (rod.sites[x.site].offset != [0., 0., -half]
                    || rod.sites[x.site ^ 1].offset != [0., 0., half]))
            || surface.sites[0].offset != [0., 0., lipid]
        {
            return Err("expected opposed vertical sites and an upward surface normal".into());
        }
        let mut f = row.fields;
        for name in ["norm1", "norm2"] {
            if normal(&take(&mut f, name)?)? != [0., 0., 1.] {
                return Err("expected positive z normals".into());
            }
        }
        let serial_angles = association_angles(&take(&mut f, "assocangles")?)?;
        let [a, b, c, d, e] = serial_angles;
        if single {
            if [a, b, c, d, e] != [Some(PI), Some(PI), None, None, None] {
                return Err("expected collinear single-site association".into());
            }
        } else if [a, b]
            .iter()
            .any(|v| v.is_none_or(|angle| (angle - FRAC_PI_2).abs() > 1e-7))
            || [c, d, e] != [None, None, Some(PI)]
        {
            return Err("unsupported implicit rod angles".into());
        }
        let radius = nonnegative(&take(&mut f, "sigma")?)?;
        // A single attachment is always a bulk-to-surface encounter.
        // Keep the supplied conversion length for serial checkpoint exchange.
        let surface_length = crate::reaction::surface_length(&mut f, radius)?;
        let d = rod.d[0] + 2. * surface.d[0] / 3.;
        let (on, off) = if !single && f.contains_key("onrate3dmacro") {
            let (on, off) = crate::reaction::intrinsic_rates(
                2. * nonnegative(&take(&mut f, "onrate3dmacro")?)?,
                nonnegative(&take(&mut f, "offratemacro")?)?,
                radius,
                d,
            )?;
            (0.5 * on, off)
        } else {
            (
                nonnegative(&take(&mut f, "onrate3dka")?)?,
                nonnegative(&take(&mut f, "offratekb")?)?,
            )
        };
        remaining(&f)?;
        let staged = if wide || (!single && rod.dr == [0.; 3]) {
            Some(crate::AssociationAngles {
                theta: [a, b],
                omega: e,
                ..Default::default()
            })
        } else {
            None
        };
        let base = SurfaceKernel3D::new(d, dt, radius, on)?;
        let shift = if rod.sites.len() == 2 && staged.is_some() {
            rod::reflection_shift(rod, surface, radius, on, base.reflection_offset())
        } else {
            base.reflection_offset()
        };
        let rot = if rod.numerics.flat(rod.d[2], true, false) {
            crate::assembly::rotational_diffusion(half, rod.dr[2], dt, true)
        } else {
            half * half * (1. - (4. * rod.dr[2] * dt).sqrt().cos()) / (3. * dt)
        };
        // The candidate list is built with the rounded carrier complex.
        // The macroscopic conversion and reflection above use the template.
        let search = if rod.sites.len() == 2 {
            rod.d[0] + 2. * rod::carrier_diffusion(surface)[0] / 3. + rot
        } else {
            d + rot
        };
        let kernel = SurfaceKernel3D::new(search, dt, radius, on)?;
        let sphere = spherical.then_some(crate::sphere::Sphere {
            radius: size[0] * 0.5,
            site: x.site,
            staged,
            shift,
            leg: half,
            lipid,
            contact: radius,
        });
        let area = if spherical {
            std::f64::consts::PI * size[0] * size[0]
        } else {
            size[0] * size[1]
        };
        kernel.planar(radius, surface.copies as f64 / area)?;
        if let (Some(change), Some(rate)) = (&mut change, back) {
            let reverse = SurfaceKernel3D::new(search, dt, radius, rate)?;
            reverse.planar(radius, surface.copies as f64 / area)?;
            change.reverse = Some(reverse);
        }
        let diffusion = quantize((rod.d[0].recip() + surface.d[0].recip()).recip());
        let inferred = if (diffusion - surface.d[0]).abs() < 1e-10 {
            rod.d[0]
        } else {
            (diffusion.recip() - surface.d[0].recip()).recip()
        };
        let release = SurfaceKernel3D::new(
            (2. * (inferred + surface.d[0]) + rod.d[0]) / 3.,
            dt,
            radius,
            on,
        )?
        .dissociation(off)?;
        let floor = -0.5 * size[2] + shift;
        if wide {
            // Free motion reflects the entire shape above the shifted floor.
            let reach = rod
                .sites
                .iter()
                .map(|s| crate::sphere::length(s.offset))
                .fold(0., f64::max);
            if size[0].min(size[1]).min(size[2] - 2. * shift) <= 2. * reach {
                return Err("insufficient clearance for surface body".into());
            }
        }
        let height = if single {
            floor + radius + lipid + half
        } else {
            floor + (shift - lipid).abs() + half
        };
        if diffusion <= 0.
            || !area.is_finite()
            || area <= 0.
            || (!single && shift < lipid && (on > 0. || wide))
            || (spherical && size[0] * 0.5 <= shift + half + radius)
            || (!spherical && height + half > 0.5 * size[2])
            || size[0].min(size[1]) <= 2. * half
        {
            return Err("unrepresentable implicit surface or insufficient clearance".into());
        }
        Ok(Self {
            change,
            lipid_first,
            sphere,
            site: x.site,
            staged,
            capacity: surface.copies,
            serial_rates: [on, back.unwrap_or(off)],
            serial_angles,
            surface_length,
            area,
            radius,
            limit: radius + 3. * (6. * search * dt).sqrt(),
            floor,
            shift,
            height,
            mass_share: surface.mass / (surface.mass + rod.mass),
            diffusion,
            kernel,
            release,
            product: product.into(),
        })
    }

    fn attach(&self, p: &mut Particle, size: Vec3) {
        if p.offsets.len() == 1 {
            // With both theta angles equal to pi, the bond is normal
            // to the plane and restoring the mass center sets x and y.
            for (k, delta) in [0.1, -0.1].into_iter().enumerate() {
                let wall = size[k] / 2.;
                p.center[k] = reflect(p.center[k] + self.mass_share * delta, -wall, wall);
            }
            p.center[2] = self.height;
            p.offsets[0] = [0., 0., -crate::sphere::length(p.offsets[0])];
            return;
        }
        // The serial plane places its temporary partner at (+0.1,-0.1)
        // relative to the rod. After the two right-angle rotations, the
        // contact vector lies in the plane. Restore the lateral mass center.
        let leg = p.offsets[self.site];
        let dx = leg[0] - 0.1;
        let dy = leg[1] + 0.1;
        let norm = dx.hypot(dy);
        let direction = if norm > 0. {
            [dx / norm, dy / norm]
        } else {
            [1., 0.]
        };
        let span = self.radius + self.floor + 0.5 * size[2];
        for k in 0..2 {
            let change = self.mass_share * ([0.1, -0.1][k] + direction[k] * span);
            p.center[k] = reflect(p.center[k] + change, -size[k] / 2., size[k] / 2.);
        }
        p.center[2] = self.height;
        let half = crate::spatial::distance(leg, [0.; 3]);
        p.offsets[self.site] = [0., 0., -half];
        p.offsets[self.site ^ 1] = [0., 0., half];
    }
}

impl crate::Model {
    // An attached body retains its original height across rate changes,
    // including before a second soluble type joins the model.
    pub(crate) fn single_surfaces(&self) -> impl Iterator<Item = &Surface> {
        std::iter::successors(Some(self), |m| m.before_add.as_deref())
            .filter_map(|m| m.implicit.as_ref())
    }

    pub(crate) fn matches_surface_height(&self, p: &Particle) -> bool {
        self.single_surfaces().any(|s| {
            if s.serial_rates[0] == 0. && !self.force_assoc {
                return false;
            }
            if s.staged.is_some() {
                crate::reservoir::valid_height(
                    p.center[2] + p.offsets[s.site][2] + self.size[2] / 2.,
                    s.floor + self.size[2] / 2.,
                    self.templates[0].sites[0].offset[2],
                )
            } else {
                p.center[2] == s.height
            }
        })
    }

    pub(crate) fn single_fixed_rod(&self) -> bool {
        self.implicit.as_ref().is_some_and(|s| s.staged.is_some())
            && self.templates[1].sites.len() == 2
    }

    pub(crate) fn spherical_rod(&self) -> Option<&crate::sphere::Sphere> {
        self.implicit
            .as_ref()?
            .sphere
            .as_ref()
            .filter(|s| s.staged.is_some())
    }
}

/// One independently applicable displacement after surface events.
#[derive(Clone, Copy)]
pub(crate) struct Motion {
    pub bound: bool,
    pub carrier: bool,
    pub delta: Vec3,
    pub angles: Vec3,
}

impl Motion {
    pub fn apply(self, model: &crate::Model, plane: &Surface, p: &mut Particle) -> Result<()> {
        let Self {
            bound,
            carrier,
            delta,
            angles,
        } = self;
        if let Some(sphere) = &plane.sphere {
            let mass = model.templates[1].mass;
            return match (bound, carrier) {
                (true, true) => rod::bound(p, sphere, mass, delta),
                (true, false) => sphere.move_bound_by(p, delta[0], delta[1]),
                (false, true) => rod::diffuse(p, sphere, mass, delta),
                (false, false) => {
                    crate::sphere::move_free(p, delta, angles, sphere.radius - sphere.shift)
                }
            };
        }
        if carrier {
            return rod::plane::propagate(
                p,
                model.size,
                if bound { 0. } else { plane.shift },
                delta,
            );
        }
        if bound {
            if p.offsets.len() > 2 {
                let center = p.center;
                crate::rigid::apply(
                    std::slice::from_mut(p),
                    &[0],
                    center,
                    model.size,
                    delta,
                    [0.; 3],
                )?;
            } else {
                for (k, &v) in delta.iter().enumerate().take(2) {
                    let wall = model.size[k] / 2.;
                    p.center[k] = reflect(p.center[k] + v, -wall, wall);
                }
            }
        } else {
            let mut size = model.size;
            let mid = (plane.floor + size[2] / 2.) * 0.5;
            size[2] -= 2. * mid;
            p.center[2] -= mid;
            p.move_box(size, delta, angles)?;
            p.center[2] += mid;
        }
        Ok(())
    }
}

impl Simulation<'_> {
    /// Bound implicit sites. These do not belong to the explicit link graph.
    pub fn surface_bound(&self) -> usize {
        if self.model.multi_anchor() {
            return self.sites.anchor_sites.iter().map(Vec::len).sum();
        }
        self.sites.attached.iter().filter(|&&v| v).count()
    }
    /// Live particle IDs and their occupied implicit sites in trajectory order.
    /// A particle with no implicit sites contributes zero.
    pub fn particle_surface_counts(&self) -> impl Iterator<Item = (crate::ParticleId, usize)> + '_ {
        let multi = self.model.multi_anchor();
        self.particle_ids().enumerate().map(move |(i, id)| {
            let count = if multi {
                self.sites.anchor_sites[i].len()
            } else {
                usize::from(self.sites.attached.get(i).copied().unwrap_or(false))
            };
            (id, count)
        })
    }
    /// Occupied sites of the v15 multi-anchor surface. Other models
    /// return no endpoints. Site order follows the release cursor.
    pub fn multi_anchor_endpoints(&self) -> impl Iterator<Item = crate::Endpoint> + '_ {
        self.particle_ids()
            .zip(self.sites.anchor_sites.iter())
            .flat_map(|(id, sites)| {
                sites
                    .iter()
                    .map(move |&site| crate::Endpoint::new(id.0, site))
            })
    }

    /// Remaining capacity of an implicit surface, if present.
    pub fn surface_free(&self) -> Option<usize> {
        self.model
            .uses_implicit_surface()
            .then(|| self.model.templates[0].copies - self.surface_bound())
    }

    pub(crate) fn advance_implicit(
        &mut self,
        plane: &Surface,
        owns: impl Fn(usize) -> bool,
    ) -> Result<()> {
        let model = self.model;
        self.advance_implicit_by(plane, owns, |_, p, motion| motion.apply(model, plane, p))
    }

    pub(crate) fn advance_implicit_by(
        &mut self,
        plane: &Surface,
        owns: impl Fn(usize) -> bool,
        mut apply: impl FnMut(usize, &mut Particle, Motion) -> Result<()>,
    ) -> Result<()> {
        let carrier = self.sites.carrier.is_some();
        let model = self.model;
        let rod = &model.templates[1];
        let mut released = vec![false; self.population()];
        for (i, released_now) in released.iter_mut().enumerate() {
            if self.sites.attached[i] && (self.rng.uniform() < plane.release || model.force_dissoc)
            {
                self.sites.attached[i] = false;
                *released_now = true;
                self.log_surface(Action::Break, i, plane.site);
                let p = &mut self.particles[i];
                if let Some(sphere) = &plane.sphere {
                    if self.sites.carrier.is_some() {
                        rod::release(p, sphere)?;
                    } else {
                        sphere.release(p)?;
                    }
                } else if carrier {
                    rod::plane::release(p, plane.site, model.size, plane.shift)?;
                } else {
                    p.center[2] = plane.floor - p.offsets[plane.site][2];
                }
            }
        }
        let (mut available, mut products) = if let Some(c) = &plane.change {
            let free = c.populations(self.sites.lipid_conversions);
            (free[c.source], free[c.target])
        } else {
            (self.surface_free().unwrap(), 0)
        };
        // The serial search queues candidates against a single occupancy
        // snapshot after release. The final site may then be claimed while
        // those candidates are being visited in particle order.
        let mut channels = [(false, plane.kernel, available), (true, plane.kernel, 0)];
        if let Some(change) = &plane.change {
            if let Some(reverse) = change.reverse {
                channels[1] = (true, reverse, products);
                if change.target < change.source {
                    channels.reverse();
                }
            }
        }
        for (i, &was_released) in released.iter().enumerate() {
            let p = &mut self.particles[i];
            if self.sites.attached[i] {
                let delta = self
                    .rng
                    .displacement([plane.diffusion, plane.diffusion, 0.], model.dt);
                if plane.sphere.is_some() {
                    self.rng.discard_retry_axes(false);
                }
                if owns(i) {
                    apply(
                        i,
                        p,
                        Motion {
                            bound: true,
                            carrier,
                            delta,
                            angles: [0.; 3],
                        },
                    )?;
                }
                continue;
            }
            let z = if let Some(sphere) = &plane.sphere {
                sphere.gap(p)
            } else {
                // Measure from the carrier site, above the physical floor.
                let lipid = model.templates[0].sites[0].offset[2];
                (p.center[2] + p.offsets[plane.site][2] + model.size[2] / 2. - lipid).abs()
            };
            if z < plane.limit && channels.iter().any(|c| c.2 > 0) {
                let mut scan = crate::selection::Selection::new(model.force_assoc);
                for (reverse, kernel, count) in channels {
                    if count == 0 {
                        continue;
                    }
                    let draw = scan.draw(&mut self.rng);
                    let live = if reverse { products } else { available };
                    if !was_released
                        && live > 0
                        && scan.consider(
                            reverse,
                            kernel.planar(z, count as f64 / plane.area)?,
                            draw,
                        )
                    {
                        break;
                    }
                }
                if let Some(reverse) = scan.picked {
                    if plane.change.is_some() {
                        // This is a transient encounter. Return the catalyst
                        // to the freely diffusing side of the reflecting wall
                        // and finish its visit without recording an attachment.
                        if owns(i) {
                            if let Some(sphere) = &plane.sphere {
                                sphere.attach(p, &model.templates)?;
                                crate::sphere::reflect_group(
                                    std::slice::from_mut(p),
                                    [0.; 3],
                                    sphere.radius - sphere.shift,
                                )?;
                            } else if plane.staged.is_some() {
                                self.align_capture(
                                    i,
                                    plane.floor + 0.5 * model.size[2],
                                    plane.site,
                                )?;
                            } else {
                                plane.attach(p, model.size);
                            }
                        }
                        if reverse {
                            self.sites.lipid_conversions -= 1;
                            products -= 1;
                            available += 1;
                        } else {
                            self.sites.lipid_conversions += 1;
                            available -= 1;
                            products += 1;
                        }
                        continue;
                    }
                    if let Some(carrier) = &mut self.sites.carrier {
                        if let Some(sphere) = &plane.sphere {
                            rod::attach(p, sphere, &model.templates, carrier, owns(i))?;
                        } else if owns(i) {
                            let theta = plane.staged.ok_or("missing planar rod angles")?.theta;
                            rod::plane::attach(
                                p,
                                model,
                                plane.site,
                                theta,
                                plane.radius,
                                plane.shift,
                                carrier,
                            )?;
                        } else {
                            // All ranks keep the same shared pose, even if another
                            // rank is responsible for the newly captured rod.
                            *carrier =
                                rod::Carrier::plane(model, p.center[0] + 0.1, p.center[1] - 0.1);
                        }
                    } else if owns(i) {
                        if let Some(sphere) = &plane.sphere {
                            sphere.attach(p, &model.templates)?;
                        } else if plane.staged.is_some() {
                            self.align_capture(i, plane.floor + 0.5 * model.size[2], plane.site)?;
                        } else {
                            plane.attach(p, model.size);
                        }
                    }
                    self.sites.attached[i] = true;
                    self.log_surface(Action::Bond, i, plane.site);
                    available -= 1;
                    self.associations.total = self
                        .associations
                        .total
                        .checked_add(1)
                        .ok_or("surface count overflow")?;
                    continue;
                }
            }
            if !was_released {
                let delta = self.rng.displacement(rod.d, model.dt);
                let angles = self.rng.displacement(rod.dr, model.dt);
                if owns(i) {
                    apply(
                        i,
                        p,
                        Motion {
                            bound: false,
                            carrier,
                            delta,
                            angles,
                        },
                    )?;
                }
            }
        }
        if self.iteration == 0 {
            // The implicit carrier itself draws a proposal only on step one.
            let delta = self
                .rng
                .displacement(rod::carrier_diffusion(&model.templates[0]), model.dt);
            if let Some(carrier) = &mut self.sites.carrier {
                if let Some(sphere) = &plane.sphere {
                    carrier.advance(sphere.radius, model.templates[0].mass, delta)?;
                } else {
                    carrier.advance_plane(model.size, delta);
                }
            }
            if plane.sphere.is_some() {
                self.rng.discard_retry_axes(false);
            }
        }
        Ok(())
    }
}

impl Simulation<'_> {
    pub(crate) fn validate_implicit(&self, plane: &Surface) -> Result<()> {
        let bound = self.surface_bound();
        if let Some(c) = &plane.change {
            let n = self.sites.lipid_conversions;
            if !c.valid_extent(n)
                || n.unsigned_abs() > self.iteration.saturating_mul(self.population() as u64)
                || self.association_count() != 0
                || bound != 0
            {
                return Err("inconsistent free lipid conversions".into());
            }
        }
        if bound > plane.capacity
            || bound as u64 > self.association_count()
            || (bound as u64 != self.association_count()
                && !self.model.force_dissoc
                && !self.model.single_surfaces().any(|s| s.release > 0.))
            || (bound > 0
                && !self.model.force_assoc
                && !self.model.single_surfaces().any(|s| s.serial_rates[0] > 0.))
        {
            return Err("impossible implicit binding counters".into());
        }

        for (i, p) in self.particles.iter().enumerate() {
            if p.kind != 1 || p.id.0 != i as u64 {
                return Err("invalid implicit model particle".into());
            }
            if let Some(sphere) = &plane.sphere {
                sphere.validate(p, self.sites.attached[i])?;
                continue;
            }
            let half = crate::sphere::length(self.model.templates[1].sites[plane.site].offset);
            let leg = p.offsets[plane.site];
            let distance = crate::spatial::distance;
            if p.offsets.len() > 2 {
                crate::angles::validate_pose(&self.model.templates[1], &p.offsets)?;
            }
            if (distance(leg, [0.; 3]) - half).abs() > 1e-8 * half
                || (p.offsets.len() == 2
                    && distance(p.offsets[plane.site ^ 1], leg.map(|v| -v)) > 1e-8 * half)
                || (self.sites.attached[i]
                    && (!self.model.matches_surface_height(p)
                        || distance(leg, [0., 0., -half]) > 1e-8 * half))
            {
                return Err("corrupt implicit surface geometry".into());
            }
        }
        Ok(())
    }
}
