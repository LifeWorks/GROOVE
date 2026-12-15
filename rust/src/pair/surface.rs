//! Integrated encounter probabilities for bulk motion near a uniform surface.
use super::{difference, scaled, PairKernel3D, Result};
use std::f64::consts::{FRAC_2_SQRT_PI, PI};

/// One bulk site approaching an implicit plane or spherical compartment.
/// Pass the intrinsic rate from the input, before the half-space correction.
#[derive(Debug, Clone, Copy)]
pub struct SurfaceKernel3D {
    pair: PairKernel3D,
    dt: f64,
    complement: f64,
}

fn nonnegative(v: f64) -> Result<f64> {
    if v.is_finite() && v >= 0. {
        Ok(v)
    } else {
        Err("expected finite nonnegative surface quantity".into())
    }
}
fn probability(p: f64) -> Result<f64> {
    if (0.0..=1.0).contains(&p) {
        Ok(p)
    } else {
        Err("invalid surface probability, check density and time step".into())
    }
}

impl SurfaceKernel3D {
    /// Relative diffusivity in nm²/µs, time step in µs, radius in nm
    /// and intrinsic association rate in nm³/µs.
    pub fn new(diffusion: f64, dt: f64, radius: f64, on: f64) -> Result<Self> {
        let ka = 2. * nonnegative(on)?;
        let pair = PairKernel3D::new(diffusion, dt, radius, ka)?;
        let kd = 4. * PI * radius * diffusion;
        let complement = if ka > kd {
            (kd / ka) / (1. + kd / ka)
        } else {
            1. / (1. + ka / kd)
        };
        Ok(Self {
            pair,
            dt,
            complement,
        })
    }
    /// Reflecting offset measured from the surface, in nm.
    pub fn reflection_offset(self) -> f64 {
        self.pair.radius() * self.pair.fraction
    }

    /// Probability of leaving the surface, for an intrinsic off rate in s⁻¹.
    pub fn dissociation(self, off: f64) -> Result<f64> {
        let lambda = nonnegative(off)? * 1e-6 * self.complement;
        probability(-(-lambda * self.dt).exp_m1())
    }

    /// Integral over the plane, in nm². Distances below contact are evaluated
    /// at the contact radius. Multiply by the free surface density once.
    pub fn capture_area(self, z: f64) -> Result<f64> {
        let radius = self.pair.radius();
        let x = (nonnegative(z)? - radius).max(0.) / self.pair.length;
        if x >= 28. || self.pair.fraction == 0. {
            return Ok(0.);
        }
        let b = self.pair.b;
        let area = 2. * PI * radius * radius * self.pair.fraction;
        // With S(x)=erfcx(x), h(x)=1-sqrt(pi)*x*S(x), the bracket is
        // 2 b h(x)/sqrt(pi) - (S(x)-S(x+b)). For small b integrate
        // the derivative of h to avoid cancelling the first-order terms.
        let normalized = if b <= 0.01 * (1. + x) {
            let integrand = |t: f64| {
                let u = x + t * b;
                let (s, h) = scaled(u);
                (1. - t) * (PI.sqrt() * s - 2. * u * h)
            };
            let sum = (1..8)
                .map(|i| {
                    if i % 2 == 1 {
                        4. * integrand(i as f64 / 8.)
                    } else {
                        2. * integrand(i as f64 / 8.)
                    }
                })
                .sum::<f64>();
            self.complement * FRAC_2_SQRT_PI * b * b * (integrand(0.) + sum) / 24.
        } else {
            FRAC_2_SQRT_PI * (0.5 * self.pair.length / radius) * scaled(x).1
                - self.complement * difference(x, b)
        };
        nonnegative(area * normalized * (-x * x).exp())
    }

    /// Binding probability at distance z in nm and free sites per nm².
    pub fn planar(self, z: f64, density: f64) -> Result<f64> {
        probability(nonnegative(density)? * self.capture_area(z)?)
    }

    /// Probability of crossing a spherical surface from radial position r.
    /// Use r below the sphere radius for exit and above it for entry.
    /// All distances are in nm and the density is in sites per nm².
    pub fn compartment(self, r: f64, radius: f64, density: f64) -> Result<f64> {
        nonnegative(r)?;
        nonnegative(density)?;
        if !radius.is_finite() || radius <= self.pair.radius() {
            return Err("sphere smaller than contact radius".into());
        }
        let gap = (r - radius).abs().max(self.pair.radius());
        let r = if r < radius {
            radius - gap
        } else {
            radius + gap
        };
        // At the center the two integration boundaries coincide. Integrate
        // r' P(r') over their narrow interval in normalized coordinates.
        if r < 1e-5 * radius.min(self.pair.length) {
            let f = |d| self.pair.association(d).map(|p| d * p);
            return probability(
                4. * PI * radius * density * (f(radius - r)? + 4. * f(radius)? + f(radius + r)?)
                    / 6.,
            );
        }
        probability(
            density * (radius / r) * (self.capture_area(gap)? - self.capture_area(radius + r)?),
        )
    }
}
