//! Radial diffusion outside a partially absorbing disk. Lengths in the
//! linear system are scaled by sqrt(D dt), time by dt. The solver stores
//! factored Green functions at each inverse Laplace quadrature node.
use crate::numerics::{Integration, Numerics, Tolerance};
use crate::{Encounter, Result};
use std::{
    f64::consts::PI,
    ops::{Add, Mul, Sub},
};

const SCALE: f64 = 50.;
const LAST: usize = 351;
const TERMS: usize = 18;

#[derive(Clone, Copy, Debug)]
struct Z(f64, f64);

impl Z {
    fn inverse(self) -> Self {
        let d = self.0 * self.0 + self.1 * self.1;
        Self(self.0 / d, -self.1 / d)
    }
}
impl Add for Z {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
}
impl Sub for Z {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1)
    }
}
impl Mul for Z {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        Self(self.0 * b.0 - self.1 * b.1, self.1 * b.0 + self.0 * b.1)
    }
}
impl Mul<f64> for Z {
    type Output = Self;
    fn mul(self, b: f64) -> Self {
        Self(self.0 * b, self.1 * b)
    }
}

#[derive(Debug)]
struct Term {
    row: Vec<Z>,
    column: Vec<Z>,
    flux: Z,
    areas: [f64; 2],
}

// Fixed Talbot contour at dimensionless time one. The two halves are
// conjugate, so the sum needs only real parts on the upper half.
fn contour(i: usize) -> (Z, Z) {
    let mu = 0.4 * TERMS as f64;
    if i == 0 {
        return (Z(mu, 0.), Z(0.2 * mu.exp(), 0.));
    }
    let theta = PI * i as f64 / TERMS as f64;
    let cot = theta.tan().recip();
    let s = Z(mu * theta * cot, mu * theta);
    let w = Z(s.1.cos(), s.1.sin()) * Z(1., theta * (1. + cot * cot) - cot) * (0.4 * s.0.exp());
    (s, w)
}

impl Term {
    fn new(s: Z, w: Z, a: f64, sink: f64, sub: usize, extent: usize) -> Self {
        let h = 1. / (SCALE * sub as f64);
        let absorbing = sink == f64::INFINITY;
        // Reflecting outer boundary 13 diffusion lengths beyond the
        // encounter zone. The inner half-cell loses mass at rate k/D.
        let n = extent * sub;
        let mut inverse = Vec::with_capacity(n + 1);
        let mut ratio = Vec::with_capacity(n + 1);
        let mut inward = 0.;
        let mut lower = Z(0., 0.);
        for i in 0..=n {
            let r = a + i as f64 * h;
            let outward = if i == n {
                0.
            } else {
                2. * PI * (r + h * 0.5) / h
            };
            let volume = if i == 0 {
                PI * h * (a + 0.25 * h)
            } else if i == n {
                PI * h * (r - 0.25 * h)
            } else {
                2. * PI * r * h
            };
            let diagonal = s * volume + Z(inward + outward + if i == 0 { sink } else { 0. }, 0.);
            let pivot = if i == 0 && absorbing {
                Z(0., 0.)
            } else {
                (diagonal - lower * inward).inverse()
            };
            inverse.push(pivot);
            lower = pivot * outward;
            ratio.push(lower);
            inward = outward;
        }
        // Invert the tridiagonal resolvent in factored form. For i <= j,
        // G(i,j) = G(j,j) product(ratio[i..j]). Sample every sub-th point.
        for i in (0..n).rev() {
            inverse[i] = inverse[i] + ratio[i] * ratio[i] * inverse[i + 1];
        }
        let mut row = Vec::with_capacity(LAST + 1);
        let mut column = Vec::with_capacity(LAST + 1);
        let mut product = Z(1., 0.);
        // Dirichlet limit. The first Green row is zero but its flux
        // stays finite. Scale the columns by the sink in the limit:
        // sink * G00 -> 1 and sink * ratio[0] -> outward[0].
        let first = if absorbing {
            row.push(Z(0., 0.));
            column.push(w);
            product = Z(2. * PI * (a + h * 0.5) / h, 0.);
            1
        } else {
            0
        };
        // Sum the radial finite-volume equations outside an endpoint.
        // Internal face currents cancel. Only the outer half of cell i
        // and its current through the face at r+h/2 remain. This uses
        // the full solved interval without an additional radial quadrature.
        let flux = if absorbing {
            s.inverse()
        } else {
            s.inverse() * sink
        };
        let area = |r: f64, here: Z, next: Z| {
            let half = PI * h * (r + 0.25 * h);
            let face = 2. * PI * (r + 0.5 * h) / h;
            (flux * (here * half + (here - next) * face * s.inverse())).0
        };
        let outer = 6 * SCALE as usize * sub;
        let mut areas = [0.; 2];
        if absorbing {
            areas[0] = area(a, w, w * inverse[1] * product);
        }
        for i in first..=LAST * sub {
            if i == 0 || i == outer {
                areas[usize::from(i == outer)] = area(
                    a + i as f64 * h,
                    w * inverse[i] * product,
                    w * inverse[i + 1] * (product * ratio[i]),
                );
            }
            if i % sub == 0 {
                row.push(product.inverse());
                column.push(w * inverse[i] * product);
            }
            product = product * ratio[i];
        }
        Self {
            row,
            column,
            flux,
            areas,
        }
    }
}

// exp(-x) I0(x). Positive series at small x, asymptotic series when
// direct evaluation of I0 could overflow.
fn scaled_i0(x: f64) -> f64 {
    let mut sum = 1.;
    let mut term = 1.;
    if x < 32. {
        for n in 1..=96 {
            term *= (x / (2. * n as f64)).powi(2);
            sum += term;
            if term <= sum * f64::EPSILON {
                break;
            }
        }
        sum * (-x).exp()
    } else {
        for n in 1..=18 {
            term *= ((2 * n - 1) as f64).powi(2) / (8. * x * n as f64);
            sum += term;
            if term <= sum * f64::EPSILON {
                break;
            }
        }
        sum / (2. * PI * x).sqrt()
    }
}

fn free(r: f64, x: f64) -> f64 {
    (-0.25 * (r - x).powi(2)).exp() * scaled_i0(r * x * 0.5) / (4. * PI)
}

// Probability of a free displacement ending outside the excluded disk.
// Eight-point Gauss-Legendre quadrature over intervals of length <= 2.
fn normalizer(a: f64, r: f64, width: f64, tail: f64) -> f64 {
    let mut value = 1.;
    let mut right = a;
    let left = (a - tail.max(14.)).max(0.);
    while right > left {
        let half = (right - left).min(width) * 0.5;
        let mid = right - half;
        for (node, weight) in [
            (0.1834346424956498, 0.362683783378362),
            (0.525532409916329, 0.3137066458778873),
            (0.7966664774136267, 0.2223810344533745),
            (0.9602898564975363, 0.1012285362903763),
        ] {
            for x in [mid - half * node, mid + half * node] {
                value -= 2. * PI * x * free(r, x) * weight * half;
            }
        }
        right = if right - left <= width {
            left
        } else {
            right - width
        };
    }
    value
}

// Used by both Complex::update_properties for surface-bound groups and
// determine_2D_bimolecular_reaction_probability for relative diffusion.
pub(crate) fn quantize(d: f64) -> f64 {
    let (factor, step) = if d < 1e-4 {
        (1e5, 1e-5)
    } else if d < 1e-3 {
        (1e4, 1e-4)
    } else if d < 1e-2 {
        (1e3, 1e-3)
    } else {
        (100., 0.01)
    };
    (d * factor).round() * step
}

// Bound memory to one cached table per product. A different complex can
// present the same site with a different diffusion coefficient or rate.
#[derive(Debug)]
pub(crate) struct TableCache<T>(std::sync::OnceLock<(f64, f64, Result<T>)>);
impl<T> Default for TableCache<T> {
    fn default() -> Self {
        Self(Default::default())
    }
}
impl<T: Clone> TableCache<T> {
    pub fn resolve(&self, d: f64, k: f64, build: impl Fn() -> Result<T>) -> Result<T> {
        let (mobility, rate, result) = self.0.get_or_init(|| (d, k, build()));
        if d == *mobility && k == *rate {
            result.clone()
        } else {
            build()
        }
    }
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.0.get().is_none()
    }
}

#[test]
fn planar_cache_separates_mobilities_and_rates() {
    let cache = TableCache::default();
    assert_eq!(cache.resolve(1., 2., || Ok(1)), Ok(1));
    assert_eq!(cache.resolve(2., 2., || Ok(2)), Ok(2));
    assert_eq!(cache.resolve(1., 3., || Ok(3)), Ok(3));
    assert_eq!(cache.resolve(1., 2., || panic!("cache miss")), Ok(1));
}

#[derive(Debug, Clone)]
pub(crate) struct Plane {
    key: (f64, f64),
    pub radius: f64,
    scale: f64,
    terms: std::sync::Arc<[Term]>,
    probabilities: std::sync::Arc<[f64]>,
    norm: std::sync::Arc<[f64]>,
}

impl Plane {
    #[cfg(test)]
    pub fn new(radius: f64, d: f64, dt: f64, k: f64) -> Result<Self> {
        Self::configured(radius, d, dt, k, &Integration::default())
    }

    // Only reuse tables from earlier declarations. A dynamic first-hit
    // cache would make a resumed run depend on visit order and worker count.
    pub fn reused(&self, n: &Numerics, radius: f64, d: f64, dt: f64, k: f64) -> Option<Self> {
        if !n.enabled
            || self.radius != radius
            || !n.same_table(self.key, (d, k))
            || (self.key.1 == 0.) != (k == 0.)
            || !(d > 0. && k.is_finite())
        {
            return None;
        }
        let scale = (d * dt).sqrt();
        if !(0.1..=10000.).contains(&(radius / scale)) {
            return None;
        }
        // Keep the canonical key (no transitive drift), but measure cutoff
        // and interpolation in the current pair's diffusion lengths.
        Some(Self {
            scale,
            ..self.clone()
        })
    }

    pub fn configured(radius: f64, d: f64, dt: f64, k: f64, policy: &Integration) -> Result<Self> {
        let scale = (d * dt).sqrt();
        let a = radius / scale;
        let sink = k / d;
        if ![radius, d, dt, scale]
            .into_iter()
            .all(|v| v.is_finite() && v > 0.)
            || (!sink.is_finite() && k != f64::INFINITY)
            || sink < 0.
            || !(0.1..=10000.).contains(&a)
            || !(radius + 7. * scale).is_finite()
        {
            return Err("invalid or unresolved planar diffusion scales".into());
        }
        let standard = Integration::default();
        // At least the original domain. For tighter tails the free radial
        // factor exp(-x^2/4) determines the extra distance beyond the grid.
        let tail = (2. * (-policy.tail.ln()).max(0.).sqrt()).max(13.);
        let extent = ((7. + tail) * SCALE).ceil() as usize;
        let mut norm = Vec::with_capacity(LAST + 1);
        for i in 0..=LAST {
            let r = a + i as f64 / SCALE;
            let mut n = normalizer(a, r, 2., tail);
            if policy.norm != standard.norm {
                let mut converged = false;
                for width in [1., 0.5, 0.25, 0.125] {
                    let finer = normalizer(a, r, width, tail);
                    converged = policy.norm.matches(n, finer);
                    n = finer;
                    if converged {
                        break;
                    }
                }
                if !converged {
                    return Err("planar normalization did not meet the requested tolerance".into());
                }
            }
            if !(0.5 - 1e-10..=1. + 1e-10).contains(&n) {
                return Err("invalid planar normalization".into());
            }
            norm.push(n);
        }
        let mut result = Self {
            key: (d, k),
            radius,
            scale,
            norm: norm.into(),
            probabilities: Default::default(),
            terms: Default::default(),
        };
        let solve = |result: &mut Self, refinement: usize| -> Result<()> {
            let mut terms = Vec::with_capacity(2 * TERMS);
            // Cancel the leading second-order finite-volume error.
            for (sub, factor) in [(2, -1. / 3.), (4, 4. / 3.)] {
                for i in 0..TERMS {
                    let (s, w) = contour(i);
                    terms.push(Term::new(s, w * factor, a, sink, sub * refinement, extent));
                }
            }
            let mut probabilities = Vec::with_capacity(LAST + 1);
            for i in 0..=LAST {
                let p = terms.iter().map(|t| (t.flux * t.column[i]).0).sum::<f64>();
                if !(-1e-9..=1. + 1e-9).contains(&p) {
                    return Err("invalid planar probability".into());
                }
                probabilities.push(p.clamp(0., 1.));
            }
            result.terms = terms.into();
            result.probabilities = probabilities.into();
            Ok(())
        };
        solve(&mut result, 1)?;
        if policy.table != standard.table || policy.fallback != standard.fallback {
            // Richardson extrapolation is fourth order. Check both capture
            // and the symmetric Green matrix on their full tabulated grid.
            let fallback = Tolerance {
                abs: policy.fallback,
                rel: policy.fallback,
            };
            for refinement in [2, 4, 8] {
                let previous = result.clone();
                solve(&mut result, refinement)?;
                if result.converged(&previous, policy.table)
                    || (refinement == 8 && result.converged(&previous, fallback))
                {
                    return Ok(result);
                }
            }
            return Err(
                "planar integration did not meet the requested or fallback tolerance".into(),
            );
        }
        Ok(result)
    }

    fn converged(&self, previous: &Self, tolerance: Tolerance) -> bool {
        let close = |x: f64, y: f64| (x - y).abs() / 15. <= tolerance.bound(x, y);
        (0..=LAST).all(|i| {
            close(self.probabilities[i], previous.probabilities[i])
                && (i..=LAST).all(|j| close(self.density(i, j), previous.density(i, j)))
        })
    }

    fn density(&self, i: usize, j: usize) -> f64 {
        self.terms
            .iter()
            .map(|t| (t.row[i.min(j)] * t.column[i.max(j)]).0)
            .sum::<f64>()
            / self.scale.powi(2)
    }
}

impl Plane {
    // Areas of the annuli starting at contact and at sigma+6*sqrt(D dt).
    // The latter is the lower bound for the finite blocking radius.
    pub(crate) fn capture_limits(&self) -> Result<[f64; 2]> {
        let [full, tail] = std::array::from_fn(|j| {
            self.terms.iter().map(|t| t.areas[j]).sum::<f64>() * self.scale.powi(2)
        });
        if !full.is_finite() || !(0.0..=full).contains(&tail) {
            return Err("invalid implicit disk capture areas".into());
        }
        Ok([full, tail])
    }

    // Integrate capture over concentric annuli with Simpson quadrature.
    pub(crate) fn capture_area(&self) -> f64 {
        let h = self.scale / SCALE;
        let integral = (0..=350)
            .map(|i| {
                let weight = if i == 0 || i == 350 {
                    1.
                } else if i % 2 == 1 {
                    4.
                } else {
                    2.
                };
                weight * (self.radius + i as f64 * h) * self.probabilities[i]
            })
            .sum::<f64>();
        2. * PI * h * integral / 3.
    }
    pub fn cutoff(&self) -> f64 {
        self.radius + 7. * self.scale
    }
    fn coordinate(&self, r: f64) -> f64 {
        ((r - self.radius) / self.scale * SCALE).clamp(0., 350.)
    }
    fn interpolate(&self, values: &[f64], r: f64) -> f64 {
        let x = self.coordinate(r);
        let i = x as usize;
        values[i] + x.fract() * (values[i + 1] - values[i])
    }
    fn transition(&self, previous: f64, current: f64) -> f64 {
        let x = self.coordinate(previous);
        let y = self.coordinate(current);
        let (i, j) = (x as usize, y as usize);
        // Follow calc_pirr on and off the diagonal. Resolve an exact grid
        // corner directly to avoid taking an infinite inverse distance.
        if i == j {
            return self.density(i, j);
        }
        let (mut total, mut weight) = (0., 0.);
        for a in [i, i + 1] {
            for b in [j, j + 1] {
                let d = (x - a as f64).hypot(y - b as f64);
                if d < 1e-12 {
                    return self.density(a, b);
                }
                total += self.density(a, b) / d;
                weight += 1. / d;
            }
        }
        total / weight
    }
    // May exceed one before a point contact is selected. Never install
    // that unbounded value as a survivor probability.
    pub(crate) fn threshold(&self, distance: f64, weight: f64) -> Result<f64> {
        if !distance.is_finite()
            || distance < self.radius
            || distance >= self.cutoff()
            || self.probabilities[0] == 0.
        {
            return Err("history outside planar reaction zone".into());
        }
        let threshold = weight * self.interpolate(&self.probabilities, distance);
        if !weight.is_finite() || weight <= 0. || !threshold.is_finite() || threshold < 0. {
            return Err("invalid weighted planar threshold".into());
        }
        Ok(threshold)
    }
    pub fn weighted(&self, distance: f64, weight: f64) -> Result<Encounter> {
        let probability = self.threshold(distance, weight)?;
        if probability > 1. {
            return Err(format!("out-of-range weighted planar probability {probability} at separation {distance}, weight {weight}"));
        }
        Ok(Encounter::planar(distance, weight, probability))
    }
    pub fn encounter(&self, r: f64, previous: Option<Encounter>) -> Result<Option<Encounter>> {
        self.advance(r, previous)?
            .map(|(distance, weight)| self.weighted(distance, weight))
            .transpose()
    }

    // The serial scan compares U in [0,1) directly with the
    // reweighted threshold. A finite value above one always ends the
    // scan if reached. Callers must discard this event before retaining
    // history, including when the pose fails or another candidate wins.
    pub(crate) fn selection_encounter(
        &self,
        r: f64,
        previous: Option<Encounter>,
    ) -> Result<Option<Encounter>> {
        let Some((distance, weight)) = self.advance(r, previous)? else {
            return Ok(None);
        };
        let probability = self.threshold(distance, weight)?.min(1.);
        Ok(Some(Encounter::planar(distance, weight, probability)))
    }

    fn advance(&self, r: f64, previous: Option<Encounter>) -> Result<Option<(f64, f64)>> {
        if !r.is_finite() || r < 0. {
            return Err("invalid planar distance".into());
        }
        if r >= self.cutoff() || self.probabilities[0] == 0. {
            return Ok(None);
        }
        let r = r.max(self.radius);
        let weight = if let Some(old) = previous {
            if !(0. ..1.).contains(&old.probability()) {
                return Err("impossible planar survivor".into());
            }
            let x = old.distance();
            let density = self.transition(x, r);
            let surviving = free(x / self.scale, r / self.scale) / self.scale.powi(2)
                * (1. - old.probability())
                / self.interpolate(&self.norm, x);
            if (density - surviving).abs() < 1e-10 {
                old.weight()
            } else {
                old.weight() * density / surviving
            }
        } else {
            1.
        };
        Ok(Some((r, weight)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numerical_table_reuse_preserves_current_scale_and_canonical_keys() {
        let disk = Plane::new(2., 4., 0.1, 100.).unwrap();
        let mut n = Numerics {
            enabled: true,
            ..Default::default()
        };
        let lookup = |n: &Numerics, d, k| disk.reused(n, 2., d, 0.1, k);
        assert!(lookup(&n, 4.01, 100.).is_none());
        assert!(lookup(&n, 4., 100.3).is_none());
        n.rate.rel = 0.005;
        n.diffusion.abs = 0.02;
        let reused = lookup(&n, 4.015, 100.3).unwrap();
        assert!(std::sync::Arc::ptr_eq(&disk.terms, &reused.terms));
        assert_eq!(reused.cutoff(), 2. + 7. * (4.015_f64 * 0.1).sqrt());
        assert!(reused.reused(&n, 2., 4.03, 0.1, 100.6).is_none());
        assert!(disk.reused(&n, 1., 4., 0.1, 100.).is_none());
        n.rate.abs = 500.;
        assert!(lookup(&n, 4., 0.).is_none());
    }

    #[test]
    fn numerical_integrator_refines_grid_without_relaxing_probability_checks() {
        let mut policy = Integration::default();
        policy.table.abs = 1e-8;
        policy.table.rel = 1e-8;
        policy.norm.abs = 1e-8;
        policy.norm.rel = 1e-8;
        policy.tail = 1e-24;
        let disk = Plane::configured(2., 4., 0.1, 100., &policy).unwrap();
        let expected = 0.59239687293;
        println!(
            "refined contact {:.14} normalization {:.14}",
            disk.probabilities[0], disk.norm[0]
        );
        assert!((disk.probabilities[0] - expected).abs() < 1e-9);
        policy.table = Tolerance {
            abs: 1e-24,
            rel: 1e-24,
        };
        assert!(Plane::configured(2., 4., 0.1, 100., &policy).is_ok());
        policy.fallback = 1e-24;
        assert!(Plane::configured(2., 4., 0.1, 100., &policy)
            .unwrap_err()
            .contains("fallback"));
    }

    #[test]
    #[ignore = "Pinned 1.4 independent tables on PBS"]
    fn upstream_planar_kernel_samples() {
        let source =
            std::fs::read_to_string(std::env::var("GROOVE_TABLE_VALUES").unwrap()).unwrap();
        let mut groups = 0;
        let mut failures = Vec::new();
        for rows in source.split("key ").skip(1) {
            let mut lines = rows.lines();
            let [id, a, d, k, t, n]: [f64; 6] = lines
                .next()
                .unwrap()
                .split_whitespace()
                .map(|v| v.parse().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            assert_eq!(id as usize, groups);
            groups += 1;
            assert!((351.0..=352.).contains(&n));
            let started = std::time::Instant::now();
            let table = match Plane::new(a, d, t, k) {
                Ok(table) => table,
                Err(e) => {
                    println!("table {id} {e}");
                    failures.push(id as usize);
                    continue;
                }
            };
            let elapsed = started.elapsed();
            if k.is_infinite() {
                assert!((table.probabilities[0] - 1.).abs() < 1e-9);
                assert!((0..=LAST).all(|j| table.density(0, j) == 0.));
            }
            let mut worst = [0_f64; 2];
            let mut checked = [0; 2];
            for line in lines {
                let mut fields = line.split_whitespace();
                let kind = fields.next().unwrap();
                let i: usize = fields.next().unwrap().parse().unwrap();
                let (slot, actual) = match kind {
                    "s" => (0, table.probabilities[i]),
                    "p" => {
                        let j: usize = fields.next().unwrap().parse().unwrap();
                        let density = table.density(i, j);
                        assert_eq!(density, table.density(j, i));
                        (1, density)
                    }
                    _ => panic!("unexpected record {line}"),
                };
                let expected: f64 = fields.next().unwrap().parse().unwrap();
                assert!(actual.is_finite() && expected.is_finite());
                checked[slot] += 1;
                worst[slot] = worst[slot].max((actual - expected).abs());
            }
            println!("table {id} {checked:?} max errors {worst:?} build {elapsed:?}");
            assert_eq!(
                checked,
                [
                    if k.is_infinite() {
                        0
                    } else {
                        (n as usize).div_ceil(7)
                    },
                    (n as usize).div_ceil(23).pow(2)
                ]
            );
            if worst.into_iter().any(|v| v > 1e-6) {
                failures.push(id as usize);
            }
        }
        assert_eq!(groups, 9);
        assert!(failures.is_empty(), "planar table keys {failures:?}");
    }

    #[test]
    fn serial_integrals() {
        let rows = include_str!("../tests/fixtures/plane/grid.txt")
            .lines()
            .map(|line| {
                line.split_whitespace()
                    .map(|x| x.parse::<f64>().unwrap())
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        assert_eq!(rows.len(), 120);
        let mass = include_str!("../tests/fixtures/plane/mass.txt")
            .lines()
            .map(|line| {
                line.split_whitespace()
                    .map(|x| x.parse::<f64>().unwrap())
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        assert_eq!(mass.len(), 24);
        for (block, expected) in rows.as_chunks::<40>().0.iter().zip(mass.as_chunks::<8>().0) {
            let row = &block[0];
            let plane = Plane::new(row[0], row[1], row[3], row[2]).unwrap();
            let mut worst = [0f64; 3];
            for row in block {
                let (i, j) = (row[4] as usize, row[5] as usize);
                let values = [plane.probabilities[i], plane.norm[i], plane.density(i, j)];
                if j == 0 {
                    let m = expected.iter().find(|x| x[1] as usize == i).unwrap();
                    assert_eq!(m[0], row[0]);
                    assert!((m[4] - m[3]).abs() < 1e-8);
                    let refined = m[4] + (m[4] - m[3]) / 15.;
                    assert!(
                        (values[0] - refined).abs() < 1e-9,
                        "{} {i} {} {refined}",
                        row[0],
                        values[0]
                    );
                }
                for (index, v) in values.iter().enumerate() {
                    assert!(v.is_finite());
                    worst[index] = worst[index].max((v - row[index + 6]).abs());
                }
            }
            eprintln!("planar absolute errors {worst:?}");
            assert!(worst[0] < 1.1e-5 && worst[1] < 1e-10 && worst[2] < 1e-9);
        }
    }

    #[test]
    fn large_finite_rates_match_the_sampled_serial_integrals() {
        // 318490 requested two interpolation pairs in the original-rate
        // return. The larger-rate samples were completed by 318478.
        let cases = [
            (
                250_000.,
                [
                    (133, 0.04457629943807143),
                    (134, 0.04309132231222998),
                    (240, 0.00043704643826955527),
                    (241, 0.00041447108794952735),
                ],
            ),
            (
                2_500_000.,
                [
                    (0, 0.999977393267401),
                    (5, 0.9300143751521033),
                    (40, 0.5136507346945872),
                    (80, 0.21186567328893646),
                ],
            ),
        ];
        for (k, samples) in cases {
            let plane = Plane::new(2., 4., 0.1, k).unwrap();
            for (i, expected) in samples {
                let error = (plane.probabilities[i] - expected).abs();
                eprintln!("rate {k}, row {i}, absolute difference {error:.9e}");
                assert!(error < 1.1e-5);
            }
        }
        // The PBS comparison joins these rows to completed serial radii by
        // index. The independent integrations finish in a different order.
        if let Some(path) = std::env::var_os("GROOVE_PLANE_GRID_TSV") {
            use std::io::Write;
            let mut out = std::io::BufWriter::new(std::fs::File::create_new(path).unwrap());
            writeln!(out, "rate\tindex\tradius\tprobability").unwrap();
            for k in [988.19 / 4., 250_000., 2_500_000.] {
                let plane = Plane::new(2., 4., 0.1, k).unwrap();
                for (i, p) in plane.probabilities.iter().enumerate() {
                    let radius = plane.radius + (i as f64 / SCALE) * plane.scale;
                    writeln!(out, "{k}\t{i}\t{radius}\t{p:.17e}").unwrap();
                }
            }
            out.flush().unwrap();
        }
    }

    #[test]
    fn contact_scale_and_reweighting() {
        let k = Plane::new(2., 4., 0.1, 100.).unwrap();
        let doubled = Plane::new(4., 16., 0.1, 400.).unwrap();
        assert!(k.probabilities.windows(2).all(|p| p[0] >= p[1]));
        assert_eq!(k.probabilities, doubled.probabilities);
        let contact = k.encounter(2., None).unwrap().unwrap();
        assert!((contact.probability() - 0.59239687293).abs() < 1e-9);
        let r = 2. + k.scale;
        let next = k.encounter(r, Some(contact)).unwrap().unwrap();
        let ratio = 0.016447093083688028 * 0.591770406304664
            / (free(2. / k.scale, r / k.scale) / k.scale.powi(2) * (1. - contact.probability()));
        assert!((next.weight() - ratio).abs() < 1e-8);
        assert!((next.probability() - ratio * 0.213600026388).abs() < 1e-8);
        assert_eq!(k.transition(r, r), k.density(50, 50));
        assert!(k.transition(r + 0.001, r + 0.016).is_finite());
        assert!(k.encounter(k.cutoff(), Some(contact)).unwrap().is_none());
        assert!(k.weighted(1.99, 1.).is_err());
        assert!(k.weighted(2., 2.).is_err());
        assert!(k.weighted(2., f64::NAN).is_err());
    }
    #[test]
    fn planar_point_step_95_is_certain_and_never_a_survivor() {
        // rev_2D, seed 1, slots 584 and 1298.
        let k = Plane::new(2., 4., 0.1, 100.).unwrap();
        let old = k.weighted(2.8104150470317837, 1.9200736523889472).unwrap();
        let r = 2.036363417588901;
        let e = k.selection_encounter(r, Some(old)).unwrap().unwrap();
        assert!((e.weight() - 1.8098821417473345).abs() < 1e-10);
        assert_eq!(e.probability(), 1.);
        assert!(k.weighted(r, e.weight()).is_err());
        assert!(k.encounter(r, Some(old)).is_err());
        assert!(k.selection_encounter(r, Some(e)).is_err());
        assert!(k
            .selection_encounter(r, Some(Encounter::planar(r, f64::INFINITY, 0.)))
            .is_err());
        assert!(k
            .selection_encounter(k.cutoff(), Some(old))
            .unwrap()
            .is_none());
    }

    #[test]
    fn reflecting_disk_and_unresolved_scales() {
        let reflecting = Plane::new(2., 4., 0.1, 0.).unwrap();
        assert!(reflecting.encounter(2., None).unwrap().is_none());
        assert!(reflecting.weighted(2., 1.).is_err());
        for d in [0., 1e-12, 1e9, f64::INFINITY, f64::NAN] {
            assert!(Plane::new(2., d, 0.1, 100.).is_err());
        }
    }

    #[test]
    fn serial_mobility_resolution() {
        for (d, expected) in [
            (0.000002, 0.),
            (0.000024, 0.00002),
            (0.000612, 0.0006),
            (0.0028, 0.003),
            (40. / 21., 1.90),
        ] {
            assert!((quantize(d) - expected).abs() < 1e-15);
        }
    }
}
