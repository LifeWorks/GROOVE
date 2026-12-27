//! Absolute site translations during serial capture at a planar wall.
use super::{add, length, orient, sub, Carrier, Particle, Pose, Result, Vec3};
use crate::{math::reflect, Model};

impl Carrier {
    pub(crate) fn plane(model: &Model, x: f64, y: f64) -> Self {
        let center = [x, y, -0.5 * model.size[2]];
        Self {
            center,
            site: add(center, model.templates[0].sites[0].offset),
        }
    }

    pub(crate) fn advance_plane(&mut self, size: Vec3, step: Vec3) {
        for k in 0..2 {
            let half = 0.5 * size[k];
            self.center[k] = reflect(self.center[k] + step[k], -half, half);
            self.site[k] = self.center[k];
        }
    }

    pub(crate) fn validate_assembly(self, model: &Model, initial: bool) -> Result<()> {
        if let Some(s) = model.assembly_rod_sphere() {
            return self.validate(s, initial);
        }
        if !model.planar_rod_carrier() {
            return Err("unexpected planar assembly carrier".into());
        }
        self.validate_plane(model)
    }

    pub(crate) fn validate_plane(self, model: &Model) -> Result<()> {
        let expected = Self::plane(model, self.center[0], self.center[1]);
        if length(sub(expected.center, self.center)) > 1e-8
            || length(sub(expected.site, self.site)) > 1e-8
        {
            return Err("invalid planar rod carrier".into());
        }
        Ok(())
    }
}

impl Pose {
    // A single translation preserves the center and the two legs. Reflect
    // the same displacement for the entire rod when a tip crosses a wall.
    fn plane_shift(self, size: Vec3, gap: f64, mut step: Vec3) -> Result<Self> {
        for k in 0..3 {
            let lo = -0.5 * size[k] + if k == 2 { gap } else { 0. };
            let hi = 0.5 * size[k];
            let min = self.center[k].min(self.site[k]).min(self.other[k]);
            let max = self.center[k].max(self.site[k]).max(self.other[k]);
            if hi - lo < max - min {
                return Err("rod spans planar volume".into());
            }
            if min + step[k] < lo {
                step[k] += 2. * (lo - (min + step[k]));
            } else if max + step[k] > hi {
                step[k] += 2. * (hi - (max + step[k]));
            }
            if min + step[k] < lo || max + step[k] > hi {
                step[k] = reflect(step[k], lo - min, hi - max);
            }
        }
        Ok(self.shift(step))
    }
}

pub(crate) fn propagate(p: &mut Particle, size: Vec3, gap: f64, step: Vec3) -> Result<()> {
    Pose::read(p, 0).plane_shift(size, gap, step)?.store(p, 0);
    Ok(())
}

pub(crate) fn release(p: &mut Particle, site: usize, size: Vec3, gap: f64) -> Result<()> {
    let pose = Pose::read(p, site);
    let dz = -0.5 * size[2] + gap - pose.site[2];
    pose.shift([0., 0., dz])
        .plane_shift(size, gap, [0.; 3])?
        .store(p, site);
    Ok(())
}

pub(crate) fn attach(
    p: &mut Particle,
    model: &Model,
    site: usize,
    theta: [Option<f64>; 2],
    radius: f64,
    shift: f64,
    carrier: &mut Carrier,
) -> Result<()> {
    let [Some(x), Some(y)] = theta else {
        return Err("missing planar rod angles".into());
    };
    let a = Pose::read(p, site);
    let lipid = length(sub(carrier.site, carrier.center));
    let floor = -model.size[2] / 2.;
    let pivot = [a.center[0] + 0.1, a.center[1] - 0.1, floor];
    let tip = add(pivot, [0., 0., lipid]);
    let b = Pose {
        center: pivot,
        site: tip,
        other: tip,
    };
    let [rod, surface] = [&model.templates[p.kind], &model.templates[0]];
    let center = |a: Pose, b: Pose| -> Vec3 {
        std::array::from_fn(|i| {
            (a.center[i] * rod.mass + b.center[i] * surface.mass) / (rod.mass + surface.mass)
        })
    };
    let sep = sub(a.site, tip);
    let n = length(sep);
    if n < 1e-12 {
        return Err("undefined planar contact".into());
    }
    let step = sep.map(|v| -(n - radius - shift) / n * v);
    let mut g = [a.shift(step), b];
    let d = super::rotation_weights(rod, surface);
    orient(
        &mut g,
        [x, y],
        d,
        Some(b.leg()),
        model.templates[0].numerics.angles,
    )?;
    let mut change = sub(center(a, b), center(g[0], g[1]));
    let h = g[1].center[2];
    change[2] = if (floor..=floor + 0.01).contains(&h) {
        0.
    } else {
        floor - h
    };
    let posed = g[0].shift(change);
    posed
        .plane_shift(model.size, shift, [0.; 3])?
        .store(p, site);
    *carrier = Carrier {
        center: pivot,
        site: tip,
    };
    Ok(())
}
