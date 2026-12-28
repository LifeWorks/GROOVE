//! Reflection in a spherical container and diffusion along its surface.
use crate::{
    input::{Template, Vec3},
    math::{euler, rotate, Rng},
    simulation::Particle,
    spatial::distance,
    Result,
};

pub(crate) fn length(v: Vec3) -> f64 {
    distance(v, [0.; 3])
}

// The serial 2D encounter kernel uses the mean radius of the two
// reacting sites. The physical collision tests still use their chord.
pub(crate) fn encounter_arc(a: Vec3, b: Vec3) -> f64 {
    let (r, s) = (length(a), length(b));
    if r == 0. || s == 0. {
        return distance(a, b);
    }
    let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    (r + s) * 0.5 * (dot / r / s).clamp(-1., 1.).acos()
}

fn plus(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|k| a[k] + b[k])
}

fn radial(v: Vec3, r: f64) -> Result<Vec3> {
    let norm = length(v);
    if norm == 0. || !norm.is_finite() {
        return Err("undefined radial direction".into());
    }
    Ok(v.map(|x| r * (x / norm)))
}

pub(crate) fn inside(p: &Particle, r: f64) -> bool {
    inside_at(p.center, &p.offsets, r)
}

pub(crate) fn inside_at(center: Vec3, offsets: &[Vec3], r: f64) -> bool {
    length(center) <= r && offsets.iter().all(|&v| length(plus(center, v)) <= r)
}

pub(crate) fn carrier(r: f64, rng: &mut Rng) -> Result<Vec3> {
    for _ in 0..1024 {
        let c = [r; 3].map(|x| 2. * x * rng.uniform() - x);
        if length(c) <= r {
            return Ok(c);
        }
    }
    Err("cannot initialize spherical carrier".into())
}

pub(crate) fn transport(center: Vec3, next: Vec3) -> Result<[f64; 4]> {
    let [a, b, c] = radial(center, 1.)?;
    let [x, y, z] = radial(next, 1.)?;
    let axis = [b * z - c * y, c * x - a * z, a * y - b * x];
    let sine = length(axis);
    let cosine = a * x + b * y + c * z;
    if sine > 1e-14 {
        let (s, w) = (0.5 * sine.atan2(cosine)).sin_cos();
        let [i, j, k] = radial(axis, s)?;
        Ok([w, i, j, k])
    } else if cosine < 0. {
        Err("ambiguous antipodal surface motion".into())
    } else {
        Ok([1., 0., 0., 0.])
    }
}

// Reflect all members together using the furthest center or site.
// An extreme jump may require another reflection on the far side.
pub(crate) fn reflect_group(group: &mut [Particle], step: Vec3, limit: f64) -> Result<()> {
    // Only sites near or beyond the wall can set a reflection direction.
    // Keep the original norm and tie order there and at extreme scales.
    let square = limit * limit;
    let interior = if limit > 0. && square.is_normal() {
        square * (1. - 32. * f64::EPSILON)
    } else {
        0.
    };
    reflect_sites(group, step, limit, interior)
}

fn reflect_sites(group: &mut [Particle], mut step: Vec3, limit: f64, interior: f64) -> Result<()> {
    for _ in 0..64 {
        let mut furthest = [0.; 3];
        let mut norm = 0.;
        for p in group.iter() {
            let center = plus(p.center, step);
            for v in std::iter::once([0.; 3]).chain(p.offsets.iter().copied()) {
                let site = plus(center, v);
                let [x, y, z] = site;
                if x * x + y * y + z * z < interior {
                    continue;
                }
                let extent = length(site);
                if !extent.is_finite() {
                    return Err("non-finite spherical displacement".into());
                }
                if extent > norm {
                    furthest = site;
                    norm = extent;
                }
            }
        }
        if norm <= limit {
            for p in group {
                p.center = plus(p.center, step);
            }
            return Ok(());
        }
        // A point remains on the same diameter through every bounce.
        // Fold very large steps directly rather than exhausting the retry limit.
        if norm > 4. * limit && group.len() == 1 && group[0].offsets.iter().all(|&v| v == [0.; 3]) {
            let folded = crate::math::reflect(norm, -limit, limit);
            let center = furthest.map(|x| (x / norm) * folded);
            if length(center) <= limit {
                group[0].center = center;
                return Ok(());
            }
            step = std::array::from_fn(|i| center[i] - group[0].center[i]);
            continue;
        }
        // Match Coord::get_magnitude when computing the serial correction.
        // Fall back to hypot for extreme values and grazing contact.
        let [x, y, z] = furthest;
        let direct = (x * x + y * y + z * z).sqrt();
        if direct.is_finite() && direct > limit {
            norm = direct;
        }
        step = plus(step, furthest.map(|v| v * (-2. * (norm - limit) / norm)));
    }
    Err("spherical reflection did not converge".into())
}

pub(crate) fn rotate_group(particles: &mut [Particle], center: Vec3, angles: Vec3) {
    let q = euler(angles);
    for p in particles {
        let local = std::array::from_fn(|k| p.center[k] - center[k]);
        p.center = plus(center, rotate(q, local));
        for v in &mut p.offsets {
            *v = rotate(q, *v);
        }
    }
}

pub(crate) fn move_free(p: &mut Particle, delta: Vec3, angles: Vec3, limit: f64) -> Result<()> {
    let rotation = euler(angles);
    for leg in &mut p.offsets {
        *leg = rotate(rotation, *leg);
    }
    reflect_group(std::slice::from_mut(p), delta, limit)
}

#[derive(Debug)]
pub(crate) struct Sphere {
    pub radius: f64,
    pub site: usize,
    pub staged: Option<crate::AssociationAngles>,
    pub shift: f64,
    pub leg: f64,
    pub lipid: f64,
    pub contact: f64,
}

impl Sphere {
    pub fn gap(&self, p: &Particle) -> f64 {
        (self.radius - length(plus(p.center, p.offsets[self.site]))).abs()
    }
    pub fn attach(&self, p: &mut Particle, templates: &[Template]) -> Result<()> {
        crate::angles::spherical_capture(p, templates, self)
    }

    pub fn release(&self, p: &mut Particle) -> Result<()> {
        let leg = p.offsets[self.site];
        let site = radial(plus(p.center, leg), self.radius - self.shift)?;
        p.center = std::array::from_fn(|k| site[k] - leg[k]);
        Ok(())
    }

    #[cfg(test)]
    pub fn diffuse(&self, p: &mut Particle, rod: &Template, dt: f64, rng: &mut Rng) -> Result<()> {
        let (delta, angles) = crate::simulation::sample_motion(rod, dt, rng);
        move_free(p, delta, angles, self.radius - self.shift)
    }

    /// The supported pair has parallel, equal legs and a perpendicular
    /// soluble bond. Place the two outer sites at the ends of a chord.
    pub fn align_pair(
        &self,
        particles: &mut [Particle],
        i: usize,
        j: usize,
        plane: &crate::reservoir::Reservoir,
    ) -> Result<()> {
        let [a, b] = [i, j].map(|k| particles[k].center);
        let normal = radial(plus(a, b), 1.)?;
        let delta: Vec3 = std::array::from_fn(|k| b[k] - a[k]);
        let projection: f64 = delta.iter().zip(normal).map(|(x, y)| x * y).sum();
        let tangent = std::array::from_fn(|k| delta[k] - projection * normal[k]);
        let half = self.contact / 2.;
        let axis = radial(tangent, half)?;
        let height = (self.radius * self.radius - half * half).sqrt() - self.leg;
        for (index, sign) in [(i, -1.), (j, 1.)] {
            let p = &mut particles[index];
            p.center = std::array::from_fn(|k| height * normal[k] + sign * axis[k]);
            let site = plane.site(p.kind);
            p.offsets[site ^ 1] = normal.map(|x| -self.leg * x);
            p.offsets[site] = normal.map(|x| self.leg * x);
        }
        Ok(())
    }

    pub fn move_group(
        &self,
        particles: &mut [Particle],
        center: Vec3,
        d: f64,
        dt: f64,
        rng: &mut Rng,
    ) -> Result<()> {
        let [dx, dy, _] = rng.displacement([d, d, 0.], dt);
        rng.discard_retry_axes(false);
        let q = transport(center, self.translate(center, dx, dy)?)?;
        for p in particles {
            p.center = rotate(q, p.center);
            for v in &mut p.offsets {
                *v = rotate(q, *v);
            }
        }
        Ok(())
    }

    pub fn move_pair(&self, pair: &mut [Particle], d: f64, dt: f64, rng: &mut Rng) -> Result<()> {
        let mid = plus(pair[0].center, pair[1].center).map(|v| v * 0.5);
        self.move_group(pair, mid, d, dt, rng)
    }

    pub fn move_bound(&self, p: &mut Particle, d: f64, dt: f64, rng: &mut Rng) -> Result<()> {
        let [dx, dy, _] = rng.displacement([d, d, 0.], dt);
        // The serial solver samples all three rotation angles even when
        // spinning the radial rod has no visible effect.
        rng.discard_retry_axes(false);
        self.move_bound_by(p, dx, dy)
    }

    pub(crate) fn move_bound_by(&self, p: &mut Particle, dx: f64, dy: f64) -> Result<()> {
        let next = self.translate(p.center, dx, dy)?;
        if self.staged.is_some() {
            // Transport the tilted rod along the great circle between
            // the old and new center directions.
            let q = transport(p.center, next)?;
            for leg in &mut p.offsets {
                *leg = rotate(q, *leg);
            }
            p.center = next;
            let site = plus(next, p.offsets[self.site]);
            let r = length(site);
            if r > self.radius {
                p.center = plus(next, radial(site, 2. * (self.radius - r))?);
            }
            return Ok(());
        }
        // The serial solver adds the displacement of the projected point
        // to the original center. Reflect any overshoot of the outer site.
        let max_center = self.radius - self.leg;
        let r = length(next);
        p.center = if r > max_center {
            radial(next, 2. * max_center - r)?
        } else {
            next
        };
        p.offsets[0] = radial(p.center, self.leg)?;
        Ok(())
    }

    fn translate(&self, center: Vec3, dx: f64, dy: f64) -> Result<Vec3> {
        let dir = radial(center, 1.)?;
        let step = dx.hypot(dy);
        if step == 0. {
            return Ok(center);
        }
        let [x, y, z] = dir;
        let rho = x.hypot(y);
        let east = if rho < 1e-14 {
            [0., 1., 0.]
        } else {
            [-y / rho, x / rho, 0.]
        };
        let north = [-z * east[1], z * east[0], rho];
        let (s, c) = (step / self.radius).sin_cos();
        Ok(std::array::from_fn(|k| {
            center[k]
                + self.radius * ((c - 1.) * dir[k] + s * (dx * east[k] + dy * north[k]) / step)
        }))
    }

    pub fn validate(&self, p: &Particle, attached: bool) -> Result<()> {
        let rod = p.offsets.len() <= 2;
        if self.site >= p.offsets.len()
            || (rod && p.offsets.len() != 1 + usize::from(self.staged.is_some()))
            || !inside(p, self.radius + 1e-8)
            || (length(p.offsets[self.site]) - self.leg).abs() > self.leg * 1e-8
            || (rod
                && self.staged.is_some()
                && length(plus(p.offsets[0], p.offsets[1])) > self.leg * 1e-8)
            || (attached
                && (self.gap(p) > self.leg
                    || distance(p.offsets[self.site], radial(p.center, self.leg)?)
                        > if self.staged.is_some() {
                            2. * self.leg * self.contact / self.radius + 1e-8
                        } else {
                            1e-8
                        }))
        {
            return Err("invalid spherical particle or attachment".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serial_encounter_arc_uses_both_site_radii() {
        let x = [2., 0., 0.];
        let y = [0., 4., 0.];
        let arc = encounter_arc(x, y);
        assert!((arc - 1.5 * std::f64::consts::PI).abs() < 1e-14);
        assert!(arc > distance(x, y));
        assert_eq!(encounter_arc(y, x), arc);
        assert_eq!(encounter_arc(x, x), 0.);
        assert_eq!(encounter_arc(x, [0.; 3]), 2.);
    }

    fn sphere() -> Sphere {
        Sphere {
            radius: 100.,
            site: 0,
            staged: None,
            leg: 0.5,
            lipid: 0.5,
            shift: 0.68,
            contact: 1.,
        }
    }
    #[test]
    fn poles_zero_motion_and_rotation_symmetry() {
        let sphere = sphere();
        for z in [-99.5, 99.5] {
            let p = [0., 0., z];
            assert_eq!(sphere.translate(p, 0., 0.).unwrap(), p);
            let a = sphere.translate(p, 1., 0.).unwrap();
            let b = sphere.translate(p, 0., 1.).unwrap();
            assert!(a[0].abs() < 1e-14 && b[1].abs() < 1e-14);
            assert!((a[1].abs() - b[0].abs()).abs() < 1e-14);
            assert!((a[2] - b[2]).abs() < 1e-14);
            assert!((length(a) - 99.5).abs() < 0.001);
        }
    }
    #[test]
    fn tilted_capture_transport_and_release() {
        let model = crate::Model::load("../sample_inputs/testAdd/sphere/1/parms.inp").unwrap();
        let sphere = model.implicit.as_ref().unwrap().sphere.as_ref().unwrap();
        let rod = &model.templates[1];
        let mut rng = Rng::new(7);
        let mut p = Particle::create(crate::ParticleId(0), 1, &model, &mut rng).unwrap();
        p.center = [0.; 3];
        assert!(sphere.attach(&mut p, &model.templates).is_err());
        for z in [-68.9, 68.9] {
            p.center = [0., 0., z];
            sphere.attach(&mut p, &model.templates).unwrap();
            sphere.validate(&p, true).unwrap();
            assert!(sphere.gap(&p) < 1e-10);
            for _ in 0..32 {
                sphere.move_bound(&mut p, 0.5, 0.1, &mut rng).unwrap();
                sphere.validate(&p, true).unwrap();
                let radial_leg = radial(p.center, sphere.leg).unwrap();
                assert!((0.001..0.002).contains(&distance(radial_leg, p.offsets[sphere.site])));
            }
            let mut broken = p.clone();
            broken.offsets[0] = broken.offsets[1];
            assert!(sphere.validate(&broken, true).is_err());
            broken.offsets.clear();
            assert!(sphere.validate(&broken, true).is_err());
            let pose = p.offsets.clone();
            sphere.release(&mut p).unwrap();
            assert!((sphere.gap(&p) - sphere.shift).abs() < 1e-10);
            assert_eq!(p.offsets, pose);
            for _ in 0..16 {
                sphere.diffuse(&mut p, rod, 1000., &mut rng).unwrap();
                assert!(inside(&p, sphere.radius - sphere.shift));
                sphere.validate(&p, false).unwrap();
            }
        }
    }
    #[test]
    fn interior_filter_matches_full_norm_for_translations_and_wall_contacts() {
        for radius in [1e-170_f64, 1., 1e170] {
            let particle = |id, x| Particle {
                id: crate::ParticleId(id),
                kind: 0,
                center: [x, 0., 0.],
                offsets: vec![[0.25 * radius, 0., 0.], [0., 0.125 * radius, 0.]],
                states: vec![0; 2],
            };
            let wall = 0.5 * radius;
            for shift in [0., wall.next_down(), wall, wall.next_up(), 0.8 * radius] {
                let step = [shift, 0., 0.];
                let mut actual = [particle(0, 0.), particle(1, 0.25 * radius)];
                let mut reference = actual.clone();
                reflect_sites(&mut reference, step, radius, 0.).unwrap();
                reflect_group(&mut actual, step, radius).unwrap();
                for (a, b) in actual.iter().zip(&reference) {
                    assert_eq!(a.center.map(f64::to_bits), b.center.map(f64::to_bits));
                    assert_eq!(a.offsets, b.offsets);
                }
            }
        }
    }

    #[test]
    fn point_crosses_more_than_the_iteration_limit() {
        let mut p = Particle {
            id: crate::ParticleId(0),
            kind: 0,
            center: [0.; 3],
            offsets: vec![[0.; 3]],
            states: vec![0],
        };
        for (dx, expected) in [(4000.25, 0.25), (-4000.25, -0.25), (4002.25, -0.25)] {
            p.center = [0.; 3];
            reflect_group(std::slice::from_mut(&mut p), [dx, 0., 0.], 1.).unwrap();
            assert_eq!(p.center, [expected, 0., 0.]);
        }
        let before = p.center;
        assert!(reflect_group(std::slice::from_mut(&mut p), [f64::NAN, 0., 0.], 1.).is_err());
        assert_eq!(before, p.center);
    }

    #[test]
    fn reflection_covers_multiple_diameters() {
        let model =
            crate::Model::load("../sample_inputs/VALIDATE_SUITE/sphere/parms_sphere.inp").unwrap();
        let rod = &model.templates[1];
        let sphere = sphere();
        let mut rng = Rng::new(7);
        let mut p = Particle::create(crate::ParticleId(0), 1, &model, &mut rng).unwrap();
        for _ in 0..32 {
            sphere.diffuse(&mut p, rod, 1e4, &mut rng).unwrap();
            assert!(inside(&p, sphere.radius - sphere.shift));
            assert!((length(p.offsets[0]) - 0.5).abs() < 1e-11);
        }
    }
}
