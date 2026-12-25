//! Serial projection of a free soluble catalyst on an immobile upright leg.
//! For a short membrane leg the azimuth uses differences of absolute
//! positions. Rounding the leg before the projection also changes the next
//! encounter, even when the printed first pose is identical (#359).
use super::{add, cross, dot, keep_pole_angle, sub, AssociationAngles, Group, Result, Vec3, PI};

fn length(v: Vec3) -> f64 {
    dot(v, v).sqrt()
}

fn normalize(v: Vec3) -> Result<Vec3> {
    let n = length(v);
    if !n.is_finite() || n == 0. {
        return Err("undefined plane conversion axis".into());
    }
    Ok(v.map(|x| x / n))
}

fn angle(a: Vec3, b: Vec3) -> f64 {
    let cosine = dot(a, b) / (length(a) * length(b));
    if (1. - cosine).abs() < 1e-12 {
        0.
    } else if (1. + cosine).abs() < 1e-12 {
        PI
    } else {
        cosine.acos()
    }
}

fn product([w, x, y, z]: [f64; 4], [a, b, c, d]: [f64; 4]) -> [f64; 4] {
    [
        w * a - x * b - y * c - z * d,
        w * b + x * a + y * d - z * c,
        w * c + y * a + z * b - x * d,
        w * d + z * a + x * c - y * b,
    ]
}

// Keep the same two quaternion products as the coordinate writer.
// The projection used to measure omega omits the unit rescaling.
fn turn(origin: Vec3, axis: Vec3, theta: f64, rescale: bool) -> impl Fn(Vec3) -> Vec3 {
    let (s, c) = (theta / 2.).sin_cos();
    let norm = |[w, x, y, z]: [f64; 4]| w * w + x * x + y * y + z * z;
    let mut q = [c, axis[0] * s, axis[1] * s, axis[2] * s];
    if rescale {
        let scale = 1. / norm(q).sqrt();
        q = q.map(|v| v * scale);
    }
    let [w, x, y, z] = q;
    let scale = 1. / norm(q);
    let inverse = [w, -x, -y, -z].map(|v| v * scale);
    move |point| {
        let [x, y, z] = sub(point, origin);
        let [_, a, b, c] = product(product(q, [0., x, y, z]), inverse);
        add([a, b, c], origin)
    }
}

fn omega(axis: Vec3, sites: [Vec3; 2], centers: [Vec3; 2]) -> Result<f64> {
    let vertical = [0., 0., 1.];
    let theta = angle(axis, vertical);
    let project = |point| -> Result<Vec3> {
        if theta == PI || theta == 0. {
            return Ok(point);
        }
        let about = normalize(normalize(cross(vertical, axis))?)?;
        Ok(turn(sites[0], about, -theta, false)(point))
    };
    let mut a = sub(sites[0], project(centers[0])?);
    let mut b = sub(project(sites[1])?, project(centers[1])?);
    a[2] = 0.;
    b[2] = 0.;
    let value = angle(a, b);
    Ok(
        if cross(a, b)[2] > 0. && value.abs() > 1e-11 && (PI - value.abs()) > 1e-11 {
            -value
        } else {
            value
        },
    )
}

pub(super) fn applicable(groups: &[Group; 2]) -> bool {
    let point = usize::from(groups[0].members[0].1.kind != 0);
    let leg = groups[point].leg();
    groups.iter().all(|group| group.members.len() == 1)
        && leg[0] == 0.
        && leg[1] == 0.
        && leg[2] > 0.
        && groups[point].dr == 0.
        && groups[1 - point].dr > 1e-11
}

pub(super) fn project(
    groups: &mut [Group; 2],
    radius: f64,
    angles: AssociationAngles,
    model: &crate::Model,
) -> Result<()> {
    let catalyst = usize::from(groups[0].members[0].1.kind == 0);
    let order = [catalyst, 1 - catalyst];
    let site = order.map(|i| groups[i].site + 1);
    let mass = order.map(|i| model.templates[groups[i].members[0].1.kind].mass);
    let diffusion = order.map(|i| groups[i].d);
    let mut poses = order.map(|i| {
        let p = &groups[i].members[0].1;
        std::iter::once(p.center)
            .chain(p.offsets.iter().map(|&r| add(p.center, r)))
            .collect::<Vec<_>>()
    });
    let center = |p: &[Vec<Vec3>; 2]| -> Vec3 {
        std::array::from_fn(|k| (p[0][0][k] * mass[0] + p[1][0][k] * mass[1]) / (mass[0] + mass[1]))
    };
    let initial = center(&poses);
    let sigma = sub(poses[0][site[0]], poses[1][site[1]]);
    let r = length(sigma);
    let fraction = (r - radius) / r;
    for (i, pose) in poses.iter_mut().enumerate() {
        let shift = std::array::from_fn(|k| {
            let part = diffusion[i][k] / (diffusion[0][k] + diffusion[1][k]);
            (if i == 0 { -sigma[k] } else { sigma[k] }) * part * fraction
        });
        for p in pose {
            *p = add(*p, shift);
        }
    }
    // Only the soluble partner rotates. The active pivot changes between
    // theta1 and theta2. Keep coordinates absolute through both turns.
    for i in 0..2 {
        let origin = poses[i][site[i]];
        let axis = sub(origin, poses[1 - i][site[1 - i]]);
        let leg = sub(origin, poses[i][0]);
        let current = angle(axis, leg);
        let target = angles.theta[order[i]].ok_or("missing conversion angle")?;
        if (target - current).abs() < 1e-8 {
            continue;
        }
        let rot = if current == 0. || current == PI {
            let u = normalize(leg)?;
            let tangent = if (1. - u[0].abs()).abs() < 1e-12 {
                [0., 1., 0.]
            } else {
                [1., 0., 0.]
            };
            cross(u, tangent)
        } else {
            cross(axis, leg)
        };
        let direction = normalize(normalize(rot)?)?;
        let change = if i == 0 {
            target - current
        } else {
            current - target
        };
        let rotate = turn(origin, direction, change, true);
        for p in &mut poses[0] {
            *p = rotate(*p);
        }
    }
    let sites = [poses[0][site[0]], poses[1][site[1]]];
    let axis = normalize(sub(sites[0], sites[1]))?;
    let current = omega(axis, sites, [poses[0][0], poses[1][0]])?;
    let target = angles.omega.ok_or("missing conversion omega")?;
    if !keep_pole_angle(target, current) {
        let rotate = turn(sites[1], axis, target - current, true);
        for p in &mut poses[0] {
            *p = rotate(*p);
        }
    }
    let mut shift = sub(initial, center(&poses));
    shift[2] = 0.;
    for (i, pose) in order.into_iter().zip(poses) {
        let particle = &mut groups[i].members[0].1;
        particle.center = add(pose[0], shift);
        for (offset, absolute) in particle.offsets.iter_mut().zip(pose.into_iter().skip(1)) {
            *offset = sub(add(absolute, shift), particle.center);
        }
    }
    Ok(())
}
