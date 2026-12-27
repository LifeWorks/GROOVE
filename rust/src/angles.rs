//! Rigid association geometry in the bulk. All transformations operate
//! on staged coordinates until both the links and the final pose are valid.
mod plane_change;
pub(crate) mod rod;
use crate::{
    complex::Complexes, input::Vec3, math::rotate, rigid::Body, simulation::Particle,
    spatial::distance, Endpoint, Result, Simulation,
};
use std::f64::consts::PI;

/// Five target angles in radians. An absent angle leaves that degree of freedom free.
/// Normals are expressed in the original molecule template frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AssociationAngles {
    /// Angle between the outward leg and the vector from the other site.
    pub theta: [Option<f64>; 2],
    /// Signed rotation around each outward leg.
    pub phi: [Option<f64>; 2],
    /// Signed rotation around the axis from the second site to the first.
    pub omega: Option<f64>,
    /// Reference directions used for phi and for omega at theta = pi.
    pub normals: [[f64; 3]; 2],
}

impl Default for AssociationAngles {
    fn default() -> Self {
        Self {
            theta: [None; 2],
            phi: [None; 2],
            omega: None,
            normals: [[0., 0., 1.]; 2],
        }
    }
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] - b[i])
}
fn add(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] + b[i])
}
fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross([a, b, c]: Vec3, [x, y, z]: Vec3) -> Vec3 {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}
fn unit(a: Vec3) -> Result<Vec3> {
    let n = distance(a, [0.; 3]);
    if n < 1e-12 || !n.is_finite() {
        return Err("undefined association axis".into());
    }
    Ok(a.map(|x| x / n))
}

// Reconstruct rotation from a right-handed frame, avoiding a separate
// quaternion in every particle record and checkpoint.
fn frame(a: Vec3, b: Vec3) -> Result<[Vec3; 3]> {
    let x = unit(a)?;
    let z = unit(cross(x, unit(b)?))?;
    Ok([x, cross(z, x), z])
}
/// For equal side sites with zero twist the two legs have the same
/// transverse projection t. The bodies differ by a half turn about t.
/// A rounded polar angle can therefore tilt a previously vertical arm.
/// Test every site, including the height relative to the slow partner.
pub(crate) fn side_join(
    template: &crate::input::Template,
    p: &Particle,
    product: &crate::site_rules::Product,
    center_delta: f64,
) -> Result<bool> {
    let a = product.angles;
    if !product.can_bind()
        || product.kinds != [p.kind; 2]
        || product.sites[0] != product.sites[1]
        || a.omega != Some(0.)
        || a.theta[0] != a.theta[1]
        || a.phi[0] != a.phi[1]
        || a.normals[0] != a.normals[1]
    {
        return Ok(false);
    }
    let (Some(theta), Some(phi)) = (a.theta[0], a.phi[0]) else {
        return Ok(false);
    };
    let arm = template.sites[product.sites[0]].offset;
    let u = unit(arm)?;
    let normal = unit(cross(cross(u, a.normals[0]), u))?;
    let transverse = cross(u, normal);
    let (sn, cs) = theta.sin_cos();
    let (sp, cp) = phi.sin_cos();
    let axis: Vec3 =
        std::array::from_fn(|k| cs * u[k] + sn * (cp * normal[k] + sp * transverse[k]));
    let t = unit(sub(u, axis.map(|v| cs * v)))?;
    // In the side-anchor frame +x points up. Reversing the contact
    // axis flips the axial separation, leaving the common projection.
    let dz = (2. * distance(arm, [0.; 3]) * cs - product.radius) * axis[0];
    let matches = |turned: bool| {
        template.sites.iter().zip(&p.offsets).all(|(s, v)| {
            let z = if turned {
                2. * t[0] * dot(t, s.offset) - s.offset[0]
            } else {
                s.offset[0]
            };
            (z - v[2]).abs() <= 1e-7
        })
    };
    // Either member can be the one whose center height was retained.
    Ok(
        ((center_delta - dz).abs() <= 1e-6 || center_delta.abs() <= 1e-6) && matches(true)
            || (center_delta + dz).abs() <= 1e-6 && matches(false),
    )
}

/// A collinear template determines one axis. Its signed distances from
/// the center are invariant even when two sites point in opposite directions.
pub(crate) fn validate_axis(t: &crate::input::Template, offsets: &[Vec3]) -> Result<()> {
    let i = t
        .sites
        .iter()
        .position(|s| unit(s.offset).is_ok())
        .ok_or("missing axial sites")?;
    let local = unit(t.sites[i].offset)?;
    let axis = unit(offsets[i])?;
    for (s, &v) in t.sites.iter().zip(offsets) {
        let length = dot(s.offset, local);
        if distance(s.offset, local.map(|n| n * length)) > 1e-12
            || distance(v, axis.map(|n| n * length)) > 1e-8 * length.abs().max(1.)
        {
            return Err("distorted axial geometry".into());
        }
    }
    Ok(())
}

/// Compare each local coordinate in right-handed frames to detect both
/// stretched links and reflected spectator sites on nonplanar templates.
pub(crate) fn validate_pose(t: &crate::input::Template, offsets: &[Vec3]) -> Result<()> {
    let i = t
        .sites
        .iter()
        .position(|s| unit(s.offset).is_ok())
        .ok_or("missing orientation sites")?;
    let (j, base) = t
        .sites
        .iter()
        .enumerate()
        .find_map(|(j, s)| frame(t.sites[i].offset, s.offset).ok().map(|f| (j, f)))
        .ok_or("collinear template")?;
    let pose = frame(offsets[i], offsets[j])?;
    for (s, &v) in t.sites.iter().zip(offsets) {
        for k in 0..3 {
            if (dot(s.offset, base[k]) - dot(v, pose[k])).abs()
                > 1e-8 * distance(s.offset, [0.; 3]).max(1.)
            {
                return Err("distorted multi-site geometry".into());
            }
        }
    }
    Ok(())
}
// A multi-anchor body can bind through different legs at either end.
// Its slanted capture sites do not measure the roll around this bond.
pub(crate) fn validate_surface_dimer(
    [a, b]: [&Particle; 2],
    [i, j]: [usize; 2],
    template: &crate::input::Template,
    angles: AssociationAngles,
) -> Result<()> {
    let axis = unit(sub(
        add(b.center, b.offsets[j]),
        add(a.center, a.offsets[i]),
    ))?;
    let invalid = "invalid surface dimer orientation";
    if distance(axis, unit(a.offsets[i])?) > 1e-7
        || distance(axis, unit(b.offsets[j])?.map(|x| -x)) > 1e-7
    {
        return Err(invalid.into());
    }
    if let Some(omega) = angles.omega {
        let base: Vec<_> = template.sites.iter().map(|s| s.offset).collect();
        let x = world_normal(&base, &a.offsets, angles.normals[0])?;
        let y = world_normal(&base, &b.offsets, angles.normals[1])?;
        let current = signed(axis.map(|v| -v), x, y)?;
        let delta = current - omega;
        if !template.numerics.angles.keep_pole(omega, current)
            && delta.sin().atan2(delta.cos()).abs() > 1e-7
        {
            return Err(invalid.into());
        }
    }
    Ok(())
}
pub(crate) fn principal_axis(t: &crate::input::Template) -> bool {
    (0..3).any(|k| {
        t.sites
            .iter()
            .all(|s| (0..3).all(|j| j == k || s.offset[j] == 0.))
    })
}

// Only the free linear partner along x uses the minimal-rotation
// convention for a transverse normal. Anchors retain the roll check.
fn linear_x(t: &crate::input::Template) -> bool {
    t.sites
        .iter()
        .all(|s| s.offset[1] == 0. && s.offset[2] == 0.)
        && t.sites.iter().any(|s| s.offset[0] != 0.)
}

fn world_normal(base: &[Vec3], offsets: &[Vec3], normal: Vec3) -> Result<Vec3> {
    let i = base
        .iter()
        .position(|&v| unit(v).is_ok())
        .ok_or("missing orientation sites")?;
    for (j, &v) in base.iter().enumerate() {
        if let Ok(local) = frame(base[i], v) {
            let world = frame(offsets[i], offsets[j])?;
            let weights = local.map(|axis| dot(axis, normal));
            return unit(std::array::from_fn(|k| {
                (0..3).map(|l| weights[l] * world[l][k]).sum()
            }));
        }
    }
    // A transverse normal would require the unobserved roll angle.
    let axis = unit(base[i])?;
    let n = unit(normal)?;
    if distance(cross(axis, n), [0.; 3]) > 1e-12 {
        return Err("transverse normal requires two non-collinear template sites".into());
    }
    let sign = dot(axis, n).signum();
    Ok(unit(offsets[i])?.map(|x| x * sign))
}

/// Recover a template-to-world quaternion from the stored rigid pose.
/// A point has no orientation. Collinear sites determine only one axis.
pub(crate) fn pose_quaternion(t: &crate::input::Template, offsets: &[Vec3]) -> Result<[f64; 4]> {
    let Some(i) = t.sites.iter().position(|s| unit(s.offset).is_ok()) else {
        return Ok([1., 0., 0., 0.]);
    };
    let from = unit(t.sites[i].offset)?;
    let to = unit(offsets[i])?;
    let axis = cross(from, to);
    let turn = |[x, y, z]: Vec3, angle: f64| {
        let (s, c) = (angle * 0.5).sin_cos();
        [c, x * s, y * s, z * s]
    };
    let mut q = if let Ok(direction) = unit(axis) {
        turn(direction, distance(axis, [0.; 3]).atan2(dot(from, to)))
    } else if dot(from, to) < 0. {
        let other = if from[0].abs() < 0.8 {
            [1., 0., 0.]
        } else {
            [0., 1., 0.]
        };
        turn(unit(cross(from, other))?, PI)
    } else {
        [1., 0., 0., 0.]
    };
    for (j, s) in t.sites.iter().enumerate() {
        if let Ok(local) = frame(from, s.offset) {
            let world = frame(to, offsets[j])?;
            let u = rotate(q, local[1]);
            let twist = dot(u, world[2]).atan2(dot(u, world[1]));
            let [a, b, c, d] = turn(to, -twist);
            let [w, x, y, z] = q;
            q = [
                a * w - b * x - c * y - d * z,
                a * x + b * w + c * z - d * y,
                a * y - b * z + c * w + d * x,
                a * z + b * y - c * x + d * w,
            ];
            break;
        }
    }
    // q and -q have the same action. Choose a deterministic hemisphere.
    if q[0] < 0. {
        q = q.map(|x| -x);
    }
    Ok(q)
}

// Sign matches calculate_omega and calculate_phi for an axis aligned
// with +z. Projection via cross products also works along -z.
fn signed(axis: Vec3, a: Vec3, b: Vec3) -> Result<f64> {
    let axis = unit(axis)?;
    let a = unit(cross(axis, a))?;
    let b = unit(cross(axis, b))?;
    let angle = (-dot(axis, cross(a, b))).atan2(dot(a, b));
    Ok(if (angle.abs() - PI).abs() < 1e-12 {
        PI
    } else {
        angle
    })
}

struct Group {
    settings: crate::numerics::Angles,
    absolute_turn: bool,
    serial_projection: bool,
    members: Vec<(usize, Particle)>,
    site: usize,
    normal: Vec3,
    d: Vec3,
    dr: f64,
}
impl Group {
    fn leg(&self) -> Vec3 {
        self.members[0].1.offsets[self.site]
    }
    fn anchor(&self) -> Vec3 {
        add(self.members[0].1.center, self.leg())
    }
    fn turn(&mut self, origin: Vec3, axis: Vec3, angle: f64) {
        let (s, c) = (angle * 0.5).sin_cos();
        let q = [c, axis[0] * s, axis[1] * s, axis[2] * s];
        self.normal = rotate(q, self.normal);
        for (_, p) in &mut self.members {
            let from = p.center;
            let turn = |point| add(origin, rotate(q, sub(point, origin)));
            p.center = turn(from);
            for v in &mut p.offsets {
                *v = if self.absolute_turn {
                    sub(turn(add(from, *v)), p.center)
                } else {
                    rotate(q, *v)
                };
            }
        }
    }
}

// reflect_traj_tmp_crds_box accumulates one translation, first for one
// component and then for its partner. A common shift preserves the join.
fn reflect_join(groups: &mut [Group; 2], size: Vec3) -> Result<()> {
    let mut shift = [0.; 3];
    for group in groups.iter() {
        for k in 0..3 {
            let wall = 0.5 * size[k];
            let mut min = f64::INFINITY;
            let mut max = f64::NEG_INFINITY;
            for (_, p) in &group.members {
                for offset in std::iter::once([0.; 3]).chain(p.offsets.iter().copied()) {
                    let x = p.center[k] + offset[k] + shift[k];
                    min = min.min(x);
                    max = max.max(x);
                }
            }
            if max - min > size[k] {
                return Err("component spans the box".into());
            }
            if min < -wall {
                shift[k] -= 2. * (min + wall);
            } else if max > wall {
                shift[k] -= 2. * (max - wall);
            }
        }
    }
    for g in groups {
        for (_, p) in &mut g.members {
            p.center = add(p.center, shift);
        }
    }
    Ok(())
}

// The two soluble reactants share a translation. The second wall test
// sees the first proposal. For a remaining protrusion the serial span
// check translates the whole pair to the wall without another bounce.
fn reflect_spherical_join(
    groups: &mut [Group; 2],
    model: &crate::Model,
    radius: f64,
) -> Result<()> {
    fn furthest(groups: &[Group], shift: Vec3) -> (f64, Vec3) {
        let mut far = (0., [0.; 3]);
        for (_, p) in groups.iter().flat_map(|g| &g.members) {
            let center = add(p.center, shift);
            for offset in std::iter::once([0.; 3]).chain(p.offsets.iter().copied()) {
                let point = add(center, offset);
                let r = dot(point, point).sqrt();
                if r > far.0 {
                    far = (r, point);
                }
            }
        }
        far
    }
    let body = Body::properties(groups.iter().flat_map(|g| &g.members).map(|(_, p)| {
        let t = &model.templates[p.kind];
        (p.center, t.mass, t.d, t.dr)
    }))?;
    if furthest(groups, body.center.map(|x| -x)).0 > radius {
        return Err("joined component spans the sphere".into());
    }
    let mut shift = [0.; 3];
    for group in groups.iter() {
        let (r, point) = furthest(std::slice::from_ref(group), shift);
        if r > radius {
            shift = point.map(|x| x * (-2. * (r - radius) / r));
        }
    }
    // The compartment is inside a box. The serial span check tests that
    // box, so a residual protrusion is handled after accepting the join.
    if model.compartment.is_none() || !model.uses_assembly() {
        let (r, point) = furthest(groups, shift);
        if r > radius {
            shift = add(shift, point.map(|x| x * ((radius - r) / r)));
        }
    }
    for (_, p) in groups.iter_mut().flat_map(|g| &mut g.members) {
        p.center = add(p.center, shift);
    }
    Ok(())
}

// Restore the anchored group's original axis after the relative rotations.
// Share the remaining azimuthal displacement around the contact midpoint.
fn orient_on_surface(
    groups: &mut [Group; 2],
    angles: AssociationAngles,
    slow: usize,
) -> Result<()> {
    let fast = 1 - slow;
    let before = groups.each_ref().map(|g| g.leg());
    let saved = groups[slow].members[0].1.center;
    let normal = groups[slow].normal;
    angles.orient(groups, |_| {})?;
    let pivot = groups[slow].members[0].1.center;
    let from = unit(groups[slow].leg())?;
    let to = unit(before[slow])?;
    let axis = cross(from, to);
    let sine = distance(axis, [0.; 3]);
    let angle = sine.atan2(dot(from, to));
    for group in groups.iter_mut() {
        if angle > 1e-12 {
            group.turn(pivot, unit(axis)?, angle);
        }
        for (_, p) in &mut group.members {
            p.center = add(saved, sub(p.center, pivot));
        }
    }
    // An axial rod has no roll constraint. A rigid body's surface normal
    // fixes the remaining rotation around the restored binding leg.
    if normal != [0.; 3] {
        let now = groups[slow].normal;
        let roll = dot(to, cross(now, normal)).atan2(dot(now, normal));
        for group in groups.iter_mut() {
            group.turn(saved, to, roll);
        }
    }
    let midpoint = add(groups[0].anchor(), groups[1].anchor()).map(|v| v / 2.);
    let a = unit(before[fast])?;
    let b = unit(groups[fast].leg())?;
    let axis = cross(a, b);
    let mut displacement = distance(axis, [0.; 3]).atan2(dot(a, b));
    // At a pole the projected direction is undefined. Use the clockwise branch.
    if axis[2] > -1e-9 {
        displacement = -displacement;
    }
    let d = if groups[0].dr + groups[1].dr > 1e-11 {
        groups.each_ref().map(|g| g.dr)
    } else {
        groups.each_ref().map(|g| g.d.iter().sum::<f64>())
    };
    let rotation = displacement * d[slow] / (d[0] + d[1]);
    for group in groups.iter_mut() {
        group.turn(midpoint, [0., 0., 1.], rotation);
    }
    Ok(())
}

fn turn_pair(
    groups: &mut [Group; 2],
    first: usize,
    origin: Vec3,
    axis: Vec3,
    change: f64,
    tolerance: f64,
) -> Result<()> {
    // A signed dihedral can cross the -pi/pi cut on release. Splitting
    // an unnecessary full turn between bodies would rotate both of them.
    if change.abs() < tolerance || (change.abs() - std::f64::consts::TAU).abs() < tolerance {
        return Ok(());
    }
    let axis = unit(axis)?;
    let mut mobility = groups.each_ref().map(|g| g.dr);
    if mobility[0] + mobility[1] < 1e-11 {
        mobility = groups.each_ref().map(|g| g.d.iter().sum::<f64>() / 3.);
    }
    let total = mobility[0] + mobility[1];
    if total <= 0. || !total.is_finite() {
        return Err("no mobility for association rotation".into());
    }
    for (i, g) in groups.iter_mut().enumerate() {
        let angle = change * (mobility[i] / total);
        g.turn(origin, axis, if i == first { angle } else { -angle });
    }
    Ok(())
}

impl AssociationAngles {
    pub(crate) fn validate_template(
        &self,
        templates: [&crate::input::Template; 2],
        sites: [usize; 2],
        local: bool,
    ) -> Result<()> {
        self.check()?;
        for i in 0..2 {
            let base: Vec<_> = templates[i].sites.iter().map(|s| s.offset).collect();
            if self.phi[i].is_some()
                || (self.omega.is_some() && self.uses_normals(templates[i].numerics.angles))
            {
                if local && self.phi[i].is_none() && linear_x(templates[i]) {
                    // A line fixes a direction but has no observable roll.
                    unit(self.normals[i])?;
                    continue;
                }
                let normal = world_normal(&base, &base, self.normals[i])?;
                if self.phi[i].is_some() && unit(cross(unit(base[sites[i]])?, normal)).is_err() {
                    return Err("phi requires a normal independent of the binding leg".into());
                }
            }
            if self.phi[i].is_some() && matches!(self.theta[i],Some(v) if v==0. || v==PI) {
                return Err("phi undefined at a collinear leg".into());
            }
        }
        Ok(())
    }
    fn uses_normals(&self, policy: crate::numerics::Angles) -> bool {
        // calculate_omega uses the serial areSameAngle tolerance.
        self.theta
            .iter()
            .flatten()
            .any(|&v| policy.same.matches(v, PI))
    }
    fn check(&self) -> Result<()> {
        if self.theta.iter().flatten().any(|v| !(0. ..=PI).contains(v))
            || self
                .phi
                .iter()
                .chain([&self.omega])
                .flatten()
                .any(|v| !(-PI..=PI).contains(v))
        {
            return Err("invalid target association angle".into());
        }
        Ok(())
    }
    fn omega_now(&self, g: &[Group; 2]) -> Result<f64> {
        let policy = g[0].settings;
        let twist = |axis, a, b| {
            let angle = signed(axis, a, b)?;
            Ok(policy.signed(angle.abs(), angle < 0.))
        };
        let [a, b] = g.each_ref().map(|p| {
            if self.uses_normals(policy) {
                p.normal
            } else {
                p.leg()
            }
        });
        let axis = sub(g[0].anchor(), g[1].anchor());
        if g[0].serial_projection && !self.uses_normals(policy) {
            // calculate_omega first aligns sigma with z, rotates absolute
            // site and COM coordinates about site 0, then subtracts them.
            // On a 0.0001 nm membrane leg, the subtraction changes the
            // azimuth enough to affect six-decimal trajectory output.
            let n = unit(axis)?;
            let angle = n[2].clamp(-1., 1.).acos();
            if angle != 0. && angle != PI {
                let [x, y, z] = unit(cross([0., 0., 1.], n))?;
                let (s, c) = (-angle * 0.5).sin_cos();
                let pivot = g[0].anchor();
                let turn = |p| add(pivot, rotate([c, x * s, y * s, z * s], sub(p, pivot)));
                let [a, b] = g
                    .each_ref()
                    .map(|body| sub(turn(body.anchor()), turn(body.members[0].1.center)));
                return twist([0., 0., 1.], a, b);
            }
        }
        twist(axis, a, b)
    }
    fn orient(&self, g: &mut [Group; 2], mut observe: impl FnMut(&[Group; 2])) -> Result<()> {
        self.check()?;
        let policy = g[0].settings;
        let matches = |actual: f64, target: f64| {
            let delta = actual - target;
            delta.sin().atan2(delta.cos()).abs() <= 2e-8
        };
        let same_pole = |actual: f64, target: f64| {
            policy.same.matches(target.abs(), PI) && policy.same.matches(actual.abs(), target.abs())
        };
        observe(g);
        let mut effective_theta = self.theta;
        for (i, target) in self.theta.iter().enumerate() {
            if let Some(target) = target {
                let origin = g[i].anchor();
                let axis = unit(sub(origin, g[1 - i].anchor()))?;
                let leg = unit(g[i].leg())?;
                let mut rot = cross(axis, leg);
                let sine = distance(rot, [0.; 3]);
                let current = sine.atan2(dot(axis, leg));
                if sine < 1e-12 {
                    rot = cross(
                        leg,
                        if leg[0].abs() < 1. - 1e-12 {
                            [1., 0., 0.]
                        } else {
                            [0., 1., 0.]
                        },
                    );
                }
                if policy.keep_pole(*target, current) || (*target - current).abs() < policy.rotation
                {
                    // Subsequent turns must preserve the angle we actually
                    // retained, even when the requested value was exactly pi.
                    effective_theta[i] = Some(current);
                } else {
                    turn_pair(g, i, origin, rot, target - current, policy.rotation)?;
                }
            }
            observe(g);
        }
        let mut pole = false;
        let mut effective_omega = self.omega;
        if let Some(target) = self.omega {
            let axis = sub(g[0].anchor(), g[1].anchor());
            let direction = unit(axis)?;
            // A normal parallel to the axis has no projected direction.
            // Serial omega_rotation restores its first attempt and applies
            // the opposite split after the angle calculation returns zero.
            pole = self.uses_normals(policy)
                && (0..2).any(|i| {
                    self.theta[i] == Some(PI)
                        && distance(cross(direction, g[i].normal), [0.; 3]) < 1e-8
                });
            let change = if pole {
                -target
            } else {
                let current = self.omega_now(g)?;
                // omega_rotation uses areSameAngle at 0 and pi. Preserve
                // the actual intermediate angle through both phi turns.
                if policy.keep_pole(target, current) || (target - current).abs() < policy.rotation {
                    effective_omega = Some(current);
                    0.
                } else {
                    target - current
                }
            };
            turn_pair(g, 0, g[1].anchor(), axis, change, policy.rotation)?;
            if !pole && !matches(self.omega_now(g)?, effective_omega.unwrap()) {
                return Err("inconsistent intermediate omega".into());
            }
        }
        observe(g);
        for (i, target) in self.phi.iter().enumerate() {
            if let Some(target) = target {
                let origin = g[i].anchor();
                let axis = g[i].leg();
                let current = signed(axis, sub(origin, g[1 - i].anchor()), g[i].normal)?;
                if !same_pole(current, *target) {
                    turn_pair(g, i, origin, axis, current - target, 1e-8)?;
                }
            }
            observe(g);
        }
        // Later rotations must preserve earlier constraints. This also
        // catches an overdetermined phi/omega combination at a pole.
        for i in 0..2 {
            let sigma = sub(g[i].anchor(), g[1 - i].anchor());
            let leg = g[i].leg();
            if let Some(t) = effective_theta[i] {
                let (a, b) = (unit(sigma)?, unit(leg)?);
                let theta = distance(cross(a, b), [0.; 3]).atan2(dot(a, b));
                if !matches(theta, t) {
                    return Err("inconsistent theta constraint".into());
                }
            }
            if let Some(t) = self.phi[i] {
                let actual = signed(leg, sigma, g[i].normal)?;
                if !matches(actual, t) && !same_pole(actual, t) {
                    return Err("inconsistent phi constraint".into());
                }
            }
        }
        if let Some(t) = effective_omega {
            // In the serial near-pole branch omega aligns the two normals
            // before the final axial phi turn changes their projection.
            let staged = self.theta.iter().zip(self.phi).any(|(t, p)| {
                p.is_some()
                    && t.is_some_and(|v| (v - PI).abs() >= 1e-10 && policy.same.matches(v, PI))
            });
            if !staged && !pole && !matches(self.omega_now(g)?, t) {
                return Err("inconsistent omega constraint".into());
            }
        }
        Ok(())
    }
}

/// Project a bulk leg and a temporary surface partner to their common
/// contact axis. The reoriented partner center determines the surface normal.
pub(crate) fn spherical_capture(
    p: &mut Particle,
    templates: &[crate::input::Template],
    sphere: &crate::sphere::Sphere,
) -> Result<()> {
    capture_spherical_group(std::slice::from_mut(p), templates, sphere)
}

// The contacting body is first. Stage its neighbors with the same
// translation so every rotation acts on the complete rigid component.
pub(crate) fn capture_spherical_group(
    particles: &mut [Particle],
    templates: &[crate::input::Template],
    sphere: &crate::sphere::Sphere,
) -> Result<()> {
    let p = &mut particles[0];
    let radial = unit(p.center)?;
    let mut lipid = p.clone();
    lipid.kind = 0;
    lipid.center = radial.map(|v| v * (sphere.radius + sphere.contact + sphere.lipid));
    lipid.offsets = vec![radial.map(|v| -v * sphere.lipid)];
    lipid.states.truncate(1);
    let target = add(lipid.center, lipid.offsets[0]);
    let mut donor = p.clone();
    let axis = unit(sub(add(p.center, p.offsets[sphere.site]), target))?;
    donor.center = sub(
        add(target, axis.map(|v| v * sphere.contact)),
        p.offsets[sphere.site],
    );
    let shift = sub(donor.center, p.center);
    let mut groups = [donor, lipid].map(|body| {
        let t = &templates[body.kind];
        Group {
            settings: t.numerics.spatial_angles(),
            absolute_turn: false,
            serial_projection: false,
            site: if body.kind == 0 { 0 } else { sphere.site },
            members: vec![(0, body)],
            normal: [0., 0., 1.],
            d: t.d,
            dr: t.dr[0],
        }
    });
    for (i, body) in particles.iter().enumerate().skip(1) {
        let mut next = body.clone();
        next.center = add(body.center, shift);
        groups[0].members.push((i, next));
    }
    let angles = sphere.staged.unwrap_or(AssociationAngles {
        theta: [Some(PI); 2],
        ..Default::default()
    });
    angles.orient(&mut groups, |_| {})?;
    let pivot = groups[1].members[0].1.center;
    let outward = unit(pivot)?;
    if sphere.staged.is_none() {
        let p = &mut particles[0];
        p.center = outward.map(|v| v * (sphere.radius - sphere.leg));
        p.offsets[0] = outward.map(|v| v * sphere.leg);
        return Ok(());
    }
    // Restore the inward normal of the temporary partner around its
    // center, then put the binding site on the physical wall.
    if groups[0].members[0].1.offsets.len() == 2 {
        restore_rod_normal(&mut groups, pivot, outward)?;
    } else {
        restore_inward(&mut groups, pivot, outward)?;
    }
    let anchor = groups[0].anchor();
    let destination = unit(anchor)?.map(|v| v * sphere.radius);
    let delta = sub(destination, anchor);
    for (i, mut body) in groups[0].members.drain(..) {
        body.center = if i == 0 {
            sub(destination, body.offsets[sphere.site])
        } else {
            add(body.center, delta)
        };
        particles[i] = body;
    }
    Ok(())
}

// Match set_memProtein_sphere and orient_crds_to_template for two-site
// rods. The reference tests the first rotation on a leg in nm, before
// normalizing it. For short legs both directions can pass that test.
fn restore_rod_normal(groups: &mut [Group; 2], pivot: Vec3, outward: Vec3) -> Result<()> {
    let leg = sub(groups[1].anchor(), pivot);
    let size = dot(leg, leg).sqrt();
    let r = dot(pivot, pivot).sqrt();
    if !r.is_finite() || size < 1e-12 || r <= size {
        return restore_inward(groups, pivot, outward);
    }
    let expected = sub(pivot.map(|v| ((r - size) / r) * v), pivot);
    if dot(expected, expected) < 1e-24 {
        return restore_inward(groups, pivot, outward);
    }
    let cos = dot(leg, expected) / (size * dot(expected, expected).sqrt());
    if (cos - 1.).abs() < 1e-12 {
        return Ok(());
    }
    let Ok(axis) = unit(cross(unit(expected)?, unit(leg)?)) else {
        return restore_inward(groups, pivot, outward);
    };
    let angle = cos.clamp(-1., 1.).acos();
    let (s, c) = (angle * 0.5).sin_cos();
    let first = rotate([c, s * axis[0], s * axis[1], s * axis[2]], leg);
    let reverse = sub(first, expected).into_iter().any(|x| x.abs() > 1e-8);
    groups[0].turn(pivot, axis, if reverse { -angle } else { angle });
    Ok(())
}

fn restore_inward(groups: &mut [Group; 2], pivot: Vec3, outward: Vec3) -> Result<()> {
    let inward = outward.map(|v| -v);
    let leg = unit(groups[1].leg())?;
    let rotation = cross(leg, inward);
    let sine = distance(rotation, [0.; 3]);
    if sine > 1e-12 {
        let axis = unit(rotation)?;
        let angle = sine.atan2(dot(leg, inward));
        groups[0].turn(pivot, axis, angle);
    } else if dot(leg, inward) < 0. {
        let axis = unit(cross(leg, sub(groups[0].anchor(), groups[1].anchor())))?;
        groups[0].turn(pivot, axis, PI);
    }
    Ok(())
}

impl Simulation<'_> {
    // Stage a virtual partner at the physical floor, as in the serial
    // implicit-plane projection. Its rotation can lift the temporary
    // center by up to 0.01 nm before the reflecting offset is applied.
    pub(crate) fn align_capture(&mut self, i: usize, shift: f64, target: usize) -> Result<()> {
        self.align_capture_at(i, shift, target, None)
    }
    pub(crate) fn align_capture_at(
        &mut self,
        i: usize,
        shift: f64,
        target: usize,
        channel: Option<usize>,
    ) -> Result<()> {
        let p = &self.particles[i];
        let t = &self.model.templates;
        let floor = -self.model.size[2] / 2.;
        let (site, radius, angles) = if let Some(plane) = &self.model.implicit {
            (
                plane.site,
                plane.radius,
                plane.staged.ok_or("missing capture constraints")?,
            )
        } else {
            let plane = self.model.reservoir().ok_or("missing implicit surface")?;
            let idx = channel
                .or_else(|| plane.for_site(p.kind, target))
                .ok_or("invalid capture site")?;
            let product = &self.model.assembly.as_ref().unwrap().products[idx];
            (target, product.radius, product.angles)
        };
        let carrier_first = self.model.multi_anchor() && !self.model.two_anchors();
        let origin = [p.center[0] + 0.1, p.center[1] - 0.1, floor];
        let virtual_partner = Particle {
            id: p.id,
            kind: 0,
            center: origin,
            offsets: vec![t[0].sites[0].offset],
            states: vec![0],
        };
        let mut bodies = [
            self.stage_group(
                Endpoint {
                    particle: p.id,
                    site,
                },
                carrier_first.then_some(angles.normals[1]),
            )?,
            Group {
                absolute_turn: false,
                serial_projection: false,
                settings: t[0].numerics.spatial_angles(),
                members: vec![(0, virtual_partner)],
                site: 0,
                normal: [0.; 3],
                // Single-rule rods share the rotation with the rounded
                // carrier complex, just like rods in an assembly.
                d: if self.model.implicit.is_some() && p.offsets.len() == 2 {
                    rod::carrier_diffusion(&t[0])
                } else {
                    t[0].d
                },
                dr: 0.,
            },
        ];
        let center = |bodies: &[Group; 2]| -> Result<Vec3> {
            Ok(
                Body::properties(bodies.iter().flat_map(|b| b.members.iter()).map(|(_, p)| {
                    let m = &t[p.kind];
                    (p.center, m.mass, m.d, m.dr)
                }))?
                .center,
            )
        };
        // C++ rotates absolute interface coordinates. For a short
        // attachment arm the subtraction at the wall affects the next
        // turn, including the sign of a subsequent planar rotation.
        if self.model.reservoir().is_some()
            && self.model.wide_sites()
            && !self.model.surface_network()
        {
            for body in &mut bodies {
                body.absolute_turn = true;
            }
        }
        let initial = center(&bodies)?;
        let delta = sub(bodies[0].anchor(), bodies[1].anchor());
        let absolute = bodies[0].absolute_turn;
        let direction = unit(delta)?;
        let change = if absolute {
            let length = distance(delta, [0.; 3]);
            let scale = -(length - radius - shift) / length;
            delta.map(|v| v * scale)
        } else {
            sub(direction.map(|v| v * (radius + shift)), delta)
        };
        for (_, p) in &mut bodies[0].members {
            let center = add(p.center, change);
            if absolute {
                for offset in &mut p.offsets {
                    *offset = sub(add(add(p.center, *offset), change), center);
                }
            }
            p.center = center;
        }
        if carrier_first {
            bodies.swap(0, 1);
            angles.orient(&mut bodies, |_| {})?;
            bodies.swap(0, 1);
        } else if self.model.side_anchor() {
            // Both legs coincide with the contact axis. The projected
            // dihedral is undefined for two exactly collinear legs.
            bodies.swap(0, 1);
            AssociationAngles {
                omega: None,
                ..angles
            }
            .orient(&mut bodies, |_| {})?;
            // At the pole the serial convention starts the roll at zero.
            let pivot = bodies[1].anchor();
            let axis = unit(bodies[1].leg())?;
            bodies[1].turn(pivot, axis, angles.omega.ok_or("missing axial roll")?);
            bodies.swap(0, 1);
        } else {
            angles.orient(&mut bodies, |_| {})?;
        }
        let pivot = bodies[1].members[0].1.center;
        // A carrier at its own center has no orientation to restore.
        let leg = if self.model.lipid_network() {
            [0., 0., 1.]
        } else {
            unit(bodies[1].leg())?
        };
        let axis = cross(leg, [0., 0., 1.]);
        let sine = distance(axis, [0.; 3]);
        let angle = sine.atan2(leg[2]);
        if angle > 1e-12 {
            let axis = if sine < 1e-12 {
                [1., 0., 0.]
            } else {
                unit(axis)?
            };
            for body in &mut bodies {
                body.turn(pivot, axis, angle);
            }
        }
        let mut change = sub(initial, center(&bodies)?);
        change[2] = if (floor..=floor + 0.01).contains(&pivot[2]) {
            0.
        } else {
            floor - pivot[2]
        };
        let gap = bodies[0].anchor()[2] + change[2] - floor;
        if gap < shift && !carrier_first {
            change[2] += 2. * (shift - gap);
        }
        let [mut body, _] = bodies;
        for (_, p) in &mut body.members {
            p.center = add(p.center, change);
        }
        let mut correction = [0.; 3];
        for k in 0..3 {
            let wall = self.model.size[k] / 2.;
            let (mut lo, mut hi) = (-f64::INFINITY, f64::INFINITY);
            for (_, p) in &body.members {
                for v in std::iter::once([0.; 3]).chain(p.offsets.iter().copied()) {
                    lo = lo.max(-wall - p.center[k] - v[k]);
                    hi = hi.min(wall - p.center[k] - v[k]);
                }
            }
            if lo > hi {
                return Err("attached component spans the box".into());
            }
            correction[k] = 0f64.clamp(lo, hi);
        }
        for (slot, mut p) in body.members {
            p.center = add(p.center, correction);
            self.particles[slot] = p;
        }
        Ok(())
    }

    fn stage_group(&self, endpoint: Endpoint, normal: Option<Vec3>) -> Result<Group> {
        let key = self.complexes.owner(endpoint.particle);
        let mut members: Vec<_> = self
            .particles
            .iter()
            .enumerate()
            .filter(|(_, p)| self.complexes.owner(p.id) == key)
            .map(|(i, p)| (i, p.clone()))
            .collect();
        let idx = members
            .iter()
            .position(|(_, p)| p.id == endpoint.particle)
            .ok_or("unknown particle")?;
        members.swap(0, idx);
        let p = &members[0].1;
        let t = &self.model.templates[p.kind];
        let normal = if let Some(n) = normal {
            let base = t.sites.iter().map(|s| s.offset).collect::<Vec<_>>();
            if self.model.surface_network() && linear_x(t) {
                // orient_crds_to_template returns its first rotation alone
                // when all template sites are collinear.
                unit(rotate(pose_quaternion(t, &p.offsets)?, n))?
            } else {
                world_normal(&base, &p.offsets, n)?
            }
        } else {
            [0.; 3]
        };
        let body = Body::properties(members.iter().map(|(_, p)| {
            let t = &self.model.templates[p.kind];
            (p.center, t.mass, t.d, t.dr)
        }))?;
        let mut d = body.d;
        if self.model.uses_localization() {
            let slots = self.members(members[0].0);
            let n = self.anchors(&slots);
            if n > 0 {
                let xy = if self.model.reservoir().is_some() {
                    self.reservoir_diffusion(&slots, n)
                } else {
                    crate::plane::quantize(body.d[0])
                };
                d = [xy, xy, 0.];
            }
        }
        Ok(Group {
            settings: self.model.templates[0].numerics.spatial_angles(),
            absolute_turn: false,
            serial_projection: self.model.serial_neighbors && self.model.explicit_network(),
            members,
            site: endpoint.site,
            normal,
            d,
            dr: if d[2] == 0. { 0. } else { body.dr[0] },
        })
    }

    /// Place two previously separate bulk components at a prescribed site
    /// distance and orientation and add a fixed link without consuming RNG.
    /// Fails atomically on unavailable sites, undefined rotations or wall
    /// crossings. This geometric operation does not test third-party overlap.
    pub fn orient_and_link(
        &mut self,
        ends: [Endpoint; 2],
        radius: f64,
        angles: AssociationAngles,
    ) -> Result<()> {
        let [a, b] = ends;
        if self.model.uses_dynamic_pairs() || !radius.is_finite() || radius <= 0. {
            return Err("expected fixed links and a positive site distance".into());
        }
        self.project_link([a, b], radius, angles)
    }
    pub(crate) fn project_link(
        &mut self,
        [a, b]: [Endpoint; 2],
        radius: f64,
        angles: AssociationAngles,
    ) -> Result<()> {
        let ends = [a, b];
        let previous = if self.model.uses_dynamic_pairs() {
            self.complexes.dynamic_bonds.clone()
        } else {
            self.links().collect()
        };
        let graph = Complexes::build(
            self.model,
            &self.particles,
            previous.into_iter().chain([(a, b)]),
        )?;
        if self.complexes.owner(a.particle) == self.complexes.owner(b.particle) {
            return Err("association rotation needs separate components".into());
        }
        let stage = |i: usize| {
            let needed = angles.phi[i].is_some()
                || (angles.omega.is_some()
                    && angles.uses_normals(self.model.templates[0].numerics.angles));
            self.stage_group(ends[i], needed.then_some(angles.normals[i]))
        };
        let mut groups = [stage(0)?, stage(1)?];
        let mut delta = sub(groups[1].anchor(), groups[0].anchor());
        let mut anchored = groups
            .each_ref()
            .map(|g| self.model.uses_localization() && g.d[2] == 0.);
        if let Some(plane) = self.model.reservoir().filter(|_| anchored.contains(&true)) {
            let [i, j] = ends.map(|e| self.slot(e.particle));
            if let Some(sphere) = plane.sphere(self.particles[i].kind) {
                if !self.model.rotating_sphere() {
                    sphere.align_pair(&mut self.particles, i, j, plane)?;
                    self.complexes = graph;
                    return Ok(());
                }
                // A spherical wall has no fixed global z. Keep the captured
                // component fixed and align its partner in three dimensions.
                // A second anchor must still pass the radial pose check.
                let fixed = usize::from(!anchored[0]);
                groups[fixed].d = [0.; 3];
                groups[1 - fixed].d = [groups[1 - fixed].d[0]; 3];
                anchored = [false; 2];
            }
        }
        let state_change = self
            .model
            .assembly
            .as_ref()
            .and_then(|r| r.lookup(self, ends))
            .is_some_and(|p| p.contact_change.is_some());
        if state_change
            && self.model.state_plane()
            && self.model.serial_neighbors
            && plane_change::applicable(&groups)
        {
            plane_change::project(&mut groups, radius, angles, self.model)?;
        } else {
            let mut projected = radius;
            if anchored == [true, true] {
                if delta[2].abs() >= radius {
                    return Err("incompatible anchor heights".into());
                }
                if self.model.rod_assembly() {
                    // The two identical upright rods each have a single free
                    // tip. A right-angle join needs one common height. Level
                    // the tips before projecting to avoid lengthening the bond.
                    groups[1].members[0].1.center[2] -= delta[2];
                } else {
                    // Other surface complexes retain both frozen heights.
                    projected = (radius * radius - delta[2] * delta[2]).sqrt();
                }
                delta[2] = 0.;
            }
            let shift = 1. - projected / distance(delta, [0.; 3]);
            if !shift.is_finite() {
                return Err("coincident association sites".into());
            }
            let total = add(groups[0].d, groups[1].d);
            for (i, group) in groups.iter_mut().enumerate() {
                let mut change = [0.; 3];
                for k in 0..3 {
                    if total[k] == 0. {
                        if delta[k] * shift != 0. {
                            return Err("cannot translate on frozen axis".into());
                        }
                    } else {
                        change[k] = delta[k]
                            * shift
                            * (group.d[k] / total[k])
                            * if i == 0 { 1. } else { -1. };
                    }
                }
                for (_, p) in &mut group.members {
                    p.center = add(p.center, change);
                }
            }
            match anchored {
                [false, false] => angles.orient(&mut groups, |_| {})?,
                // The allowed surface-bound rods are already parallel to z.
                [true, true] if !self.model.wide_sites() => {}
                [true, true] if self.model.serial_neighbors && self.model.multi_anchor() => {
                    // The serial box restores the slower complex and uses the
                    // second only as the tie breaker. Anchor drag can differ.
                    let slow = usize::from(groups[0].d[0] >= groups[1].d[0]);
                    orient_on_surface(&mut groups, angles, slow)?;
                }
                _ => orient_on_surface(&mut groups, angles, usize::from(anchored[1]))?,
            }
            if state_change {
                // A catalytic collision restores the original center of mass.
                // A transition to the membrane keeps its projected z.
                let mut translation = [0.; 3];
                let dims = if self.model.state_plane() { 2 } else { 3 };
                let delta = &mut translation[..dims];
                let mut total = 0.;
                for (i, p) in groups.iter().flat_map(|g| &g.members) {
                    let mass = self.model.templates[p.kind].mass;
                    total += mass;
                    for (k, v) in delta.iter_mut().enumerate() {
                        *v += mass * (self.particles[*i].center[k] - p.center[k]);
                    }
                }
                for (_, p) in groups.iter_mut().flat_map(|g| &mut g.members) {
                    for (k, v) in delta.iter().enumerate() {
                        p.center[k] += v / total;
                    }
                }
            }
        }
        if self.model.rotating_sphere() {
            if !groups
                .iter()
                .flat_map(|g| &g.members)
                .any(|(i, _)| self.sites.attached[*i])
            {
                let mut moving = groups
                    .iter()
                    .flat_map(|g| &g.members)
                    .map(|(_, p)| p.clone())
                    .collect::<Vec<_>>();
                crate::sphere::reflect_group(
                    &mut moving,
                    [0.; 3],
                    self.model.sphere_radius().unwrap(),
                )?;
                for ((_, p), next) in groups.iter_mut().flat_map(|g| &mut g.members).zip(moving) {
                    *p = next;
                }
            }
        } else if let Some(limit) = self
            .model
            .sphere_radius()
            .filter(|_| self.model.serial_neighbors && self.model.spatial_bulk_assembly())
        {
            reflect_spherical_join(&mut groups, self.model, limit)?;
        } else if let Some(c) = self
            .model
            .compartment
            .as_ref()
            .filter(|c| c.interior(groups[0].members[0].1.kind))
        {
            // Inside the compartment the projection can push an arm
            // beyond the sphere. Reflect both partners together before
            // testing displacement and contacts with bystanders.
            reflect_spherical_join(&mut groups, self.model, c.radius)?;
        } else if state_change
            || (self.model.surface_network()
                || (self.model.spatial_bulk_assembly()
                    && (self.model.serial_neighbors || !self.model.bulk_population())
                    && self.model.sphere_radius().is_none()))
                && !anchored.contains(&true)
        {
            reflect_join(&mut groups, self.model.size)?;
        }
        let separation = distance(groups[0].anchor(), groups[1].anchor());
        if !separation.is_finite()
            || (separation / radius - 1.).abs() > 1e-9
            || groups.iter().flat_map(|g| &g.members).any(|(_, p)| {
                !p.inside(self.model.size)
                    || self.model.compartment.as_ref().is_some_and(|c| {
                        if !c.interior(p.kind) {
                            !c.accepts(p.kind, p.center)
                        } else {
                            !self.model.uses_assembly() && !crate::sphere::inside(p, c.radius)
                        }
                    })
                    || self
                        .model
                        .sphere_radius()
                        .is_some_and(|r| !crate::sphere::inside(p, r))
            })
        {
            return Err("invalid association distance or outside container".into());
        }
        for group in groups {
            for (slot, p) in group.members {
                self.particles[slot] = p;
            }
        }
        self.complexes = graph;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{math::euler, Model, ParticleId};
    #[test]
    fn multi_anchor_roll_uses_the_binding_legs_and_template_normals() {
        let root = std::path::Path::new("tests/fixtures/anchor_turnover");
        let model = Model::load_with_template_dir(
            root.join("model.inp"),
            "../sample_inputs/clathrin_invitro_invivo/invitro",
        )
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
        let sim = Simulation::restore(&model, root.join("4-3587-before.rsdat")).unwrap();
        let (a, b) = sim.links().next().unwrap();
        let x = &sim.particles[sim.slot(a.particle)];
        let mut y = sim.particles[sim.slot(b.particle)].clone();
        let check = |y: &Particle, sites| {
            validate_surface_dimer(
                [x, y],
                sites,
                &model.templates[1],
                AssociationAngles {
                    theta: [Some(PI); 2],
                    omega: Some(0.),
                    ..Default::default()
                },
            )
        };
        check(&y, [0, 0]).unwrap();
        // Relabel the threefold symmetric legs by rotating the template.
        // The actual endpoint on the second particle must be used.
        y.offsets[..3].rotate_right(1);
        check(&y, [0, 1]).unwrap();
        assert!(check(&y, [0, 0]).is_err());
        // Roll around that leg, preserving both contact sites and distance.
        let [i, j, k] = unit(y.offsets[1]).unwrap();
        let (s, c) = 0.001_f64.sin_cos();
        for v in &mut y.offsets {
            *v = rotate([c, s * i, s * j, s * k], *v);
        }
        assert!(check(&y, [0, 1]).is_err());
    }

    #[test]
    fn typed_join_at_the_upper_wall_moves_both_partners() {
        // C++ hetTrimer seed 17, step 59 -> 60. Slots 332 (A) and 964 (C)
        // are isolated here. The serial XYZ writer gives six decimals.
        let model = Model::load_with_template_dir(
            "tests/fixtures/trimers/intrinsic-cycle.inp",
            "../sample_inputs/VALIDATE_SUITE/hetTrimer",
        )
        .unwrap();
        let mut sim = Simulation::new(&model, 17).unwrap();
        let before = [
            [
                [155.542267, 44.486422, 153.569050],
                [155.567679, 40.893307, 155.973440],
                [159.660139, 43.462963, 154.398433],
            ],
            [
                [155.933558, 44.365546, 154.838798],
                [159.210711, 41.705348, 153.902942],
                [158.286299, 43.830490, 158.426352],
            ],
        ];
        let after = [
            [
                [156.816667, 44.629362, 154.898304],
                [153.697140, 47.378922, 156.081811],
                [153.009775, 42.671198, 154.293831],
            ],
            [
                [150.720230, 39.830967, 158.000417],
                [152.280143, 42.096918, 154.665097],
                [149.259137, 43.885850, 158.340046],
            ],
        ];
        for (i, [center, a, b]) in [0, 2].into_iter().zip(before) {
            sim.particles[i].center = center;
            sim.particles[i].offsets = vec![sub(a, center), sub(b, center)];
        }
        let product = &model.assembly.as_ref().unwrap().products[1];
        sim.project_link(
            [Endpoint::new(0, 1), Endpoint::new(2, 0)],
            product.radius,
            product.angles,
        )
        .unwrap();
        for (i, expected) in [0, 2].into_iter().zip(after) {
            let p = &sim.particles[i];
            assert!(p.inside(model.size));
            let actual = [
                p.center,
                add(p.center, p.offsets[0]),
                add(p.center, p.offsets[1]),
            ];
            for (a, b) in actual.into_iter().zip(expected) {
                assert!(distance(a, b) < 1e-5, "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn joining_two_rods_at_the_lower_wall_reflects_both_together() {
        // Stock homoTrimer seed 123, particles 206 and 686. The XYZ
        // frames at updates 766 and 767 are printed to six decimals.
        let mut model =
            Model::load("../sample_inputs/VALIDATE_SUITE/homoTrimer/parmTri6.inp").unwrap();
        model.templates[0].copies = 2;
        model.templates[0].groups[0].0 = 2;
        let mut sim = Simulation::new(&model, 17).unwrap();
        let before = [
            [
                [-148.288197, -158.292525, -64.722646],
                [-149.264308, -159.676275, -64.544488],
                [-149.639382, -158.810245, -64.051366],
            ],
            [
                [-142.606719, -159.213074, -64.335982],
                [-143.694026, -160.246714, -65.141370],
                [-143.982630, -159.221744, -65.142917],
            ],
        ];
        let after = [
            [
                [-146.869322, -156.890814, -66.555040],
                [-146.019745, -156.736195, -65.087523],
                [-146.989361, -157.164973, -64.988267],
            ],
            [
                [-147.016240, -159.336756, -64.029338],
                [-147.001410, -157.697791, -64.490715],
                [-146.226937, -157.967829, -63.811649],
            ],
        ];
        for (p, [c, a, b]) in sim.particles.iter_mut().zip(before) {
            p.center = c;
            p.offsets = vec![sub(a, c), sub(b, c)];
        }
        let product = &model.assembly.as_ref().unwrap().products[0];
        sim.project_link(
            product.order(&sim, [Endpoint::new(0, 1), Endpoint::new(1, 0)]),
            product.radius,
            product.angles,
        )
        .unwrap();
        for (p, [c, a, b]) in sim.particles.iter().zip(after) {
            assert!(p.inside(model.size));
            for (pos, expected) in [
                (p.center, c),
                (add(p.center, p.offsets[0]), a),
                (add(p.center, p.offsets[1]), b),
            ] {
                assert!(distance(pos, expected) < 1e-5, "{pos:?} {expected:?}");
            }
        }
    }

    #[test]
    fn pose_reconstructs_every_site_including_degenerate_templates() {
        let model = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let mut t = model.templates[1].clone();
        let mut site = t.sites[0].clone();
        t.sites.clear();
        for offset in [
            [0.; 3],
            [0., 0., 0.5],
            [0., 0., -2.],
            [0.4, -0.3, 0.2],
            [1., 2., -3.],
        ] {
            site.offset = offset;
            t.sites.push(site.clone());
            for q in [
                [1., 0., 0., 0.],
                [0., 1., 0., 0.],
                euler([PI - 1e-7, 0., 0.]),
                euler([0.8, -1.9, 2.6]),
            ] {
                let actual: Vec<_> = t.sites.iter().map(|s| rotate(q, s.offset)).collect();
                let pose = pose_quaternion(&t, &actual).unwrap();
                assert!(pose[0] >= 0.);
                assert!((pose.iter().map(|x| x * x).sum::<f64>() - 1.).abs() < 1e-14);
                if t.sites.len() == 1 {
                    assert_eq!(pose, [1., 0., 0., 0.]);
                }
                for (s, v) in t.sites.iter().zip(actual) {
                    assert!(distance(rotate(pose, s.offset), v) < 1e-10);
                }
            }
        }
    }
    fn setup(n: usize) -> ([Group; 2], AssociationAngles) {
        let groups = std::array::from_fn(|i| {
            let (center, offsets) = if i == 0 {
                ([1., 2., 3.], vec![[1., 0., 0.], [0., 1., 0.]])
            } else {
                ([4., 3., 5.], vec![[0., 1., 0.], [1., 0., 0.]])
            };
            let p = Particle {
                id: ParticleId(i as u64),
                kind: i,
                center,
                offsets,
                states: vec![0; 2],
            };
            Group {
                absolute_turn: false,
                serial_projection: false,
                settings: Default::default(),
                members: vec![(i, p)],
                site: 0,
                normal: [0., 0., 1.],
                d: [if i == 0 { 5. } else { 3. }; 3],
                dr: if n == 2 {
                    0.
                } else if i == 0 || n == 1 {
                    1.
                } else {
                    2.
                },
            }
        });
        let angles = AssociationAngles {
            theta: if n == 4 {
                [Some(PI); 2]
            } else {
                [Some(2.3), Some(1.9)]
            },
            phi: [(n < 3).then_some(0.35), (n != 4).then_some(-0.7)],
            omega: Some(if n == 4 { 0. } else { -0.4 }),
            ..Default::default()
        };
        (groups, angles)
    }
    #[test]
    fn numerical_rotation_cutoff_keeps_or_turns_the_same_pose() {
        let run = |threshold| {
            let (mut groups, _) = setup(0);
            groups[0].settings.rotation = threshold;
            let leg = groups[0].leg();
            let axis = unit(sub(groups[0].anchor(), groups[1].anchor())).unwrap();
            let current = dot(axis, unit(leg).unwrap()).acos();
            let target = current + 1e-5;
            let request = AssociationAngles {
                theta: [Some(target), None],
                ..Default::default()
            };
            request.orient(&mut groups, |_| {}).unwrap();
            let result = unit(sub(groups[0].anchor(), groups[1].anchor())).unwrap();
            dot(result, unit(groups[0].leg()).unwrap()).acos() - current
        };
        assert_eq!(run(1e-4), 0.);
        assert!((run(1e-8) - 1e-5).abs() < 1e-12);
    }

    #[test]
    fn short_partner_leg_resolves_the_sign_of_a_small_turn() {
        let pivot = [0., 0., 342.0001];
        let outward = [0., 0., 1.];
        for theta in [4.97e-5_f64, -4.97e-5, 0.] {
            let (mut groups, _) = setup(2);
            let (s, c) = theta.sin_cos();
            let direction = [s, 0., c];
            groups[1].members[0].1.center = pivot;
            groups[1].members[0].1.offsets[0] = direction.map(|x| -0.0001 * x);
            groups[0].members[0].1.center = sub(pivot, direction);
            groups[0].members[0].1.offsets[0] = direction.map(|x| 0.1 * x);
            restore_inward(&mut groups, pivot, outward).unwrap();
            assert!(distance(groups[0].leg(), [0., 0., 0.1]) < 1e-14);
            assert!(distance(groups[0].members[0].1.center, sub(pivot, outward)) < 1e-12);
        }
    }

    #[test]
    fn rod_normal_keeps_the_first_turn_only_inside_the_component_tolerance() {
        let pivot = [0., 0., 342.0001];
        let outward = [0., 0., 1.];
        for (tilt, expected) in [
            (4.97e-5_f64, 9.94e-5_f64),
            (-4.97e-5, -9.94e-5),
            (5.1e-5, 0.),
            (-5.1e-5, 0.),
            (0., 0.),
        ] {
            let (mut groups, _) = setup(2);
            let (s, c) = tilt.sin_cos();
            let direction = [s, 0., c];
            groups[1].members[0].1.center = pivot;
            groups[1].members[0].1.offsets[0] = direction.map(|x| -0.0001 * x);
            groups[0].members[0].1.center = sub(pivot, direction);
            groups[0].members[0].1.offsets[0] = direction.map(|x| 0.1 * x);
            restore_rod_normal(&mut groups, pivot, outward).unwrap();
            let leg = groups[0].leg();
            assert!((leg[0].atan2(leg[2]) - expected).abs() < 1e-10);
            assert!((distance(leg, [0.; 3]) - 0.1).abs() < 1e-13);
        }
    }

    fn coordinates(groups: &[Group; 2]) -> Vec<Vec3> {
        groups
            .iter()
            .flat_map(|g| {
                let p = &g.members[0].1;
                [
                    p.center,
                    add(p.center, p.offsets[0]),
                    add(p.center, p.offsets[1]),
                ]
            })
            .collect()
    }
    #[test]
    fn serial_rotations() {
        let mut expected = include_str!("../tests/fixtures/angles.txt").lines();
        for n in 0..5 {
            let (mut groups, angles) = setup(n);
            let mut stage = 0;
            angles
                .orient(&mut groups, |g| {
                    for actual in coordinates(g) {
                        let target: Vec3 = expected
                            .next()
                            .unwrap()
                            .split_whitespace()
                            .map(|x| x.parse::<f64>().unwrap())
                            .collect::<Vec<_>>()
                            .try_into()
                            .unwrap();
                        assert!(
                            distance(actual, target) < 2e-8,
                            "case {n} stage {stage} {actual:?} vs {target:?}"
                        );
                    }
                    stage += 1;
                })
                .unwrap();
            assert_eq!(stage, 6);
        }
        assert_eq!(expected.next(), None);
    }
    #[test]
    fn rotation_covariance_and_body_frame() {
        let q = euler([0.2, -0.5, 1.2]);
        let transform = |v| add(rotate(q, v), [5., -4., 2.]);
        for case in 0..5 {
            let (mut original, angles) = setup(case);
            let (mut turned, _) = setup(case);
            for g in &mut turned {
                let p = &mut g.members[0].1;
                p.center = transform(p.center);
                let base = p.offsets.clone();
                for x in &mut p.offsets {
                    *x = rotate(q, *x);
                }
                g.normal = world_normal(&base, &p.offsets, g.normal).unwrap();
                assert!(distance(g.normal, rotate(q, [0., 0., 1.])) < 1e-12);
            }
            angles.orient(&mut original, |_| {}).unwrap();
            angles.orient(&mut turned, |_| {}).unwrap();
            for (x, y) in coordinates(&original).into_iter().zip(coordinates(&turned)) {
                assert!(distance(transform(x), y) < 1e-11);
            }
            assert!((angles.omega_now(&original).unwrap() - angles.omega.unwrap()).abs() < 1e-10);
            for (i, g) in original.iter().enumerate() {
                let sigma = unit(sub(g.anchor(), original[1 - i].anchor())).unwrap();
                let leg = unit(g.leg()).unwrap();
                assert!((dot(sigma, leg) - angles.theta[i].unwrap().cos()).abs() < 1e-12);
                if let Some(target) = angles.phi[i] {
                    assert!((signed(leg, sigma, g.normal).unwrap() - target).abs() < 1e-10);
                }
            }
        }
    }
    #[test]
    fn staged_link_preserves_existing_group_and_rng() {
        let model = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        for (i, p) in sim.particles.iter_mut().enumerate() {
            p.center = [i as f64, 0., 0.];
        }
        let ends = [Endpoint::new(0, 0), Endpoint::new(2, 0)];
        sim.replace_links([(Endpoint::new(0, 1), Endpoint::new(1, 0))])
            .unwrap();
        let before = sim.snapshot();
        let (_, angles) = setup(0);
        sim.orient_and_link(ends, 0.4, angles).unwrap();
        assert_eq!(sim.links().count(), 2);
        assert_eq!(sim.partner(ends[1]), Some(ends[0]));
        assert_eq!(sim.snapshot().lines().nth(2), before.lines().nth(2));
        assert!((distance(sim.particles[0].center, sim.particles[1].center) - 1.).abs() < 1e-12);
        let [a, b] = [0, 2].map(|i| add(sim.particles[i].center, sim.particles[i].offsets[0]));
        assert!((distance(a, b) - 0.4).abs() < 1e-12);
    }
    #[test]
    fn invalid_projection_rolls_back() {
        let model = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        let before = sim.snapshot();
        let (_, angles) = setup(0);
        let bad = AssociationAngles {
            phi: [Some(f64::NAN), None],
            ..angles
        };
        for (id, r, a) in [
            (4, 1., angles),
            (2, 1., bad),
            (2, 100., angles),
            (0, 1., angles),
            (6, 1., angles),
            (1, 0., angles),
        ] {
            assert!(sim
                .orient_and_link([Endpoint::new(0, 0), Endpoint::new(id, 0)], r, a)
                .is_err());
            assert_eq!(sim.snapshot(), before);
        }
    }
}
