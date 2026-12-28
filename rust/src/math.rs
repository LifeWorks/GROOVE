//! MT19937 with the seed convention and uniform scaling of gsl_rng_mt19937.
use crate::input::Vec3;
pub(crate) const WORDS: usize = 624;
#[derive(Clone)]
pub(crate) struct Rng {
    pub words: [u32; WORDS],
    pub next: usize,
}
impl Rng {
    pub fn new(seed: u32) -> Self {
        let mut words = [0; WORDS];
        words[0] = if seed == 0 { 4357 } else { seed };
        for i in 1..WORDS {
            let x = words[i - 1];
            words[i] = 1812433253u32
                .wrapping_mul(x ^ (x >> 30))
                .wrapping_add(i as u32);
        }
        Self { words, next: WORDS }
    }
    fn refill(&mut self) {
        if self.next == WORDS {
            self.twist();
            self.next = 0;
        }
    }
    // The second part of the recurrence reads words already produced by
    // this twist. Split at the wrap so both loops use fixed displacements.
    #[inline(never)]
    fn twist(&mut self) {
        const WRAP: usize = WORDS - 397;
        let mix = |a: u32, b: u32| {
            let y = (a & 0x80000000) | (b & 0x7fffffff);
            (y >> 1) ^ ((y & 1) * 0x9908b0df)
        };
        let w = &mut self.words;
        for i in 0..WRAP {
            w[i] = w[i + 397] ^ mix(w[i], w[i + 1]);
        }
        for i in WRAP..WORDS - 1 {
            w[i] = w[i - WRAP] ^ mix(w[i], w[i + 1]);
        }
        w[WORDS - 1] = w[396] ^ mix(w[WORDS - 1], w[0]);
    }
    pub(crate) fn skip_uniforms(&mut self, mut count: usize) {
        while count > 0 {
            self.refill();
            let n = count.min(WORDS - self.next);
            self.next += n;
            count -= n;
        }
    }
    fn word(&mut self) -> u32 {
        self.refill();
        let y = self.words[self.next];
        self.next += 1;
        Self::temper(y)
    }
    fn temper(mut y: u32) -> u32 {
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c5680;
        y ^= (y << 15) & 0xefc60000;
        y ^ (y >> 18)
    }
    pub fn uniform(&mut self) -> f64 {
        f64::from(self.word()) / 4294967296.
    }
    pub(crate) fn uniforms(&mut self) -> [f64; 2] {
        if self.next >= WORDS - 1 {
            return [self.uniform(), self.uniform()];
        }
        let i = self.next;
        self.next += 2;
        [self.words[i], self.words[i + 1]].map(|y| f64::from(Self::temper(y)) / 4294967296.)
    }
    // Like GaussV in src/math/rand_gsl.cpp, discard the other polar variate.
    pub(crate) fn polar_candidate(&mut self) -> Option<(f64, f64)> {
        let [x, y] = self.uniforms().map(|u| 2. * u - 1.);
        let r = x * x + y * y;
        (r > 0. && r < 1.).then_some((x, r))
    }
    // A freely translating and rotating monomer needs exactly six
    // accepted pairs. Each rejection overwrites the same position and
    // the cursor stops immediately after the sixth success.
    pub(crate) fn pose_draws(&mut self) -> [(f64, f64); 6] {
        let mut terms = [(0., 0.); 6];
        let mut n = 0;
        // Even with no rejections the first twelve words will be consumed.
        // Convert them together when they belong to a single generator block.
        if let Some(words) = self.words[self.next..].first_chunk::<12>() {
            self.next += 12;
            let draws = words.map(|word| {
                // (w - 2^31) / 2^31 is exactly 2 * (w / 2^32) - 1.
                let centered = (Self::temper(word) ^ (1 << 31)) as i32;
                f64::from(centered) / 2147483648.
            });
            for &[x, y] in draws.as_chunks::<2>().0 {
                let r = x * x + y * y;
                terms[n] = (x, r);
                n += usize::from((r > 0.) & (r < 1.));
            }
        }
        while n < terms.len() {
            let [x, y] = self.uniforms().map(|u| 2. * u - 1.);
            let r = x * x + y * y;
            terms[n] = (x, r);
            n += usize::from((r > 0.) & (r < 1.));
        }
        terms
    }

    fn polar(&mut self) -> (f64, f64) {
        loop {
            if let Some(pair) = self.polar_candidate() {
                return pair;
            }
        }
    }
    fn gaussian(&mut self) -> f64 {
        Self::normal(self.polar())
    }
    pub(crate) fn normal((x, r): (f64, f64)) -> f64 {
        x * (-2. * r.ln() / r).sqrt()
    }
    // Remote poses share the stream cursor, but only the owner needs
    // the logarithm, square root and diffusion scaling.
    pub(crate) fn skip_motion(&mut self, d: Vec3, dr: Vec3) {
        for axis in d.into_iter().chain(dr) {
            if axis != 0. {
                self.polar();
            }
        }
    }
    // sweep_separation_complex_rot_box draws all three rotation
    // components even for points with zero angular diffusion.
    pub fn discard_retry_axes(&mut self, planar: bool) {
        // A membrane retry also samples its immobile z axis.
        for _ in 0..(3 + usize::from(planar)) {
            self.gaussian();
        }
    }

    pub(crate) fn discard_fiber_retry_axes(&mut self) {
        for _ in 0..5 {
            self.polar();
        }
    }

    // Cluster retries use a Gaussian even on each frozen axis.
    pub(crate) fn cluster_displacement(&mut self, d: Vec3, dt: f64) -> Vec3 {
        d.map(|x| (2. * dt * x).sqrt() * self.gaussian())
    }
    pub fn displacement(&mut self, d: Vec3, dt: f64) -> Vec3 {
        Self::scale_normals(d, dt, || self.gaussian())
    }
    pub(crate) fn scale_normals(d: Vec3, dt: f64, mut next: impl FnMut() -> f64) -> Vec3 {
        d.map(|x| {
            if x == 0. {
                0.
            } else {
                (2. * dt * x).sqrt() * next()
            }
        })
    }
    /// Uniform on the unit three-sphere. Antipodal unit quaternions
    /// describe the same rotation. Draw in the 1.4 order and store w first.
    pub(crate) fn uniform_rotation(&mut self) -> [f64; 4] {
        let u = self.uniform();
        let (sa, ca) = (std::f64::consts::TAU * self.uniform()).sin_cos();
        let (sb, cb) = (std::f64::consts::TAU * self.uniform()).sin_cos();
        let r = (1. - u).sqrt();
        let s = u.sqrt();
        [s * cb, r * sa, r * ca, s * sb]
    }

    /// Historical 0.1.0 stream. Selected only for older inputs.
    pub fn orientation(&mut self) -> [f64; 4] {
        loop {
            let q: [f64; 4] = std::array::from_fn(|_| 2. * self.uniform() - 1.);
            let len = q.iter().map(|x| x * x).sum::<f64>().sqrt();
            if len > 0. {
                return q.map(|x| x / len);
            }
        }
    }
    // The sum of independent Poisson variates is Poisson. Split large
    // means to keep the initial probability representable.
    pub fn poisson(&mut self, mean: f64) -> usize {
        Self::poisson_with(mean, || self.uniform())
    }
    pub(crate) fn poisson_with(mut mean: f64, mut uniform: impl FnMut() -> f64) -> usize {
        if mean == 0. {
            // The serial zero-order source always draws its CDF variate.
            uniform();
            return 0;
        }
        let mut total = 0;
        while mean > 0. {
            let lambda = mean.min(32.);
            mean -= lambda;
            let mut p = (-lambda).exp();
            let mut u = uniform();
            let mut k = 0;
            while u > p && p > 0. {
                u -= p;
                k += 1;
                p *= lambda / k as f64;
            }
            total += k;
        }
        total
    }
    // Binomial triangle-parallelogram-exponential rejection sampler (BTPE).
    // The caller reflects p into (0, 1/2] and uses inversion below mean 14.
    fn binomial_btpe(&mut self, n: usize, p: f64) -> usize {
        let q = 1. - p;
        let mean = n as f64 * p;
        let peak = mean + p;
        let mode = peak.floor() as usize;
        let center = mode as f64 + 0.5;
        let half = (2.195 * (mean * q).sqrt() - 4.6 * q).floor() + 0.5;
        let left = center - half;
        let right = center + half;
        let height = 0.134 + 20.5 / (15.3 + mode as f64);
        let tail = |x: f64| x * (1. + 0.5 * x);
        let kl = tail((peak - left) / (peak - left * p));
        let kr = tail((right - peak) / (right * q));
        let rectangle = half * (1. + 2. * height);
        let left_area = rectangle + height / kl;
        let total = left_area + height / kr;
        loop {
            let u = self.uniform() * total;
            let mut v = self.uniform();
            if u <= half {
                return (center + u - half * v) as usize;
            }
            let x = if u <= rectangle {
                let x = left + (u - half) / height;
                v = v * height + 1. - (center - x).abs() / half;
                if v <= 0. || v > 1. {
                    continue;
                }
                x
            } else if u <= left_area {
                let x = left + v.ln() / kl;
                v *= (u - rectangle) * kl;
                x
            } else {
                let x = right - v.ln() / kr;
                v *= (u - left_area) * kr;
                x
            };
            if x < 0. || x.floor() > n as f64 {
                continue;
            }
            let k = x as usize;
            // Exact successive mass ratios, avoiding factorials and direct
            // evaluation of tiny total probabilities. Stop once rejected.
            let mut ratio = 1.;
            let odds = p / q;
            if k > mode {
                for i in mode + 1..=k {
                    ratio *= (n - i + 1) as f64 * odds / i as f64;
                    if ratio < v {
                        break;
                    }
                }
            } else {
                for i in (k + 1..=mode).rev() {
                    ratio *= i as f64 / ((n - i + 1) as f64 * odds);
                    if ratio < v {
                        break;
                    }
                }
            }
            if v <= ratio {
                return k;
            }
        }
    }
    pub fn binomial(&mut self, n: usize, p: f64) -> usize {
        // GSL samples even at the probability endpoints for a nonempty
        // population. Keep this in one place for all reaction engines.
        if n == 0 {
            return 0;
        }
        if p > 0.5 {
            return n - self.binomial(n, 1. - p);
        }
        if n as f64 * p >= 14. {
            return self.binomial_btpe(n, p);
        }
        let mut mass = (1. - p).powf(n as f64);
        let mut u = self.uniform();
        for k in 0..n {
            if u < mass {
                return k;
            }
            u -= mass;
            mass *= ((n - k) as f64 / (k + 1) as f64) * (p / (1. - p));
        }
        n
    }
}

pub(crate) fn rotate([w, x, y, z]: [f64; 4], v: Vec3) -> Vec3 {
    let cross = |[a, b, c]: Vec3| [y * c - z * b, z * a - x * c, x * b - y * a];
    let t = cross(v).map(|u| 2. * u);
    let r = cross(t);
    std::array::from_fn(|i| v[i] + w * t[i] + r[i])
}

/// Rz Ry Rx, matching create_euler_rotation_matrix.
pub(crate) fn euler([x, y, z]: Vec3) -> [f64; 4] {
    let (sx, cx) = (x * 0.5).sin_cos();
    let (sy, cy) = (y * 0.5).sin_cos();
    let (sz, cz) = (z * 0.5).sin_cos();
    [
        cx * cy * cz + sx * sy * sz,
        sx * cy * cz - cx * sy * sz,
        cx * sy * cz + sx * cy * sz,
        cx * cy * sz - sx * sy * cz,
    ]
}
pub(crate) fn reflect(x: f64, lo: f64, hi: f64) -> f64 {
    if x >= lo && x <= hi {
        return x;
    }
    if lo == hi {
        return lo;
    }
    let width = hi - lo;
    let r = (x - lo).rem_euclid(2. * width);
    if r <= width {
        lo + r
    } else {
        hi - (r - width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uniform_rotation_moments_and_cursor() {
        let mut rng = Rng::new(123);
        let mut cursor = rng.clone();
        let mut q4 = [0.; 4];
        let mut diag = [[0.; 3]; 3];
        const N: usize = 65_536;
        for _ in 0..N {
            let q = rng.uniform_rotation();
            let v = rotate(q, [1., 0., 0.]);
            assert!((q.iter().map(|x| x * x).sum::<f64>() - 1.).abs() < 9e-16);
            assert!((v.iter().map(|x| x * x).sum::<f64>() - 1.).abs() < 4e-15);
            for (m, x) in q4.iter_mut().zip(q) {
                *m += x.powi(4);
            }
            for (moments, x) in diag.iter_mut().zip(v) {
                moments[0] += x;
                moments[1] += x * x;
                moments[2] += x.powi(4);
            }
        }
        cursor.skip_uniforms(3 * N);
        assert_eq!(cursor.uniform(), rng.uniform());
        // Uniform S^3 component E[q^4]=1/8. Each projection on S^2
        // is uniform in [-1,1]. Use bounds of at least six standard errors.
        for sum in q4 {
            assert!((sum / N as f64 - 0.125).abs() < 0.005);
        }
        for [m, v, k] in diag {
            assert!((m / N as f64).abs() < 0.014);
            assert!((v / N as f64 - 1. / 3.).abs() < 0.008);
            assert!((k / N as f64 - 0.2).abs() < 0.007);
        }
        println!(
            "orientation draws={N}, component fourth moments={:?}, axis moments={:?}",
            q4.map(|s| s / N as f64),
            diag.map(|row| row.map(|s| s / N as f64))
        );
    }

    #[test]
    fn remote_draws_preserve_cursor_and_twists() {
        let mut serial = Rng::new(948);
        let mut remote = serial.clone();
        for n in [0, 1, 623, 624, 625, 5000] {
            remote.skip_uniforms(n);
            for _ in 0..n {
                serial.uniform();
            }
            for i in 0..512 {
                let d = [1., 0., (i % 3) as f64];
                let dr = [0., 0., (i % 2) as f64];
                serial.displacement(d, 2.);
                serial.displacement(dr, 2.);
                remote.skip_motion(d, dr);
            }
            assert_eq!(serial.next, remote.next);
            assert_eq!(serial.words, remote.words);
        }
    }
    #[test]
    fn free_pose_draws_match_each_serial_rejection_and_stop_position() {
        let mut scalar = Rng::new(518);
        scalar.skip_uniforms(WORDS - 3);
        let mut fast = scalar.clone();
        for _ in 0..512 {
            for (x, r) in fast.pose_draws() {
                let (a, b) = scalar.polar();
                assert_eq!([x.to_bits(), r.to_bits()], [a.to_bits(), b.to_bits()]);
            }
            assert_eq!(scalar.next, fast.next);
            assert_eq!(scalar.words, fast.words);
        }
    }

    #[test]
    fn paired_draws_match_the_original_stream_and_checkpoint_state() {
        let mut rng = Rng::new(5489);
        let mut words = rng.words;
        let mut next = WORDS;
        for turn in 0..2 * WORDS {
            let mut draw = || {
                if next == WORDS {
                    for i in 0..WORDS {
                        let y = (words[i] & 0x80000000) | (words[(i + 1) % WORDS] & 0x7fffffff);
                        words[i] = words[(i + 397) % WORDS] ^ (y >> 1) ^ ((y & 1) * 0x9908b0df);
                    }
                    next = 0;
                }
                let v = f64::from(Rng::temper(words[next])) / 4294967296.;
                next += 1;
                v
            };
            if turn % WORDS == 100 {
                assert_eq!(rng.uniform(), draw());
            }
            assert_eq!(rng.uniforms(), [draw(), draw()]);
            assert_eq!(rng.next, next);
            assert_eq!(rng.words, words);
        }
    }

    #[test]
    fn mt_reference() {
        let mut r = Rng::new(5489);
        assert_eq!(
            [r.word(), r.word(), r.word()],
            [3499211612, 581869302, 3890346734]
        );
        for _ in 3..9999 {
            r.word();
        }
        assert_eq!(r.word(), 4123659995);
        assert_eq!(Rng::new(0).word(), Rng::new(4357).word());
    }
    #[test]
    fn binomial_endpoint_draws() {
        let mut a = Rng::new(123);
        let mut b = Rng::new(123);
        assert_eq!(a.binomial(0, 0.5), 0);
        assert_eq!(a.word(), b.word());
        for (p, expected) in [(0., 0), (1., 9)] {
            assert_eq!(a.binomial(9, p), expected);
            b.uniform();
            assert_eq!(a.word(), b.word());
        }
    }

    #[test]
    fn seeded_gsl_binomial() {
        let reference = include_str!("../tests/fixtures/population/binomial.txt");
        assert_eq!(reference.lines().count(), 11);
        for row in reference.lines() {
            let mut fields = row.split_whitespace();
            let n = fields.next().unwrap().parse().unwrap();
            let p = fields.next().unwrap().parse().unwrap();
            let mut rng = Rng::new(123);
            for i in 0..64 {
                let expected = fields.next().unwrap().parse::<usize>().unwrap();
                assert_eq!(rng.binomial(n, p), expected, "n={n} p={p} draw={i}");
            }
            assert_eq!(rng.word(), fields.next().unwrap().parse::<u32>().unwrap());
            assert!(fields.next().is_none());
        }
    }
    #[test]
    fn walls() {
        for (x, y) in [(2., 0.), (-2., 0.), (13., 1.), (-14.5, 0.5), (1., 1.)] {
            assert_eq!(reflect(x, -1., 1.), y)
        }
        assert_eq!(reflect(10., 3., 3.), 3.);
    }
    #[test]
    fn rotations() {
        let v = rotate(euler([0., 0., std::f64::consts::FRAC_PI_2]), [1., 0., 0.]);
        assert!(v[0].abs() < 1e-14 && (v[1] - 1.).abs() < 1e-14);
        let q = euler([1., 2., 3.]);
        let [w, x, y, z] = q;
        let a = [4., -1., 3.];
        let b = rotate([w, -x, -y, -z], rotate(q, a));
        for i in 0..3 {
            assert!((a[i] - b[i]).abs() < 1e-13)
        }
    }
    #[test]
    fn frozen_and_msd() {
        let mut r = Rng::new(12);
        assert_eq!(r.displacement([0.; 3], 1.), [0.; 3]);
        assert_eq!(r.next, WORDS);
        let msd = (0..4096)
            .map(|_| {
                r.displacement([2.; 3], 0.5)
                    .iter()
                    .map(|x| x * x)
                    .sum::<f64>()
            })
            .sum::<f64>()
            / 4096.;
        assert!((msd - 6.).abs() < 0.4, "{msd}");
    }
    #[test]
    fn distributions() {
        let mut r = Rng::new(123);
        assert_eq!(r.poisson(0.), 0);
        assert_eq!(r.binomial(15, 1.), 15);
        for mean in [3., 70.] {
            let avg = (0..4096).map(|_| r.poisson(mean)).sum::<usize>() as f64 / 4096.;
            assert!((avg - mean).abs() < 6. * (mean / 4096.).sqrt())
        }
        for p in [0.05, 0.5, 0.95] {
            let avg = (0..2048).map(|_| r.binomial(40, p)).sum::<usize>() as f64 / 2048.;
            assert!((avg - 40. * p).abs() < 6. * (40. * p * (1. - p) / 2048.).sqrt())
        }
    }
}
