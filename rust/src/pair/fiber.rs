use super::{difference, erfc, scaled, Encounter};
use crate::Result;
use std::f64::consts::{FRAC_2_SQRT_PI, PI};

/// One-dimensional relative diffusion on a straight fiber. Positive radii
/// use a partially absorbing boundary. At zero radius the reference uses
/// the same-side propagator of a full-line point sink of strength 2 ka.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairKernel1D {
    radius: f64,
    length: f64,
    b: f64,
    cutoff: f64,
}

fn erf(x: f64) -> f64 {
    if x < 0.001 {
        let u = x * x;
        FRAC_2_SQRT_PI * x * (1. - u / 3. + u * u / 10.)
    } else {
        1. - erfc(x)
    }
}

impl PairKernel1D {
    /// D is the sum of axial diffusivities in nm²/µs, dt is in µs,
    /// radius in nm, and ka in nm/µs after division by the capture area.
    pub fn new(d: f64, dt: f64, radius: f64, ka: f64) -> Result<Self> {
        if ![d, dt, radius, ka]
            .iter()
            .all(|&x| x.is_finite() && x >= 0.)
            || dt == 0.
        {
            return Err("invalid fiber kernel parameters".into());
        }
        let length = (4. * d * dt).sqrt();
        let b = if d == 0. { ka } else { ka * (dt / d).sqrt() };
        let cutoff = radius + 4. * (2. * d * dt).sqrt();
        if !b.is_finite() || !cutoff.is_finite() || (d > 0. && (length == 0. || cutoff <= radius)) {
            return Err("fiber kernel outside numerical range".into());
        }
        Ok(Self {
            radius,
            length,
            b,
            cutoff,
        })
    }

    /// Inclusive one-dimensional encounter cutoff in nm.
    pub fn cutoff(self) -> f64 {
        self.cutoff
    }

    /// Capture distance in nm.
    pub fn radius(self) -> f64 {
        self.radius
    }

    /// Unweighted association probability, clamping overlaps to contact.
    pub fn association(self, distance: f64) -> Result<f64> {
        if !distance.is_finite() || distance < 0. {
            return Err("invalid fiber distance".into());
        }
        if self.b == 0. {
            return Ok(0.);
        }
        let gap = (distance - self.radius).max(0.);
        if self.length == 0. {
            return Ok(if gap <= 1e-6 { 1. } else { 0. });
        }
        let x = gap / self.length;
        if x > 28. {
            return Ok(0.);
        }
        Ok((-x * x).exp() * difference(x, self.b))
    }

    /// Conditional propagator divided by the normalized free density.
    pub fn density_ratio(self, previous: f64, current: f64, survival: f64) -> Result<f64> {
        if self.length == 0.
            || survival <= 0.
            || !(0. ..=1.).contains(&survival)
            || ![previous, current]
                .iter()
                .all(|&r| r.is_finite() && r >= self.radius)
        {
            return Err("invalid fiber survival or separation".into());
        }
        let x = (current - self.radius) / self.length;
        let y = (previous - self.radius) / self.length;
        let z = 4. * x * y;
        let sum = x + y;
        let (v, h) = scaled(sum + self.b);
        // 1 - sqrt(pi) b erfcx(sum+b), retaining the small tail at contact.
        let residual = h + PI.sqrt() * sum * v;
        let direct = -(-z).exp_m1();
        let image = (-z).exp() * residual;
        let ratio = if self.radius == 0. {
            (direct + image) / survival
        } else {
            let norm = 0.5 * (erf(y) + erf((previous + self.radius) / self.length));
            let free = -(-4. * (current / self.length) * (previous / self.length)).exp_m1();
            (direct + 2. * image) * norm / free / survival
        };
        if !ratio.is_finite() || ratio <= 0. {
            return Err("unrepresentable fiber density ratio".into());
        }
        Ok(ratio)
    }

    pub(crate) fn weighted(self, distance: f64, weight: f64) -> Result<Encounter> {
        self.evaluate(distance, weight, false)
    }

    fn evaluate(self, distance: f64, weight: f64, selecting: bool) -> Result<Encounter> {
        let p = self.association(distance)? * weight;
        if self.b == 0.
            || distance > self.cutoff
            || !weight.is_finite()
            || weight <= 0.
            || !p.is_finite()
            || p < 0.
            || (!selecting && p > 1.)
        {
            return Err("invalid weighted fiber encounter".into());
        }
        // As in 3D, a finite above-one threshold in a live scan is
        // certain. No survivor can carry that weight to the next step.
        Ok(Encounter::planar(
            distance.max(self.radius),
            weight,
            p.min(1.),
        ))
    }

    /// Supply the preceding encounter of this pair, or None on first entry.
    pub fn encounter(self, distance: f64, old: Option<Encounter>) -> Result<Option<Encounter>> {
        self.advance(distance, old, false)
    }

    pub(super) fn advance(
        self,
        distance: f64,
        old: Option<Encounter>,
        selecting: bool,
    ) -> Result<Option<Encounter>> {
        if !distance.is_finite() || distance < 0. {
            return Err("invalid fiber distance".into());
        }
        if distance > self.cutoff || self.b == 0. {
            return Ok(None);
        }
        let r = distance.max(self.radius);
        let weight = match old {
            Some(e) if e.kernel.is_some() => return Err("incompatible fiber history".into()),
            Some(e) if e.distance < self.cutoff => {
                e.weight * self.density_ratio(e.distance, r, e.survival())?
            }
            _ => 1.,
        };
        self.evaluate(r, weight, selecting).map(Some)
    }
}
