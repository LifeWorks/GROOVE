//! Two-site rods with zero angular diffusivity. The virtual carrier can be
//! thousands of times shorter than the separation between the two sites.
//! Work in world coordinates until the final pose has been accepted. An
//! extra subtraction followed by addition can change the next bend axis.
pub(crate) mod plane;
mod transport;
use super::{add, cross, dot, sub, Result, Vec3, PI};
use crate::{input::Template, math::Rng, simulation::Particle, sphere::Sphere};
pub(super) fn length(v: Vec3) -> f64 {
    dot(v, v).sqrt()
}
pub(super) fn unit(v: Vec3) -> Result<Vec3> {
    let m = length(v);
    if !m.is_finite() || m == 0. {
        return Err("undefined spherical rod axis".into());
    }
    Ok(v.map(|x| x / m))
}

pub(super) fn angle(a: Vec3, b: Vec3) -> f64 {
    let c = dot(a, b) / (length(a) * length(b));
    if (c.abs() - 1.).abs() < 1e-12 {
        c.signum().acos()
    } else {
        c.clamp(-1., 1.).acos()
    }
}

type Q = [f64; 4];
fn norm([a, b, c, d]: Q) -> f64 {
    a * a + b * b + c * c + d * d
}
pub(super) fn rotation([x, y, z]: Vec3, t: f64) -> Q {
    let (s, c) = (t / 2.).sin_cos();
    [c, x * s, y * s, z * s]
}
pub(super) fn normalized(q: Q) -> Q {
    let scale = 1. / norm(q).sqrt();
    q.map(|x| x * scale)
}
fn mul([w, x, y, z]: Q, [a, b, c, d]: Q) -> Q {
    [
        w * a - x * b - y * c - z * d,
        w * b + x * a + y * d - z * c,
        w * c + y * a + z * b - x * d,
        w * d + z * a + x * c - y * b,
    ]
}
pub(crate) fn apply(q: Q, [a, b, c]: Vec3) -> Vec3 {
    let [w, x, y, z] = q;
    let s = 1. / norm(q);
    let inv = [w * s, -x * s, -y * s, -z * s];
    let [_, i, j, k] = mul(mul(q, [0., a, b, c]), inv);
    [i, j, k]
}

// The serial rotations evaluate q * v * inverse(q). Retain the order of
// operations even for a normalized quaternion and an axis of unit length.
pub(crate) fn initial_offsets(center: Vec3, t: &Template, rng: &mut Rng) -> Vec<Vec3> {
    let q = loop {
        let q = std::array::from_fn(|_| 2. * rng.uniform() - 1.);
        if norm(q) > 0. {
            break normalized(q);
        }
    };
    t.sites
        .iter()
        .map(|s| {
            let local = sub(add(center, s.offset), center);
            sub(add(center, apply(q, local)), center)
        })
        .collect()
}

#[derive(Clone, Copy)]
pub(crate) struct Carrier {
    pub center: Vec3,
    pub site: Vec3,
}

// Match the order used to initialize the serial RS3D table. Retain
// the robust kernel result if this direct expression loses range.
pub(crate) fn reflection_shift(
    body: &Template,
    surface: &Template,
    radius: f64,
    rate: f64,
    fallback: f64,
) -> f64 {
    let mobility = body
        .d
        .into_iter()
        .zip(surface.d)
        .map(|(a, b)| (1. / 3.) * (a + b))
        .sum::<f64>();
    let shift = radius * rate * 2. / (rate * 2. + 4. * PI * radius * mobility);
    if shift.is_finite() && (shift > 0. || rate == 0.) {
        shift
    } else {
        fallback
    }
}

// The serial surface complex rounds its in-plane mobility before
// motion, angle sharing and candidate evaluation.
pub(crate) fn carrier_diffusion(t: &Template) -> Vec3 {
    let d = crate::plane::quantize(t.d[0].recip().recip());
    [d, d, 0.]
}

fn rotation_weights(rod: &Template, carrier: &Template) -> [f64; 2] {
    [rod.d, carrier_diffusion(carrier)].map(|d| d.iter().sum::<f64>() / 3.)
}

impl Carrier {
    pub(crate) fn sample(model: &crate::Model, rng: &mut Rng) -> Result<Self> {
        if let Some(s) = model.initial_rod_sphere() {
            return Self::new(crate::sphere::carrier(s.radius, rng)?, s);
        }
        let [x, y] = [0, 1].map(|k| model.size[k] * rng.uniform() - model.size[k] / 2.);
        Ok(Self::plane(model, x, y))
    }

    pub(crate) fn new(point: Vec3, s: &Sphere) -> Result<Self> {
        let center = unit_radius(point, s.radius)?;
        let site = center.map(|x| (s.radius - s.lipid) * x / s.radius);
        Ok(Self { center, site })
    }

    pub(crate) fn validate(self, s: &Sphere, initial: bool) -> Result<()> {
        let r = length(self.center);
        let leg = sub(self.site, self.center);
        let expected = unit_radius(self.center, -s.lipid)?;
        let tol = (1e-8 * s.lipid).max(128. * f64::EPSILON * (s.radius + s.contact));
        if !r.is_finite()
            || !length(leg).is_finite()
            || length(leg) == 0.
            || length(sub(leg, expected)) > tol
            || ((r - s.radius).abs() > tol
                && (initial || (r - (s.radius + s.contact + s.lipid)).abs() > tol))
        {
            return Err("invalid spherical carrier pose".into());
        }
        Ok(())
    }

    // Only the first iteration propagates the carrier. At other steps the
    // next association reads its old leg length before replacing both points.
    pub(crate) fn advance(&mut self, r: f64, mass: f64, d: Vec3) -> Result<()> {
        (self.center, self.site) = initial_step(self.center, self.site, r, mass, d)?;
        Ok(())
    }
}

fn unit_radius(point: Vec3, r: f64) -> Result<Vec3> {
    let n = length(point);
    if n == 0. || !n.is_finite() {
        return Err("undefined spherical direction".into());
    }
    Ok(point.map(|x| r / n * x))
}

// In the virtual partner both site entries represent the same point.
#[derive(Clone, Copy)]
struct Pose {
    center: Vec3,
    site: Vec3,
    other: Vec3,
}
impl Pose {
    fn read(p: &Particle, i: usize) -> Self {
        Self {
            center: p.center,
            site: add(p.center, p.offsets[i]),
            other: add(p.center, p.offsets[i ^ 1]),
        }
    }
    fn store(self, p: &mut Particle, i: usize) {
        p.center = self.center;
        p.offsets[i] = self.leg();
        p.offsets[i ^ 1] = sub(self.other, self.center);
    }
    fn leg(self) -> Vec3 {
        sub(self.site, self.center)
    }
    fn map(self, f: impl Fn(Vec3) -> Vec3) -> Self {
        Self {
            center: f(self.center),
            site: f(self.site),
            other: f(self.other),
        }
    }
    fn shift(self, d: Vec3) -> Self {
        self.map(|x| add(x, d))
    }
    fn turn(self, origin: Vec3, q: Q) -> Self {
        self.map(|x| add(apply(q, sub(x, origin)), origin))
    }
    fn correction(self, r: f64, factor: f64) -> Option<Vec3> {
        let mut point = self.center;
        for x in [self.site, self.other] {
            if length(x) > length(point) {
                point = x
            }
        }
        let n = length(point);
        (n > r).then(|| point.map(|x| factor * (r - n) / n * x))
    }
    fn reflect(self, r: f64) -> Result<Self> {
        let mut center = self.center;
        self.reflect_with_center(r, &mut center)
    }
    fn reflect_with_center(mut self, r: f64, group: &mut Vec3) -> Result<Self> {
        for _ in 0..100 {
            let Some(d) = self.correction(r, 2.) else {
                if [self.center, self.site, self.other]
                    .into_iter()
                    .all(|x| length(x) <= r)
                {
                    return Ok(self);
                }
                return Err("invalid spherical rod coordinates".into());
            };
            self = self.shift(d);
            *group = add(*group, d);
        }
        Err("spherical rod reflection did not converge".into())
    }
}

pub(crate) fn translate(p: &mut Particle, center: Vec3) {
    let d = sub(center, p.center);
    Pose::read(p, 0).shift(d).store(p, 0);
}

pub(crate) fn release(p: &mut Particle, s: &Sphere) -> Result<()> {
    let a = Pose::read(p, s.site);
    let r = s.radius - s.shift;
    let target = unit_radius(a.site, r)?;
    a.shift(sub(target, a.site)).reflect(r)?.store(p, s.site);
    Ok(())
}

pub(crate) fn diffuse(p: &mut Particle, s: &Sphere, mass: f64, mut d: Vec3) -> Result<()> {
    let a = Pose::read(p, s.site);
    let r = s.radius - s.shift;
    // The proposed motion uses the complex center. The accepted translation
    // is applied to the molecule center and each absolute site separately.
    let center = a.center.map(|x| x * mass / mass);
    let trial = a.map(|x| add(add(center, d), sub(x, center)));
    if let Some(delta) = trial.correction(r, 2.) {
        d = add(d, delta)
    }
    a.shift(d).reflect(r)?.store(p, s.site);
    Ok(())
}

fn pair(g: &mut [Pose; 2], i: usize, origin: Vec3, axis: Vec3, delta: f64, d: [f64; 2]) {
    let total = d[0] + d[1];
    for (k, x) in g.iter_mut().enumerate() {
        let change = if k == i { delta } else { -delta };
        *x = x.turn(origin, normalized(rotation(axis, change * (d[k] / total))));
    }
}

// Measure the signed twist after aligning the separation with +z.
fn omega(g: &[Pose; 2], axis: Vec3, settings: crate::numerics::Angles) -> Result<f64> {
    let z = [0., 0., 1.];
    let a = angle(axis, z);
    let origin = g[0].site;
    let [a, b] = if a == 0. || a == PI {
        g.map(Pose::leg)
    } else {
        let q = rotation(unit(unit(cross(z, axis))?)?, -a);
        g.map(|x| x.turn(origin, q).leg())
    };
    let flat = |[x, y, _]: Vec3| [x, y, 0.];
    let (a, b) = (flat(a), flat(b));
    let t = angle(a, b);
    Ok(settings.signed(t, cross(a, b)[2] > 0.))
}

fn orient(
    g: &mut [Pose; 2],
    theta: [f64; 2],
    d: [f64; 2],
    normal: Option<Vec3>,
    settings: crate::numerics::Angles,
) -> Result<()> {
    for i in 0..2 {
        let origin = g[i].site;
        let sep = sub(origin, g[1 - i].site);
        let v = g[i].leg();
        let change = theta[i] - angle(sep, v);
        if change.abs() >= settings.rotation {
            let axis = unit(cross(sep, v)).or_else(|_| {
                let fallback = if unit(v)?[0].abs() < 0.9 {
                    [1., 0., 0.]
                } else {
                    [0., 1., 0.]
                };
                unit(cross(v, fallback))
            })?;
            pair(g, i, origin, unit(axis)?, change, d);
        }
    }
    let axis = unit(sub(g[0].site, g[1].site))?;
    let curr = omega(g, axis, settings)?;
    if !curr.is_finite() {
        return Err("undefined rod twist".into());
    }
    if !settings.keep_pole(PI, curr) && (PI - curr).abs() >= settings.rotation {
        pair(g, 0, g[1].site, axis, PI - curr, d);
    }

    // The reference tests the first candidate on the short, unscaled
    // carrier leg. Both signs can pass the component tolerance.
    let pivot = g[1].center;
    let leg = g[1].leg();
    let expected = match normal {
        Some(normal) => normal,
        None => sub(unit_radius(pivot, length(pivot) - length(leg))?, pivot),
    };
    let a = angle(expected, leg);
    if a != 0. {
        let axis = unit(cross(expected, leg)).or_else(|_| unit(cross(leg, axis)))?;
        let q = normalized(rotation(axis, a));
        let q = if sub(apply(q, leg), expected)
            .into_iter()
            .any(|x| x.abs() > 1e-8)
        {
            normalized(rotation(axis, -a))
        } else {
            q
        };
        g[0] = g[0].turn(pivot, q);
    }
    Ok(())
}

pub(crate) fn attach(
    p: &mut Particle,
    s: &Sphere,
    t: &[Template],
    carrier: &mut Carrier,
    owner: bool,
) -> Result<Vec3> {
    let lipid = length(sub(carrier.site, carrier.center));
    let center = unit_radius(p.center, s.radius + lipid + s.contact)?;
    let site = unit_radius(p.center, s.radius + s.contact)?;
    // Every rank needs the new shared position for the following capture.
    *carrier = Carrier { center, site };
    if !owner {
        return Ok(p.center);
    }
    let a = Pose::read(p, s.site);
    let sep = sub(a.site, site);
    let n = length(sep);
    if n < 1e-12 {
        return Err("undefined spherical contact".into());
    }
    let shift = sep.map(|x| -x * ((n - s.contact) / n));
    let mut g = [
        a.shift(shift),
        Pose {
            center,
            site,
            other: site,
        },
    ];
    let d = rotation_weights(&t[p.kind], &t[0]);
    let [Some(x), Some(y)] = s.staged.ok_or("missing rod angles")?.theta else {
        return Err("missing bend angles".into());
    };
    orient(&mut g, [x, y], d, None, t[0].numerics.angles)?;
    let n = length(g[0].site);
    let mut posed = g[0].shift(g[0].site.map(|x| (s.radius - n) / n * x));
    // The temporary reflection has a displacement threshold. The span
    // check then projects any residual overshoot to the physical wall.
    if let Some(d) = posed.correction(s.radius, 2.) {
        if d.iter().sum::<f64>().abs() > 1e-14 {
            posed = posed.shift(d)
        }
    }
    if let Some(d) = posed.correction(s.radius, 1.) {
        posed = posed.shift(d)
    }
    let mass = t[p.kind].mass;
    let mut group = posed.center.map(|x| x * mass / mass);
    posed
        .reflect_with_center(s.radius, &mut group)?
        .store(p, s.site);
    Ok(group)
}
// Project the center, move north by the arc length, then turn the
// displacement to the sampled direction in the tangent plane.
fn surface_step(center: Vec3, r: f64, [dx, dy, _]: Vec3) -> Result<Vec3> {
    let norm = length(center);
    if !norm.is_finite() || norm == 0. {
        return Err("invalid center for spherical motion".into());
    }
    let projected = center.map(|x| r * x / norm);
    let dl = (dx * dx + dy * dy).sqrt();
    if dl == 0. {
        return Ok(center);
    }
    let mut direction = (dx / dl).clamp(-1., 1.).acos();
    if dy < 0. {
        direction = 2. * PI - direction
    }
    let r0 = length(projected);
    let theta = (projected[2] / r0).clamp(-1., 1.).acos();
    let mut phi = (projected[0] / (r0 * theta.sin())).acos();
    if !phi.is_finite() {
        phi = 0.
    }
    if projected[1] < 0. {
        phi = 2. * PI - phi
    }
    let t = theta - dl / r0;
    let north = [
        r0 * t.sin() * phi.cos(),
        r0 * t.sin() * phi.sin(),
        r0 * t.cos(),
    ];
    let i = unit(projected)?;
    let j = unit(unit(cross([0., 0., 1.], i)).unwrap_or([0., 1., 0.]))?;
    let k = unit(unit(cross(i, j))?)?;
    let target = transport::spin(north, projected, [i, j, k], direction - PI / 2.);
    let next = add(center, sub(target, projected));
    if !length(next).is_finite() {
        return Err("invalid spherical displacement".into());
    }
    Ok(next)
}

pub(crate) fn bound(p: &mut Particle, s: &Sphere, mass: f64, delta: Vec3) -> Result<()> {
    move_bound(p, s, mass, delta, None).map(|_| ())
}

pub(crate) fn move_bound(
    p: &mut Particle,
    s: &Sphere,
    mass: f64,
    delta: Vec3,
    serial_center: Option<Vec3>,
) -> Result<Vec3> {
    let center = serial_center.unwrap_or_else(|| p.center.map(|x| x * mass / mass));
    let next = surface_step(center, s.radius, delta)?;
    if length(sub(next, center)) < 1e-8 {
        return Ok(center);
    }
    let q = crate::sphere::transport(center, next)?;
    let before = Pose::read(p, s.site);
    let mut pose = if serial_center.is_some() {
        before.map(transport::motion(center, next, q))
    } else {
        before.map(|x| add(next, apply(q, sub(x, center))))
    };
    pose.center = next;
    // The serial body updates its mass center before wall correction.
    // Apply the identical displacement to both rounded coordinates.
    let mut group = next.map(|x| x * mass / mass);
    pose.reflect_with_center(s.radius, &mut group)?
        .store(p, s.site);
    Ok(group)
}

// The carrier starts outside the sphere if the first step included
// an attachment. Transport the radial leg and restore the wall radius.
fn initial_step(c: Vec3, site: Vec3, r: f64, mass: f64, d: Vec3) -> Result<(Vec3, Vec3)> {
    let center = c.map(|x| x * mass / mass);
    let next = surface_step(center, r, d)?;
    if length(sub(next, center)) < 1e-8 {
        return Ok((c, site));
    }
    let mut c = next;
    let mut site = add(next, unit(next)?.map(|x| -length(sub(site, center)) * x));
    for _ in 0..100 {
        let dist = length(c);
        if dist <= r {
            break;
        }
        let d = c.map(|x| -2. * (dist - r) / dist * x);
        c = add(c, d);
        site = add(site, d);
    }
    if (length(c) - r).abs() > 1e-4 {
        let d = sub(c.map(|x| r / length(c) * x), c);
        c = add(c, d);
        site = add(site, d);
    }
    Ok((c, site))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carrier_and_bound_motion_at_both_poles() {
        let model = crate::Model::load("../sample_inputs/testAdd/sphere/1/parms.inp").unwrap();
        let s = model.spherical_rod().unwrap();
        let mut rng = Rng::new(7);
        let mut p = Particle::create(crate::ParticleId(0), 1, &model, &mut rng).unwrap();
        for sign in [-1., 1.] {
            let mut c = Carrier::new([0., 0., sign], s).unwrap();
            c.validate(s, true).unwrap();
            let before = c;
            c.advance(s.radius, model.templates[0].mass, [0.; 3])
                .unwrap();
            assert_eq!(c.center, before.center);
            assert_eq!(c.site, before.site);
            c.advance(s.radius, model.templates[0].mass, [0.2, -0.3, 0.])
                .unwrap();
            c.validate(s, false).unwrap();
            p.center = [0., 0., sign * (s.radius - s.leg)];
            p.offsets[s.site] = [0., 0., sign * s.leg];
            p.offsets[s.site ^ 1] = [0., 0., -sign * s.leg];
            let mass = model.templates[1].mass;
            let center = p.center;
            bound(&mut p, s, mass, [0.; 3]).unwrap();
            assert_eq!(p.center, center);
            bound(&mut p, s, mass, [0.2, -0.3, 0.]).unwrap();
            assert!(length(sub(p.center, center)) > 0.3);
            s.validate(&p, true).unwrap();
            release(&mut p, s).unwrap();
            s.validate(&p, false).unwrap();
        }
    }
}
