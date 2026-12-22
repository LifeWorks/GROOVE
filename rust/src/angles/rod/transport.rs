//! In serial spherical comparisons a tilted binding site is first resolved
//! in the moving tangent frame, then expressed again at the destination.
//! The order matters when the following bend uses the very short carrier.
use super::{add, apply, cross, dot, length, sub, unit, unit_radius, Vec3, PI, Q};

type Frame = [Vec3; 3];

fn frame(i: Vec3, to: Vec3) -> Option<Frame> {
    // A cross product in the serial vector implementation returns a unit
    // vector. All three axes are normalized again before projection.
    let k = unit(cross(i, to)).ok()?;
    let j = unit(cross(k, i)).ok()?;
    Some([unit(i).ok()?, unit(j).ok()?, unit(k).ok()?])
}

fn frames(center: Vec3, next: Vec3) -> Option<(Frame, Frame)> {
    let chord = sub(next, center);
    let l = length(chord);
    let r = length(center);
    if l < 1e-8 || l >= r {
        return None;
    }
    let src = frame(unit(center).ok()?, unit(next).ok()?)?;
    // Extend the chord past the new center, then project the reference
    // point to the shell to fix the sign of the new tangent.
    let extension = l + l * r * r / (r * r - l * l);
    let reference = unit_radius(add(center, chord.map(|x| extension / l * x)), r).ok()?;
    Some((src, frame(next, reference)?))
}

fn coefficients(v: Vec3, axes: Frame) -> Vec3 {
    let [i, j, k] = axes;
    let n = length(v);
    if n < 1e-8 {
        return [0.; 3];
    }
    let u = v.map(|x| x / n);
    let zero = axes.map(|axis| dot(u, axis).abs() < 1e-8);
    let xy = |a: Vec3, b: Vec3| a[0] * b[1] - a[1] * b[0];
    if zero.iter().any(|&z| z) {
        // A rod parallel to a frame axis only needs a signed length.
        // For a rod in a coordinate plane solve the projected 2x2 system.
        let mut c = [0.; 3];
        let mut active = (0..3).filter(|&idx| !zero[idx]);
        if let Some(a) = active.next() {
            if let Some(b) = active.next() {
                c[a] = xy(v, axes[b]) / xy(axes[a], axes[b]);
                c[b] = xy(v, axes[a]) / xy(axes[b], axes[a]);
            } else {
                c[a] = n.copysign(dot(u, axes[a]));
            }
        }
        return c;
    }
    // Eliminate the third coefficient using the xy and xz equations.
    let xz = |a: Vec3| a[0] * k[2] - a[2] * k[0];
    let [x, y, z] = [v, i, j].map(|a| xy(a, k));
    let [p, q, r] = [v, i, j].map(xz);
    let a = (x * r - p * z) / (y * r - q * z);
    let b = (x * r - y * r * a) / (z * r);
    [a, b, (v[0] - a * i[0] - b * j[0]) / k[0]]
}

pub(super) fn motion(center: Vec3, next: Vec3, q: Q) -> impl Fn(Vec3) -> Vec3 {
    let frames = frames(center, next);
    move |point| {
        let leg = sub(point, center);
        let rigid = add(next, apply(q, leg));
        let Some((src, dst)) = frames else {
            return rigid;
        };
        let [a, b, c] = coefficients(leg, src);
        let [i, j, k] = dst;
        let local = std::array::from_fn(|n| a * i[n] + b * j[n] + c * k[n]);
        let moved = spin(add(local, next), next, dst, 0.);
        // Coordinate elimination can be ill-conditioned close to a plane.
        // Fall back to great-circle transport if it distorts the pose.
        if length(sub(moved, rigid)) <= 1e-10 {
            moved
        } else {
            rigid
        }
    }
}

pub(super) fn spin(point: Vec3, origin: Vec3, [i, j, k]: Frame, angle: f64) -> Vec3 {
    let step = sub(point, origin);
    let along = i.map(|x| x * dot(step, i));
    let tangent = sub(step, along);
    let h = length(tangent);
    if h < 1e-8 || (length(along) - 1.).abs() < 1e-8 {
        return point;
    }
    let mut a = (dot(tangent, j) / h).clamp(-1., 1.).acos();
    if dot(tangent, k) < 0. {
        a = 2. * PI - a
    }
    a += angle;
    let spun = add(j.map(|x| x * (h * a.cos())), k.map(|x| x * (h * a.sin())));
    add(add(along, spun), origin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserve_tilt_and_length_in_equatorial_and_oblique_frames() {
        for (center, next) in [
            ([70., 0., 0.], [67.2, 19.6, 0.]),
            ([0., 0., 70.], [19.6, 0., 67.2]),
            ([0., 70., 0.], [0., -19.6, 67.2]),
            ([42., 56., 0.], [42., 53.76, 15.68]),
        ] {
            let q = crate::sphere::transport(center, next).unwrap();
            let translate = motion(center, next, q);
            assert_eq!(translate(center), next);
            for leg in [
                [0.1, 0., 0.],
                [0., 0., -0.1],
                [0., 0.1, 0.],
                [0.01, 0.06, -0.04],
            ] {
                let moved = sub(translate(add(center, leg)), next);
                assert!((length(moved) - length(leg)).abs() < 1e-12);
                assert!(
                    (dot(unit(next).unwrap(), moved) - dot(unit(center).unwrap(), leg)).abs()
                        < 1e-12
                );
            }
        }
    }
}
