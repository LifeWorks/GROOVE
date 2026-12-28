//! Reflecting boundaries for components with fixed membership, based on
//! Complex::update_properties and Complex::propagate.
use crate::{
    input::Vec3,
    math::{euler, reflect, rotate, Rng},
    simulation::Particle,
    Model, Result,
};

#[derive(Debug)]
pub(crate) struct Body {
    pub(crate) center: Vec3,
    pub(crate) d: Vec3,
    pub(crate) dr: Vec3,
}

impl Body {
    pub(crate) fn constrain_to_plane(&mut self) {
        let d = crate::plane::quantize(self.d[0]);
        self.d = [d, d, 0.];
    }

    pub(crate) fn properties(
        members: impl Iterator<Item = (Vec3, f64, Vec3, Vec3)>,
    ) -> Result<Self> {
        let mut mass = 0.;
        let mut center = [0.; 3];
        let mut drag = [0.; 3];
        let mut rotational = [0.; 3];
        for (point, m, d, dr) in members {
            mass += m;
            let angular_drag = if dr[0] == dr[1] && dr[0] == dr[2] {
                [dr[0].abs().cbrt().recip(); 3]
            } else {
                dr.map(|v| v.abs().cbrt().recip())
            };
            for i in 0..3 {
                center[i] += m * point[i];
                // An immobile member contributes infinite drag on its axis.
                drag[i] += d[i].abs().recip();
                rotational[i] += angular_drag[i];
            }
        }
        let center = Self::center(center, mass)?;
        let mobile = |value: f64| if value < 1e-50 { 0. } else { value };
        Ok(Self {
            center,
            d: drag.map(|v| mobile(v.recip())),
            dr: rotational.map(|v| mobile(v.recip().powi(3))),
        })
    }

    fn center(weighted: Vec3, mass: f64) -> Result<Vec3> {
        let center = weighted.map(|v| v / mass);
        if !mass.is_finite() || !center.iter().all(|v| v.is_finite()) {
            return Err("invalid rigid body center".into());
        }
        Ok(center)
    }
}

// Monomers of one template have the same unconstrained drag. Keep the
// last template only, within one pass over an immutable model.
pub(crate) struct Monomers<'a> {
    model: &'a Model,
    last: Option<(usize, Vec3, Vec3)>,
}

impl<'a> Monomers<'a> {
    pub(crate) fn new(model: &'a Model) -> Self {
        Self { model, last: None }
    }

    pub(crate) fn body(&mut self, p: &Particle) -> Result<Body> {
        let t = &self.model.templates[p.kind];
        if let Some((kind, d, dr)) = self.last {
            if p.kind == kind {
                // Preserve the accumulation and division in Body::properties.
                let center = Body::center(p.center.map(|x| 0. + t.mass * x), t.mass)?;
                return Ok(Body { center, d, dr });
            }
        }
        let body = Body::properties(std::iter::once((p.center, t.mass, t.d, t.dr)))?;
        self.last = Some((p.kind, body.d, body.dr));
        Ok(body)
    }
}

pub(crate) fn propagate(
    model: &Model,
    particles: &mut [Particle],
    indices: &[usize],
    rng: &mut Rng,
) -> Result<()> {
    propagate_owned(model, particles, indices, rng, true)
}

// Ranks holding replicas consume the component's random draws in the
// same order. Only its owner computes and commits the transformed poses.
pub(crate) fn propagate_owned(
    model: &Model,
    particles: &mut [Particle],
    indices: &[usize],
    rng: &mut Rng,
    owned: bool,
) -> Result<()> {
    let body = component(model, particles, indices)?;
    let translation = rng.displacement(body.d, model.dt);
    let angles = rng.displacement(body.dr, model.dt);
    if !owned {
        return Ok(());
    }
    move_component(model, particles, indices, body.center, translation, angles)
}

pub(crate) fn component(model: &Model, particles: &[Particle], indices: &[usize]) -> Result<Body> {
    let mut body = Body::properties(indices.iter().map(|&i| {
        let p = &particles[i];
        let t = &model.templates[p.kind];
        (p.center, t.mass, t.d, t.dr)
    }))?;
    if indices
        .iter()
        .any(|&i| model.templates[particles[i].kind].planar)
    {
        body.constrain_to_plane();
    }
    Ok(body)
}

pub(crate) fn move_component(
    model: &Model,
    particles: &mut [Particle],
    indices: &[usize],
    center: Vec3,
    translation: Vec3,
    angles: Vec3,
) -> Result<()> {
    let compartment = model.compartment.as_ref();
    let kind = particles[indices[0]].kind;
    let interior = compartment.filter(|c| c.interior(kind));
    if let Some(radius) = model.sphere_radius().or_else(|| interior.map(|c| c.radius)) {
        let q = euler(angles);
        let mut group: Vec<_> = indices.iter().map(|&i| particles[i].clone()).collect();
        for p in &mut group {
            let rel = rotate(q, std::array::from_fn(|k| p.center[k] - center[k]));
            p.center = std::array::from_fn(|k| center[k] + rel[k]);
            for site in &mut p.offsets {
                *site = rotate(q, *site);
            }
        }
        crate::sphere::reflect_group(&mut group, translation, radius)?;
        for (&slot, p) in indices.iter().zip(group) {
            particles[slot] = p;
        }
        return Ok(());
    }
    if let Some(c) = compartment.filter(|_| indices.len() > 1) {
        // The outer box and inner sphere both constrain an exterior
        // cluster. Reflect the deepest center and apply its translation
        // to every member. Reject a pose that fails either boundary.
        let mut group: Vec<_> = indices.iter().map(|&i| particles[i].clone()).collect();
        let slots: Vec<_> = (0..group.len()).collect();
        if !apply(&mut group, &slots, center, model.size, translation, angles)? {
            return Ok(());
        }
        if let Some(inner) = group
            .iter()
            .map(|p| p.center)
            .filter(|&x| !c.accepts(kind, x))
            .min_by(|a, b| crate::sphere::length(*a).total_cmp(&crate::sphere::length(*b)))
        {
            let Some(mirrored) = c.mirror(inner) else {
                return Ok(());
            };
            for p in &mut group {
                p.center = std::array::from_fn(|k| p.center[k] + (mirrored[k] - inner[k]));
                if !c.accepts(p.kind, p.center) || !p.inside(model.size) {
                    return Ok(());
                }
            }
        }
        for (&i, p) in indices.iter().zip(group) {
            particles[i] = p;
        }
        return Ok(());
    }
    let entry = compartment.map(|c| (c, c.site_position(&particles[indices[0]])));
    apply(particles, indices, center, model.size, translation, angles)?;
    if let Some((c, site)) = entry {
        let p = &mut particles[indices[0]];
        if !c.accepts(p.kind, p.center) {
            let reflected = match site {
                Some(old) => c.exterior_reflection(p, old)?,
                None => c.mirror(p.center),
            };
            p.center = reflected
                .filter(|&center| c.accepts(p.kind, center))
                .unwrap_or(center);
            if !p.inside(model.size) {
                p.center = center;
            }
        }
    }
    Ok(())
}

// An isolated molecule with all sites exactly at its center in a box
// only needs a proposed position. Keep both draws in the rigid-body order.
pub(crate) fn centered_step(
    monomers: &mut Monomers<'_>,
    particle: &Particle,
    rng: &mut Rng,
) -> Result<Option<Vec3>> {
    if particle.offsets.iter().flatten().any(|v| v.to_bits() != 0) {
        return Ok(None);
    }
    let model = monomers.model;
    let mut body = monomers.body(particle)?;
    if model.templates[particle.kind].planar {
        body.constrain_to_plane();
    }
    let pose = body
        .d
        .iter()
        .chain(&body.dr)
        .all(|&v| v != 0.)
        .then(|| rng.pose_draws());
    let sample = |rng: &mut Rng, d: Vec3, start: usize| {
        if let Some(terms) = &pose {
            std::array::from_fn(|i| (2. * model.dt * d[i]).sqrt() * Rng::normal(terms[start + i]))
        } else {
            rng.displacement(d, model.dt)
        }
    };
    let step = sample(rng, body.d, 0);
    let mut lo = model.size.map(|w| -0.5 * w);
    let mut hi = model.size.map(|w| 0.5 * w);
    if body.center == particle.center
        && step != [0.; 3]
        && body.dr.iter().all(|&v| (2. * model.dt * v).is_finite())
    {
        // Rotating a zero vector leaves all three wall intervals intact.
        // Preserve the final addition of the zero residual for signed zero.
        if pose.is_none() {
            rng.skip_motion([0.; 3], body.dr);
        }
        let origin = translated_origin(body.center, step, lo, hi)?;
        return Ok(Some(origin.map(|x| x + 0.)));
    }
    let angles = sample(rng, body.dr, 3);
    if step == [0.; 3] && angles == [0.; 3] {
        return Ok(Some(particle.center));
    }
    // Even for one molecule the mass-weighted center can differ by an
    // ulp. Rotate that residual exactly as in apply before reflecting.
    let relative = if body.center == particle.center && angles.iter().all(|v| v.is_finite()) {
        [0.; 3]
    } else {
        rotate(
            euler(angles),
            std::array::from_fn(|k| particle.center[k] - body.center[k]),
        )
    };
    if !constrain(model.size, relative, &mut lo, &mut hi)? {
        return Ok(Some(particle.center));
    }
    let origin = translated_origin(body.center, step, lo, hi)?;
    Ok(Some(std::array::from_fn(|k| origin[k] + relative[k])))
}

fn constrain(size: Vec3, relative: Vec3, lo: &mut Vec3, hi: &mut Vec3) -> Result<bool> {
    for k in 0..3 {
        let x = relative[k];
        if !x.is_finite() {
            return Err("non-finite rigid coordinate".into());
        }
        lo[k] = lo[k].max(-size[k] * 0.5 - x);
        hi[k] = hi[k].min(size[k] * 0.5 - x);
        if lo[k] > hi[k] {
            return Ok(false);
        }
    }
    Ok(true)
}

fn translated_origin(center: Vec3, translation: Vec3, lo: Vec3, hi: Vec3) -> Result<Vec3> {
    let mut origin = [0.; 3];
    for k in 0..3 {
        origin[k] = reflect(center[k] + translation[k], lo[k], hi[k]);
        if !origin[k].is_finite() {
            return Err("non-finite rigid displacement".into());
        }
    }
    Ok(origin)
}

// Propose all coordinates before writing any. A rotated body may be wider
// than the box even though its previous orientation was valid.
pub(crate) fn apply(
    particles: &mut [Particle],
    indices: &[usize],
    center: Vec3,
    size: Vec3,
    translation: Vec3,
    angles: Vec3,
) -> Result<bool> {
    if translation == [0.; 3] && angles == [0.; 3] {
        return Ok(true);
    }
    let mut lo = size.map(|w| -0.5 * w);
    let mut hi = size.map(|w| 0.5 * w);
    // Translating two centered points needs one constraint per molecule.
    // Preserve the center-relative subtraction and addition in the full
    // rigid transform, including its rounding at a reflecting wall.
    if let &[a, b] = indices {
        if angles == [0.; 3]
            && [a, b].iter().all(|&i| {
                matches!(particles[i].offsets.as_slice(), [v] if v.map(f64::to_bits) == [0; 3])
            })
        {
            let relative = [a, b].map(|i| {
                rotate([1., 0., 0., 0.], std::array::from_fn(|k| particles[i].center[k] - center[k]))
            });
            for r in relative {
                if !constrain(size, r, &mut lo, &mut hi)? {
                    return Ok(false);
                }
            }
            let origin = translated_origin(center, translation, lo, hi)?;
            for (i, r) in [a, b].into_iter().zip(relative) {
                particles[i].center = std::array::from_fn(|k| origin[k] + r[k]);
            }
            return Ok(true);
        }
    }
    let q = euler(angles);
    let mut trial = Vec::with_capacity(indices.len());
    for &i in indices {
        let p = &particles[i];
        let relative = rotate(q, std::array::from_fn(|k| p.center[k] - center[k]));
        let offsets: Vec<_> = p.offsets.iter().map(|&v| rotate(q, v)).collect();
        for site in std::iter::once(&[0.; 3]).chain(&offsets) {
            let x = std::array::from_fn(|k| relative[k] + site[k]);
            if !constrain(size, x, &mut lo, &mut hi)? {
                return Ok(false);
            }
        }
        trial.push((relative, offsets));
    }
    let origin = translated_origin(center, translation, lo, hi)?;
    for (&i, (relative, offsets)) in indices.iter().zip(trial) {
        particles[i].center = std::array::from_fn(|k| origin[k] + relative[k]);
        particles[i].offsets = offsets;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ParticleId;

    #[test]
    fn monomer_drag_follows_template_changes_and_recomputes_each_center() {
        let mut model = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        model.templates[0].mass = 0.0001;
        model.templates[1].dr[0] = 0.;
        let mut monomers = Monomers::new(&model);
        for (i, kind) in [0, 0, 1, 1, 0].into_iter().enumerate() {
            let particle = Particle {
                id: ParticleId(i as u64),
                kind,
                center: [i as f64 - 2., -0., 1.1 + i as f64],
                offsets: vec![[0.; 3]],
                states: vec![0],
            };
            let expected = component(&model, std::slice::from_ref(&particle), &[0]).unwrap();
            let actual = monomers.body(&particle).unwrap();
            assert_eq!(
                actual.center.map(f64::to_bits),
                expected.center.map(f64::to_bits)
            );
            assert_eq!(actual.d.map(f64::to_bits), expected.d.map(f64::to_bits));
            assert_eq!(actual.dr.map(f64::to_bits), expected.dr.map(f64::to_bits));
        }
    }

    #[test]
    fn translating_a_point_dimer_matches_the_full_transform_at_walls() {
        let mut points = [-1.7, 0.3].map(|x| Particle {
            id: ParticleId(u64::from(x > 0.)),
            kind: 0,
            center: [x, 2.5, -5.],
            offsets: vec![[0.; 3]],
            states: vec![0],
        });
        // A duplicate centered site has the same geometric constraints
        // and sends the comparison group through the general transform.
        let mut full = points.clone();
        full[0].offsets.push([0.; 3]);
        for step in [[6., 2.5, 0.], [-11., -31., 0.]] {
            let center = std::array::from_fn(|k| (points[0].center[k] + points[1].center[k]) / 2.);
            for group in [&mut points, &mut full] {
                assert!(apply(group, &[1, 0], center, [10.; 3], step, [0.; 3]).unwrap());
            }
            for (p, q) in points.iter().zip(&full) {
                assert_eq!(p.center.map(f64::to_bits), q.center.map(f64::to_bits));
            }
        }
    }

    #[test]
    fn deferred_point_motion_matches_rigid_draws_and_reflection() {
        let mut model = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        let mut p = Particle {
            id: ParticleId(0),
            kind: 0,
            center: [9., -8., 7.],
            offsets: vec![[0.; 3]; 2],
            states: vec![0, 1],
        };
        let mut reference = Rng::new(17);
        let mut fast = reference.clone();
        for (mass, dr) in [
            (1., [0.5, 1., 2.]),
            (0.0001, [0.5, 1., 2.]),
            (1., [0., 1., 0.]),
        ] {
            model.templates[0].mass = mass;
            model.templates[0].dr = dr;
            let mut monomers = Monomers::new(&model);
            for _ in 0..32 {
                let next = centered_step(&mut monomers, &p, &mut fast)
                    .unwrap()
                    .unwrap();
                propagate(&model, std::slice::from_mut(&mut p), &[0], &mut reference).unwrap();
                assert_eq!(p.center.map(f64::to_bits), next.map(f64::to_bits));
                assert!(p.offsets.iter().flatten().all(|x| x.to_bits() == 0));
                assert_eq!(fast.next, reference.next);
                assert_eq!(fast.words, reference.words);
            }
        }
        p.offsets[1][0] = 0.25;
        assert!(centered_step(&mut Monomers::new(&model), &p, &mut fast)
            .unwrap()
            .is_none());
        assert_eq!(fast.next, reference.next);
        assert_eq!(fast.words, reference.words);
    }

    #[test]
    fn exterior_transfer_reflects_deep_rotated_sites_only_on_active_entry() {
        let model = Model::load("tests/fixtures/compartment/transit/model.inp").unwrap();
        let wall = model.compartment.as_ref().unwrap();
        for (x, start, expected) in [(20., 25., 32.), (23., 25., 25.), (20., 45., 28.)] {
            let p = Particle {
                id: ParticleId(0),
                kind: 0,
                center: [x, 0., 0.],
                offsets: vec![[2., 0., 0.], [-2., 0., 0.]],
                states: vec![0, 0],
            };
            let reflected = wall
                .exterior_reflection(&p, [start, 0., 0.])
                .unwrap()
                .unwrap();
            assert!((reflected[0] - expected).abs() < 1e-12);
            assert_eq!(reflected[1..], [0., 0.]);
        }
    }

    #[test]
    fn exterior_compartment_reflects_all_members_or_rejects_the_pose() {
        let model = Model::load("../sample_inputs/compartment/clath_compartment.inp").unwrap();
        let body = |id, x| Particle {
            id: ParticleId(id),
            kind: 0,
            center: [x, 0., 0.],
            offsets: model.templates[0].sites.iter().map(|s| s.offset).collect(),
            states: vec![0; model.templates[0].sites.len()],
        };
        // The second member penetrates the sphere by 3 nm. Both centers
        // must be shifted by 6 nm, preserving their relative placement.
        for (outer, expected) in [(430., [431., 403.]), (475., [475., 402.])] {
            let mut group = [body(0, outer), body(1, 402.)];
            let original = group.clone();
            move_component(
                &model,
                &mut group,
                &[0, 1],
                [(outer + 402.) / 2., 0., 0.],
                [-5., 0., 0.],
                [0.; 3],
            )
            .unwrap();
            for (i, p) in group.iter().enumerate() {
                assert_eq!(p.center, [expected[i], 0., 0.]);
                assert_eq!(p.offsets, original[i].offsets);
                assert!(p.inside(model.size));
            }
        }
    }

    #[test]
    fn weighted_center_and_drag() {
        let body = Body::properties(
            [
                ([-3., 2., 0.], 1., [2., 0., 6.], [8., 8., 0.]),
                ([1., 2., 4.], 3., [2., 1., 3.], [8., 1., 8.]),
            ]
            .into_iter(),
        )
        .unwrap();
        assert_eq!(body.center, [0., 2., 3.]);
        assert_eq!(body.d, [1., 0., 2.]);
        assert_eq!(body.dr[0], 1.);
        assert_eq!(body.dr[2], 0.);
        assert!((body.dr[1] - 8. / 27.).abs() < 1e-14);
    }
    #[test]
    fn cpp_fixed_motion() {
        let mut members = [
            ([-3., 2., 0.], 1., [2., 0., 6.], [8., 8., 0.]),
            ([1., 2., 4.], 3., [2., 1., 3.], [8., 1., 8.]),
        ];
        let body = Body::properties(members.into_iter()).unwrap();
        let mut actual = vec![body.center, body.d, body.dr];
        let mut particles = members.map(|(center, _, _, _)| Particle {
            id: ParticleId(u64::from(center[0] > 0.)),
            kind: 0,
            center,
            offsets: vec![[0., 0.25, 0.]],
            states: vec![0],
        });
        assert!(apply(
            &mut particles,
            &[0, 1],
            body.center,
            [100.; 3],
            [1., -2., 0.5],
            [0.1, 0.2, -0.3]
        )
        .unwrap());
        for p in particles {
            actual.push(p.center);
            actual.push(std::array::from_fn(|i| p.center[i] + p.offsets[0][i]));
        }
        members[0].2 = [1e-51, 2., 2.];
        members[0].3 = [1e-51, 2., 2.];
        let small = Body::properties(members.into_iter()).unwrap();
        assert_eq!((small.d[0], small.dr[0]), (0., 0.));
        actual.extend([small.d, small.dr]);
        let expected = include_str!("../tests/fixtures/rigid/cpp-motion.txt");
        let mut values = expected.split_whitespace();
        for v in actual.into_iter().flatten() {
            let e = values.next().unwrap().parse::<f64>().unwrap();
            assert!((v - e).abs() < 1e-13, "{v} vs {e}");
        }
        assert!(values.next().is_none());
    }
    #[test]
    fn impossible_rotation_leaves_entire_body_unchanged() {
        let mut particles = [-2., 2.].map(|x| Particle {
            id: ParticleId(u64::from(x > 0.)),
            kind: 0,
            center: [x, 0., 0.],
            offsets: vec![[0., 0.25, 0.]],
            states: vec![0],
        });
        let size = [8., 2., 2.];
        assert!(!apply(
            &mut particles,
            &[0, 1],
            [0.; 3],
            size,
            [1., 2., 3.],
            [0., 0., std::f64::consts::FRAC_PI_2]
        )
        .unwrap());
        for (p, x) in particles.iter().zip([-2., 2.]) {
            assert_eq!(p.center, [x, 0., 0.]);
            assert_eq!(p.offsets, [[0., 0.25, 0.]]);
        }
        assert!(apply(
            &mut particles,
            &[0, 1],
            [0.; 3],
            size,
            [35., 41., 50.],
            [0.; 3]
        )
        .unwrap());
        assert!(particles.iter().all(|p| p.inside(size)));
        assert_eq!(particles[1].center[0] - particles[0].center[0], 4.);
    }
}

#[cfg(test)]
mod ensemble {
    use crate::{Endpoint, Model, Simulation};

    #[test]
    #[ignore = "multi-seed rigid diffusion test for PBS"]
    fn rigid_translation_msd() {
        // Two identical members with D=2 yield D_complex=1 per axis.
        // Freeze rotation to isolate translation and start far from walls.
        let mut model = Model::load("tests/fixtures/rigid/box.inp").unwrap();
        model.size = [1000.; 3];
        model.dt = 0.25;
        model.templates[0].d = [2.; 3];
        model.templates[0].dr = [0.; 3];
        let samples = 8192;
        let mut msd = 0.;
        for seed in 1..=samples {
            let mut sim = Simulation::new(&model, seed).unwrap();
            sim.particles[0].center = [-1., 0., 0.];
            sim.particles[1].center = [1., 0., 0.];
            sim.replace_links([(Endpoint::new(0, 0), Endpoint::new(1, 0))])
                .unwrap();
            sim.step().unwrap();
            for i in 0..3 {
                let left = sim.particles[0].center[i];
                let right = sim.particles[1].center[i];
                let expected_spacing = if i == 0 { 2. } else { 0. };
                assert!((right - left - expected_spacing).abs() < 1e-12);
                msd += ((left + right) / 2.).powi(2);
            }
        }
        msd /= f64::from(samples);
        let expected = 1.5;
        let tolerance = 6. * (1.5 / f64::from(samples)).sqrt();
        println!("rigid translation MSD {msd}, expected {expected}, tolerance {tolerance}");
        assert!((msd - expected).abs() < tolerance);
    }
}
