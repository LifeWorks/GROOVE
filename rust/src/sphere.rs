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
    length(p.center) <= r && p.offsets.iter().all(|&v| length(plus(p.center, v)) <= r)
}

pub(crate) fn carrier(r: f64, rng: &mut Rng) -> Result<()> {
    for _ in 0..1024 {
        let c = [r; 3].map(|x| 2. * x * rng.uniform() - x);
        if length(c) <= r {
            return Ok(());
        }
    }
    Err("cannot initialize spherical carrier".into())
}

fn transport(center: Vec3, next: Vec3) -> Result<[f64; 4]> {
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
pub(crate) fn reflect_group(group: &mut [Particle], mut step: Vec3, limit: f64) -> Result<()> {
    for _ in 0..64 {
        let mut furthest = [0.; 3];
        for p in group.iter() {
            let center = plus(p.center, step);
            for v in std::iter::once([0.; 3]).chain(p.offsets.iter().copied()) {
                let site = plus(center, v);
                if length(site) > length(furthest) {
                    furthest = site;
                }
            }
        }
        let norm = length(furthest);
        if norm <= limit {
            for p in group {
                p.center = plus(p.center, step);
            }
            return Ok(());
        }
        step = plus(step, furthest.map(|v| v * (-2. * (norm - limit) / norm)));
    }
    Err("spherical reflection did not converge".into())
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

    pub fn diffuse(&self, p: &mut Particle, rod: &Template, dt: f64, rng: &mut Rng) -> Result<()> {
        let delta = rng.displacement(rod.d, dt);
        let rotation = euler(rng.displacement(rod.dr, dt));
        for leg in &mut p.offsets {
            *leg = rotate(rotation, *leg);
        }
        reflect_group(std::slice::from_mut(p), delta, self.radius - self.shift)
    }

    /// The supported pair has parallel, equal legs and a perpendicular
    /// soluble bond. Place the two outer sites at the ends of a chord.
    pub fn align_pair(&self, particles: &mut [Particle], i: usize, j: usize) -> Result<()> {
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
            p.offsets[0] = normal.map(|x| -self.leg * x);
            p.offsets[1] = normal.map(|x| self.leg * x);
        }
        Ok(())
    }

    pub fn move_pair(&self, pair: &mut [Particle], d: f64, dt: f64, rng: &mut Rng) -> Result<()> {
        let [dx, dy, _] = rng.displacement([d, d, 0.], dt);
        rng.discard_retry_axes(false);
        let mid = plus(pair[0].center, pair[1].center).map(|v| v * 0.5);
        let q = transport(mid, self.translate(mid, dx, dy)?)?;
        for p in pair {
            p.center = rotate(q, p.center);
            for leg in &mut p.offsets {
                *leg = rotate(q, *leg);
            }
        }
        Ok(())
    }

    pub fn move_bound(&self, p: &mut Particle, d: f64, dt: f64, rng: &mut Rng) -> Result<()> {
        let [dx, dy, _] = rng.displacement([d, d, 0.], dt);
        // The serial solver samples all three rotation angles even when
        // spinning the radial rod has no visible effect.
        rng.discard_retry_axes(false);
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
        if p.offsets.len() != 1 + usize::from(self.staged.is_some())
            || !inside(p, self.radius + 1e-8)
            || (length(p.offsets[0]) - self.leg).abs() > self.leg * 1e-8
            || (self.staged.is_some() && length(plus(p.offsets[0], p.offsets[1])) > self.leg * 1e-8)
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
        let mut p = Particle::create(crate::ParticleId(0), 1, rod, model.size, &mut rng).unwrap();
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
    fn reflection_covers_multiple_diameters() {
        let model =
            crate::Model::load("../sample_inputs/VALIDATE_SUITE/sphere/parms_sphere.inp").unwrap();
        let rod = &model.templates[1];
        let sphere = sphere();
        let mut rng = Rng::new(7);
        let mut p = Particle::create(crate::ParticleId(0), 1, rod, model.size, &mut rng).unwrap();
        for _ in 0..32 {
            sphere.diffuse(&mut p, rod, 1e4, &mut rng).unwrap();
            assert!(inside(&p, sphere.radius - sphere.shift));
            assert!((length(p.offsets[0]) - 0.5).abs() < 1e-11);
        }
    }
}
