//! Axial 1D and radial 3D point-pair probabilities. Distances in nm, time in µs.
mod fiber;
pub use fiber::PairKernel1D;
mod surface;
use crate::Result;
use std::f64::consts::{FRAC_2_SQRT_PI, PI};
pub use surface::SurfaceKernel3D;

// Compute erfcx(x) and h(x) = 1 - sqrt(pi) x erfcx(x) together.
// The latter is also -sqrt(pi)/2 times the derivative of erfcx.
fn scaled(x: f64) -> (f64, f64) {
    debug_assert!(x >= 0.);
    if x < 1. {
        // Power series of exp(x²) erf(x), with positive terms.
        let mut term = x;
        let mut sum = term;
        for n in 1..=24 {
            term *= 2. * x * x / (2 * n + 1) as f64;
            sum += term;
            if term <= f64::EPSILON * sum {
                break;
            }
        }
        let value = (x * x).exp() - FRAC_2_SQRT_PI * sum;
        return (value, 1. - PI.sqrt() * x * value);
    }
    // Laplace continued fraction. Retain the tail for h near infinity.
    let depth = fraction_depth(x);
    let mut tail = 0.;
    for i in (1..=depth).rev() {
        tail = 0.5 * i as f64 / (x + tail);
    }
    fraction_values(x, tail)
}

const fn fraction_depth(x: f64) -> usize {
    12 + (230. / (x * x)) as usize
}

fn fraction_values(x: f64, tail: f64) -> (f64, f64) {
    (0.5 * FRAC_2_SQRT_PI / (x + tail), tail / (x + tail))
}

type ScaledPair = ((f64, f64), (f64, f64));

fn scaled_pair(x: f64, y: f64) -> ScaledPair {
    if x < 1. || y < 1. {
        return (scaled(x), scaled(y));
    }
    let (a, b) = fraction_tails(x, y, fraction_depth(x), fraction_depth(y), 0);
    (fraction_values(x, a), fraction_values(y, b))
}

// Start the longer fraction first so each argument keeps the scalar
// depth and order of operations. A caller can finish both below stop.
fn fraction_tails(x: f64, y: f64, nx: usize, ny: usize, stop: usize) -> (f64, f64) {
    let common = nx.min(ny);
    let start = |v: f64, n| {
        let mut tail = 0.;
        for i in (common + 1..=n).rev() {
            tail = 0.5 * i as f64 / (v + tail);
        }
        tail
    };
    let (mut a, mut b) = (start(x, nx), start(y, ny));
    for i in (stop + 1..=common).rev() {
        let numerator = 0.5 * i as f64;
        a = numerator / (x + a);
        b = numerator / (y + b);
    }
    (a, b)
}

// A continuing encounter needs two scaled functions for the density and
// two for the new association. Group the gap with the previous outer
// distance, then interleave the common part of all four recurrences.
fn scaled_encounter(y: f64, outer: f64, shift: f64, image: f64) -> (ScaledPair, ScaledPair) {
    if y < 1. || outer < 1. {
        return (scaled_pair(y, shift), scaled_pair(image, outer));
    }
    let [ny, no, ns, ni] = [y, outer, shift, image].map(fraction_depth);
    let common = ny.min(no).min(ns).min(ni);
    let (mut a, mut b) = fraction_tails(y, outer, ny, no, common);
    let (mut c, mut d) = fraction_tails(shift, image, ns, ni, common);
    for i in (1..=common).rev() {
        let numerator = 0.5 * i as f64;
        a = numerator / (y + a);
        b = numerator / (outer + b);
        c = numerator / (shift + c);
        d = numerator / (image + d);
    }
    (
        (fraction_values(y, a), fraction_values(shift, c)),
        (fraction_values(image, d), fraction_values(outer, b)),
    )
}

// Group independent continued fractions of similar depth. Only the
// schedule changes. Each lane still starts with a zero tail and works
// down from its original depth to one, exactly as in scaled().
fn scaled_batch(values: &mut [(f64, f64)]) {
    const LANES: usize = 8;
    let mut heads = [usize::MAX; fraction_depth(1.) + 1];
    let mut next = Vec::with_capacity(values.len());
    for (i, value) in values.iter_mut().enumerate() {
        let x = value.0;
        if x < 1. {
            *value = scaled(x);
            next.push(usize::MAX);
        } else {
            next.push(std::mem::replace(&mut heads[fraction_depth(x)], i));
        }
    }
    let mut batch = [(0, 0); LANES];
    let mut used = 0;
    for (depth, mut i) in heads.into_iter().enumerate().rev() {
        while i != usize::MAX {
            batch[used] = (i, depth);
            used += 1;
            i = next[i];
            if used == LANES {
                let x = batch.map(|(slot, _)| values[slot].0);
                let mut tails = [0.; LANES];
                for lane in 0..LANES {
                    for k in (depth + 1..=batch[lane].1).rev() {
                        tails[lane] = 0.5 * k as f64 / (x[lane] + tails[lane]);
                    }
                }
                for k in (1..=depth).rev() {
                    let numerator = 0.5 * k as f64;
                    for lane in 0..LANES {
                        tails[lane] = numerator / (x[lane] + tails[lane]);
                    }
                }
                for lane in 0..LANES {
                    values[batch[lane].0] = fraction_values(x[lane], tails[lane]);
                }
                used = 0;
            }
        }
    }
    for &(slot, _) in &batch[..used] {
        values[slot] = scaled(values[slot].0);
    }
}

fn difference(x: f64, b: f64) -> f64 {
    difference_terms(x, b, scaled_pair(x, x + b)).0
}

// Return the difference and the first erfcx value for the next encounter.
fn difference_terms(x: f64, b: f64, (start, end): ScaledPair) -> (f64, f64) {
    if b <= 0.001 * (1. + x) {
        // Simpson integration of -erfcx' avoids subtracting close values.
        let mid = scaled(x + 0.5 * b).1;
        (
            b * FRAC_2_SQRT_PI * (start.1 + 4. * mid + end.1) / 6.,
            start.0,
        )
    } else {
        (start.0 - end.0, start.0)
    }
}

fn erfc(x: f64) -> f64 {
    (-x * x).exp() * scaled(x).0
}

/// Free-space kernel for two isotropically diffusing points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairKernel3D {
    radius: f64,
    length: f64,
    fraction: f64,
    b: f64,
    cutoff: f64,
}

/// One encounter, retained only when the same pair survives this step.
#[derive(Clone, Copy, Debug)]
pub struct Encounter {
    pub(crate) kernel: Option<PairKernel3D>,
    distance: f64,
    weight: f64,
    probability: f64,
    // A local evaluation already computed erfc of the normalized gap.
    // This derived quantity is never serialized or required on receipt.
    gap_erfc: Option<f64>,
}

#[derive(Clone, Copy)]
pub(crate) enum BulkHistory<'a> {
    First,
    Continuing(&'a Encounter),
    Catalyst(&'a Encounter),
}

impl<'a> BulkHistory<'a> {
    fn prior(self) -> Option<&'a Encounter> {
        match self {
            Self::First => None,
            Self::Continuing(old) | Self::Catalyst(old) => Some(old),
        }
    }
}

impl PartialEq for Encounter {
    fn eq(&self, other: &Self) -> bool {
        self.kernel == other.kernel
            && self.distance == other.distance
            && self.weight == other.weight
            && self.probability == other.probability
    }
}

impl Encounter {
    pub(crate) fn transferred(
        kernel: &Kernel,
        distance: f64,
        probability: f64,
        weight: f64,
    ) -> Result<Self> {
        if !weight.is_finite()
            || weight <= 0.
            || !distance.is_finite()
            || distance < 0.
            || distance >= kernel.cutoff()
            || !(0. ..=1.).contains(&probability)
        {
            return Err("invalid transferred encounter".into());
        }
        Ok(Self {
            kernel: match kernel {
                Kernel::Bulk(k) => Some(*k),
                _ => None,
            },
            distance: distance.max(kernel.radius()),
            weight,
            probability,
            gap_erfc: None,
        })
    }
    pub(crate) fn planar(distance: f64, weight: f64, probability: f64) -> Self {
        Self {
            kernel: None,
            distance,
            weight,
            probability,
            gap_erfc: None,
        }
    }

    /// Probability of association including the previous survival correction.
    pub fn probability(self) -> f64 {
        self.probability
    }
    // At very high rates the subtraction 1 - probability loses digits.
    // For an unweighted 3D encounter, complement the three factors in
    // passocF separately. Keep the selection probability unchanged.
    pub(crate) fn survival(self) -> f64 {
        let ordinary = 1. - self.probability;
        let Some(k) = self.kernel else {
            return ordinary;
        };
        if self.weight != 1. || self.probability < 0.999 || self.probability == 1. {
            return ordinary;
        }
        let gap = self.distance - k.radius;
        let x = gap / k.length;
        // erfc(x) >= 0.999 implies x < 0.001. The next term in erf
        // is bounded by 2*x^7/(42*sqrt(pi)).
        let xx = x * x;
        let erf = FRAC_2_SQRT_PI * x * (1. - xx / 3. + xx * xx / 10.);
        let tail = erf + (-xx).exp() * scaled(x + k.b).0;
        let complement = (0.5 * k.length / k.radius) / k.b;
        gap / self.distance + (k.radius / self.distance) * (complement + k.fraction * tail)
    }

    /// Accumulated density ratio since entering the reaction zone.
    pub fn weight(self) -> f64 {
        self.weight
    }
    /// Separation used in the radial calculation after clamping to contact.
    pub fn distance(self) -> f64 {
        self.distance
    }
}

impl PairKernel3D {
    /// Use the sum of the diffusivities (nm²/µs), time step (µs),
    /// contact radius (nm) and intrinsic association rate (nm³/µs).
    pub fn new(diffusion: f64, dt: f64, radius: f64, rate: f64) -> Result<Self> {
        let positive = |n: f64| n.is_finite() && n > 0.;
        if ![diffusion, dt, radius].into_iter().all(positive) || rate < 0. || !rate.is_finite() {
            return Err("invalid 3D pair parameters".into());
        }
        let length = 2. * diffusion.sqrt() * dt.sqrt();
        let kd = 4. * PI * diffusion * radius;
        let fraction = if rate > kd {
            1. / (1. + kd / rate)
        } else {
            let ratio = rate / kd;
            ratio / (1. + ratio)
        };
        let b = (1. + rate / kd) * (0.5 * length / radius);
        let cutoff = radius + 1.5 * 6_f64.sqrt() * length;
        if ![length, kd, b, cutoff].into_iter().all(positive)
            || cutoff <= radius
            || (rate > 0. && !positive(fraction))
        {
            return Err("unrepresentable 3D pair scales".into());
        }
        Ok(Self {
            radius,
            length,
            fraction,
            b,
            cutoff,
        })
    }

    /// Contact radius in nm.
    pub fn radius(self) -> f64 {
        self.radius
    }

    /// Upper distance limit for carrying encounter history.
    pub fn cutoff(self) -> f64 {
        self.cutoff
    }

    fn gap(self, distance: f64) -> Result<f64> {
        if !distance.is_finite() || distance < self.radius {
            return Err("expected finite separation at or beyond contact".into());
        }
        Ok((distance - self.radius) / self.length)
    }

    /// Single-step probability before history correction (C++ passocF).
    pub fn association(self, distance: f64) -> Result<f64> {
        Ok(self.association_terms(distance, None)?.0)
    }

    fn association_terms(
        self,
        distance: f64,
        values: Option<ScaledPair>,
    ) -> Result<(f64, Option<f64>)> {
        let x = self.gap(distance)?;
        if x >= 28. || self.fraction == 0. {
            return Ok((0., None));
        }
        let factor = (-x * x).exp();
        let values = values.unwrap_or_else(|| scaled_pair(x, x + self.b));
        let (diff, start) = difference_terms(x, self.b, values);
        let p = self.fraction * (self.radius / distance) * factor * diff;
        if !(0. ..=1.).contains(&p) {
            return Err("invalid association probability".into());
        }
        Ok((p, Some(factor * start)))
    }

    /// Irreversible density divided by the free density conditioned on
    /// surviving the previous step (C++ pirr_pfree_ratio_psF).
    pub fn density_ratio(self, previous: f64, current: f64, survival: f64) -> Result<f64> {
        self.density_ratio_with_gap(previous, current, survival, None, |a, outer, _| {
            scaled_pair(a, outer)
        })
    }

    fn density_ratio_with_gap(
        self,
        previous: f64,
        current: f64,
        survival: f64,
        gap_erfc: Option<f64>,
        values: impl FnOnce(f64, f64, f64) -> ScaledPair,
    ) -> Result<f64> {
        if !(survival > 0. && survival <= 1.) {
            return Err("invalid survival probability".into());
        }
        let x = self.gap(previous)?;
        let y = self.gap(current)?;
        let delta = (current - previous) / self.length;
        let common =
            (-delta * delta).exp() / (4. * PI * PI.sqrt() * self.length) / previous / current;
        if common == 0. {
            return Ok(1.);
        }
        let (u, v, z) = (
            previous / self.length,
            current / self.length,
            self.radius / self.length,
        );
        let a = x + y;
        let outer = u + z;
        let ((value, h), (outer_scaled, _)) = values(a + self.b, outer, y);
        let outer_erfc = (-outer * outer).exp() * outer_scaled;
        // Divide both densities by the direct Gaussian, leaving an image
        // term exp(-4xy). Use expm1 when either point is close to contact.
        let image = -4. * x * y;
        let irreversible = -image.exp_m1() + 2. * image.exp() * (h + PI.sqrt() * a * value);
        let norm = 1.
            + (-x * x).exp() * -(-4. * u * z).exp_m1() / (2. * PI.sqrt() * u)
            + 0.5 * (outer_erfc - gap_erfc.unwrap_or_else(|| erfc(x)));
        let free = -(-4. * u * v).exp_m1() * survival / norm;
        // The original tolerance is absolute and applies before division.
        if common * (irreversible - free).abs() < 1e-10 {
            return Ok(1.);
        }
        let ratio = irreversible / free;
        if !(ratio > 0. && ratio.is_finite()) {
            return Err("invalid pair density ratio".into());
        }
        Ok(ratio)
    }

    /// A catalyst can change rate or rotational mobility between visits.
    /// Only the radius and diffusion length determine the old scaled gap.
    pub(crate) fn updated_weight(self, old: Encounter, distance: f64) -> Result<f64> {
        self.weight_with(old, distance, |a, outer, _| scaled_pair(a, outer))
    }

    fn weight_with(
        self,
        old: Encounter,
        distance: f64,
        values: impl FnOnce(f64, f64, f64) -> ScaledPair,
    ) -> Result<f64> {
        let gap = old
            .kernel
            .filter(|k| k.radius == self.radius && k.length == self.length)
            .and(old.gap_erfc);
        Ok(old.weight
            * self.density_ratio_with_gap(old.distance, distance, old.survival(), gap, values)?)
    }

    /// Advance the history of a single pair. Pass None on first entry.
    /// Drop the returned history after association or upon leaving the zone.
    pub fn encounter(
        self,
        distance: f64,
        previous: Option<Encounter>,
    ) -> Result<Option<Encounter>> {
        self.advance(distance, previous, false)
    }

    fn advance(
        self,
        distance: f64,
        previous: Option<Encounter>,
        selecting: bool,
    ) -> Result<Option<Encounter>> {
        if !distance.is_finite() || distance < 0. {
            return Err("invalid encounter distance".into());
        }
        if distance >= self.cutoff || self.fraction == 0. {
            return Ok(None);
        }
        let distance = distance.max(self.radius);
        let weight = match previous {
            None => 1.,
            Some(old)
                if old.kernel.is_some_and(|k| {
                    k == self || (selecting && k.radius == self.radius && k.length == self.length)
                }) =>
            {
                // A selection may carry survival across a change of rate,
                // but the two kernels must have the same radius and length.
                self.updated_weight(old, distance)?
            }
            _ => return Err("incompatible encounter history".into()),
        };
        self.evaluate(distance, weight, selecting).map(Some)
    }

    pub(crate) fn weighted(self, distance: f64, weight: f64) -> Result<Encounter> {
        self.evaluate(distance, weight, false)
    }

    // A transferred history or changed kernel needs the original
    // reconstruction step before it can be used in a strict encounter.
    pub(crate) fn can_reuse(self, event: &Encounter) -> bool {
        event.kernel == Some(self) && event.gap_erfc.is_some() && event.probability < 1.
    }

    fn reweighted_with(
        self,
        distance: f64,
        history: BulkHistory<'_>,
        scaled_values: Option<(ScaledPair, ScaledPair)>,
    ) -> Result<Encounter> {
        let Some(old) = history.prior() else {
            return self.evaluate_with(distance, 1., false, scaled_values.map(|v| v.0));
        };
        let mut association = None;
        let weight = self.weight_with(*old, distance, |image, outer, y| {
            let (next, density) =
                scaled_values.unwrap_or_else(|| scaled_encounter(y, outer, y + self.b, image));
            association = Some(next);
            density
        })?;
        self.evaluate_with(
            distance,
            weight,
            matches!(history, BulkHistory::Catalyst(_)),
            association,
        )
    }

    /// Evaluate initial and continuing bulk contacts before selection.
    /// The caller's visit order is also the order of the committed results.
    pub(crate) fn reweight_contacts<T>(
        contacts: Vec<(Self, f64, BulkHistory<'_>, T)>,
        mut save: impl FnMut(T, Encounter),
    ) -> Result<()> {
        if contacts.len() < 16 {
            for (kernel, distance, history, slot) in contacts {
                save(slot, kernel.reweighted_with(distance, history, None)?);
            }
            return Ok(());
        }
        let mut values = Vec::with_capacity(2 * contacts.len());
        for &(kernel, distance, history, _) in &contacts {
            let y = kernel.gap(distance)?;
            values.push([(y, 0.), (y + kernel.b, 0.)]);
            if let Some(old) = history.prior() {
                let x = kernel.gap(old.distance)?;
                let outer = old.distance / kernel.length + kernel.radius / kernel.length;
                values.push([(x + y + kernel.b, 0.), (outer, 0.)]);
            }
        }
        scaled_batch(values.as_flattened_mut());
        let mut values = values.into_iter();
        for (kernel, distance, history, slot) in contacts {
            let [a, b] = values.next().expect("association terms");
            let event = if history.prior().is_some() {
                let [c, d] = values.next().expect("density terms");
                kernel.reweighted_with(distance, history, Some(((a, b), (c, d))))?
            } else {
                kernel.evaluate_with(distance, 1., false, Some((a, b)))?
            };
            save(slot, event);
        }
        Ok(())
    }

    // In a live point scan the reference compares U directly with the
    // reweighted threshold. A finite threshold above one is certain.
    // Stored survivors and the public probability API remain strict.
    fn evaluate(self, distance: f64, weight: f64, selecting: bool) -> Result<Encounter> {
        self.evaluate_with(distance, weight, selecting, None)
    }

    fn evaluate_with(
        self,
        distance: f64,
        weight: f64,
        selecting: bool,
        values: Option<ScaledPair>,
    ) -> Result<Encounter> {
        if self.fraction == 0. || distance >= self.cutoff {
            return Err("history outside reaction zone".into());
        }
        let (association, gap_erfc) = self.association_terms(distance, values)?;
        let probability = weight * association;
        if !weight.is_finite()
            || weight <= 0.
            || !probability.is_finite()
            || (!selecting && probability > 1.)
        {
            return Err("out-of-range weighted probability".into());
        }
        Ok(Encounter {
            kernel: Some(self),
            distance,
            weight,
            probability: probability.min(1.),
            gap_erfc,
        })
    }
}

/// Dispatch at the model boundary. Planar encounters use the immutable
/// type/state lookup to recover their particular table on each step.
#[derive(Debug)]
pub(crate) enum Kernel {
    Bulk(PairKernel3D),
    // A stationary centered pair has no relative Brownian motion. Its
    // contact radius is an exclusion distance at placement and creation.
    Stationary(f64),
    Fiber(PairKernel1D),
    Surface(std::sync::Arc<crate::plane::Plane>),
}

impl Kernel {
    // An axial channel acts on its own track only. A bulk participant
    // instead uses the full spatial distance to either track.
    pub(crate) fn supports_positions(&self, a: crate::input::Vec3, b: crate::input::Vec3) -> bool {
        !matches!(self, Self::Fiber(_)) || a[1..] == b[1..]
    }

    // Coordinate subtraction and repeated rigid translations can round
    // exact contact down slightly. Use one threshold for supplied free
    // pairs, released endpoints and subsequent point conflicts.
    pub(crate) fn overlaps(&self, distance: f64) -> bool {
        distance < self.radius() * (1. - 1e-10)
    }

    pub fn cutoff(&self) -> f64 {
        match self {
            Self::Bulk(k) => k.cutoff(),
            Self::Stationary(r) => *r,
            // The shared neighbor list uses a strict comparison.
            Self::Fiber(k) => f64::from_bits(k.cutoff().to_bits() + 1),
            Self::Surface(k) => k.cutoff(),
        }
    }
    pub fn radius(&self) -> f64 {
        match self {
            Self::Bulk(k) => k.radius(),
            Self::Stationary(r) => *r,
            Self::Fiber(k) => k.radius(),
            Self::Surface(k) => k.radius,
        }
    }
    pub fn weighted(&self, r: f64, w: f64) -> Result<Encounter> {
        match self {
            Self::Bulk(k) => k.weighted(r, w),
            Self::Stationary(_) => Err("stationary pair has no encounter history".into()),
            Self::Fiber(k) => k.weighted(r, w),
            Self::Surface(k) => k.weighted(r, w),
        }
    }
    // A transferred probability need not have been computed with this
    // kernel. A saturated selection may also exceed the strict bound.
    pub(crate) fn previous(&self, event: Encounter) -> Result<Encounter> {
        if let Self::Bulk(k) = self {
            if k.can_reuse(&event) {
                return Ok(event);
            }
        }
        self.weighted(event.distance, event.weight)
    }

    pub(crate) fn selection_encounter(
        &self,
        r: f64,
        prev: Option<Encounter>,
    ) -> Result<Option<Encounter>> {
        match self {
            Self::Surface(k) => k.selection_encounter(r, prev),
            // Use the new channel's density and the old channel's
            // survival when the same free pair changes state at contact.
            Self::Bulk(k) => k.advance(r, prev, true),
            Self::Stationary(_) => Ok(None),
            Self::Fiber(k) => k.advance(r, prev, true),
        }
    }
    pub fn encounter(&self, r: f64, prev: Option<Encounter>) -> Result<Option<Encounter>> {
        match self {
            Self::Bulk(k) => k.encounter(r, prev),
            Self::Stationary(_) => Ok(None),
            Self::Fiber(k) => k.encounter(r, prev),
            Self::Surface(k) => k.encounter(r, prev),
        }
    }
}

#[cfg(test)]
mod fiber_tests;

#[cfg(test)]
mod point_selection_tests {
    use super::*;

    #[test]
    fn paired_fractions_keep_both_scalar_results_bitwise() {
        let bits = |(v, h): (f64, f64)| [v.to_bits(), h.to_bits()];
        for (x, y) in [
            (0., 0.5),
            (0.9999999999999999, 1.),
            (1., 1.),
            (1.5, 1.500001),
            (1., 6.25),
            (28., 1.0001),
            (1e20, 1e200),
        ] {
            let (a, b) = scaled_pair(x, y);
            assert_eq!(bits(a), bits(scaled(x)));
            assert_eq!(bits(b), bits(scaled(y)));
        }
    }

    #[test]
    fn continuing_catalyst_matches_separate_density_and_association() {
        let earlier = PairKernel3D::new(50., 0.1, 1., 10.).unwrap();
        let later = PairKernel3D::new(50., 0.1, 1., 50.).unwrap();
        let event = earlier.weighted(9., 1.2).unwrap();
        let imported = Encounter::transferred(
            &Kernel::Bulk(earlier),
            event.distance,
            event.probability,
            event.weight,
        )
        .unwrap();
        for old in [event, imported] {
            for r in [1., 1. + later.length, 12., later.cutoff().next_down()] {
                let weight = old.weight
                    * later
                        .density_ratio(old.distance, r, old.survival())
                        .unwrap();
                let expected = later.evaluate(r, weight, true).unwrap();
                let found = later
                    .reweighted_with(r, BulkHistory::Catalyst(&old), None)
                    .unwrap();
                assert_eq!(found.weight.to_bits(), expected.weight.to_bits());
                assert_eq!(found.probability.to_bits(), expected.probability.to_bits());
                assert_eq!(
                    found.gap_erfc.map(f64::to_bits),
                    expected.gap_erfc.map(f64::to_bits)
                );
            }
        }
    }

    #[test]
    fn batched_reweighting_preserves_scalar_bits_and_visit_order() {
        let first = PairKernel3D::new(50., 0.1, 1., 10.).unwrap();
        let second = PairKernel3D::new(45., 0.1, 1., 50.).unwrap();
        let local = first.weighted(9., 1.2).unwrap();
        let remote = Encounter::transferred(
            &Kernel::Bulk(first),
            local.distance,
            local.probability,
            local.weight,
        )
        .unwrap();
        for n in [1, 16, 27] {
            let mut contacts = Vec::new();
            let mut expected = Vec::new();
            for i in 0..n {
                let kernel = if i % 2 == 0 { first } else { second };
                let old = if i % 3 == 0 { &remote } else { &local };
                let r = [1., 1. + kernel.length, 12., kernel.cutoff().next_down()][i % 4];
                let weight = old.weight
                    * kernel
                        .density_ratio(old.distance, r, old.survival())
                        .unwrap();
                expected.push(kernel.evaluate(r, weight, true).unwrap());
                contacts.push((kernel, r, BulkHistory::Catalyst(old), i));
            }
            let mut seen = 0;
            PairKernel3D::reweight_contacts(contacts, |index, found| {
                assert_eq!(index, seen);
                let reference = expected[index];
                assert_eq!(found.probability.to_bits(), reference.probability.to_bits());
                assert_eq!(found.weight.to_bits(), reference.weight.to_bits());
                assert_eq!(
                    found.gap_erfc.map(f64::to_bits),
                    reference.gap_erfc.map(f64::to_bits)
                );
                seen += 1;
            })
            .unwrap();
            assert_eq!(seen, n);
        }
    }

    #[test]
    fn mixed_bulk_contacts_keep_the_scalar_history_and_selection_rules() {
        let k = PairKernel3D::new(50., 0.1, 1., 10.).unwrap();
        let old = k.weighted(9., 1.2).unwrap();
        let imported =
            Encounter::transferred(&Kernel::Bulk(k), old.distance, old.probability, old.weight)
                .unwrap();
        assert!(k.can_reuse(&old));
        assert!(!k.can_reuse(&imported));
        let mut input = Vec::new();
        let mut expected = Vec::new();
        for i in 0..19 {
            let r = 1. + i as f64 * 0.5;
            let history = match i % 3 {
                0 => BulkHistory::First,
                1 => BulkHistory::Continuing(&old),
                _ => BulkHistory::Catalyst(&imported),
            };
            expected.push(k.encounter(r, history.prior().copied()).unwrap().unwrap());
            input.push((k, r, history, i));
        }
        let mut results = Vec::new();
        PairKernel3D::reweight_contacts(input, |index, event| {
            assert_eq!(results.len(), index);
            results.push(event);
        })
        .unwrap();
        assert_eq!(results, expected);
        for (r, e) in results.iter().zip(expected) {
            assert_eq!(r.gap_erfc.map(f64::to_bits), e.gap_erfc.map(f64::to_bits));
        }
    }

    #[test]
    fn local_bulk_history_matches_recomputation_and_rechecks_transfers() {
        let k = PairKernel3D::new(1., 0.1, 2., 10.).unwrap();
        let other = PairKernel3D::new(1.01, 0.1, 2., 10.).unwrap();
        let kernel = Kernel::Bulk(k);
        for distance in [2., 2.125, 3., 4.] {
            let event = k.weighted(distance, 1.).unwrap();
            let transferred = Encounter::transferred(&kernel, distance, 0.5, 1.).unwrap();
            assert_ne!(event, transferred);
            assert_eq!(kernel.previous(event).unwrap(), event);
            assert_eq!(kernel.previous(transferred).unwrap(), event);
            assert_eq!(
                Kernel::Bulk(other).previous(event).unwrap(),
                other.weighted(distance, 1.).unwrap()
            );
            let prior = Encounter::transferred(&kernel, distance, event.probability, 1.).unwrap();
            assert_eq!(event, prior);
            assert_eq!(
                k.encounter(2.5, Some(event)).unwrap(),
                k.encounter(2.5, Some(prior)).unwrap()
            );
        }
    }

    #[test]
    fn catalyst_gap_reuse_tracks_length_and_radius_independently_of_rate() {
        let k = PairKernel3D::new(1., 0.1, 2., 10.).unwrap();
        let event = k.weighted(2.45, 1.17).unwrap();
        let replay = Encounter::transferred(
            &Kernel::Bulk(k),
            event.distance,
            event.probability,
            event.weight,
        )
        .unwrap();
        for (diffusion, radius, rate) in
            [(1., 2., 10.), (1., 2., 1.), (1.25, 2., 1.), (1., 2.25, 1.)]
        {
            let current = PairKernel3D::new(diffusion, 0.1, radius, rate).unwrap();
            let expected = event.weight
                * current
                    .density_ratio(event.distance, 2.6, event.survival())
                    .unwrap();
            for previous in [event, replay] {
                assert_eq!(
                    current.updated_weight(previous, 2.6).unwrap().to_bits(),
                    expected.to_bits()
                );
            }
        }
    }

    #[test]
    fn saturated_bulk_threshold_only_applies_to_a_live_selection() {
        let k = PairKernel3D::new(1.331 + 2. * 0.778 / 3., 0.1, 2., 800.).unwrap();
        let old = k.weighted(2.4064894453997416, 2.150018749512693).unwrap();
        let r = 2.4736465969348123;
        assert!(k.encounter(r, Some(old)).is_err());
        let current = Kernel::Bulk(k)
            .selection_encounter(r, Some(old))
            .unwrap()
            .unwrap();
        assert_eq!(current.probability(), 1.);
        assert!((current.weight() - 4.498082280643518).abs() < 1e-11);
        assert!(k.weighted(r, current.weight()).is_err());
        assert!(Kernel::Bulk(k).previous(current).is_err());
        assert!(k.evaluate(r, f64::INFINITY, true).is_err());
        assert!(k.evaluate(r, -1., true).is_err());
    }
}
