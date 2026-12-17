use nerdss_rs::PairKernel3D;

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-14 + 5e-11 * expected.abs(),
        "{actual:.17e} vs {expected:.17e}"
    );
}

#[test]
fn cpp_kernels() {
    let mut count = 0;
    for row in include_str!("fixtures/pair/cpp-kernels.txt").lines() {
        let [d, dt, s, k, r0, r, p, ratio]: [f64; 8] = row
            .split_whitespace()
            .map(|t| t.parse().unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let kernel = PairKernel3D::new(d, dt, s, k).unwrap();
        close(kernel.association(r0).unwrap(), p);
        let v = kernel.density_ratio(r0, r, 1. - p).unwrap();
        if k == 2000. && r == 0.5 && r0 < 0.50001 {
            // At contact the C++ irreversible density loses digits in
            // subtraction. Check against the independent asymptotic series.
            assert!((v - ratio).abs() <= 6e-11 * ratio);
            let reference = if r0 == 0.5 {
                0.005_521_509_859_870_802
            } else {
                0.005521511779004325
            };
            assert!((v - reference).abs() < 2e-17);
        } else {
            close(v, ratio);
        }
        count += 1;
    }
    assert_eq!(count, 224);
}

#[test]
fn near_contact_survival_preserves_the_next_weight() {
    // Independent decimal evaluation in serial_growth_precision.py.
    // Seed 123, step 80 followed by exact contact and two offsets.
    for (d, r0, r, expected) in [
        (
            28.89214479840963,
            1.0000000004693719,
            10.804551121813454,
            1.120_264_702_131_077,
        ),
        (25., 1., 8., 1.0195297160063366),
        (25., 1.0005, 8., 1.0195328651761368),
        (25., 1.0008, 8., 1.0195347540157205),
    ] {
        let k = PairKernel3D::new(d, 0.5, 1., 1e7).unwrap();
        let previous = k.encounter(r0, None).unwrap().unwrap();
        let next = k.encounter(r, Some(previous)).unwrap().unwrap();
        assert!((next.weight() - expected).abs() < 3e-15);
    }
}

#[test]
fn independent_quadrature() {
    // Integrate the difference in a single pass without erfc or erfcx.
    // D=1, k=4π, sigma=1 imply b=length=2 sqrt(dt).
    for b in [1e-10, 0.0005, 0.35, 1., 5.] {
        let kernel = PairKernel3D::new(1., b * b / 4., 1., 4. * std::f64::consts::PI).unwrap();
        for gap in [0., 0.7, 1., 2.5, 5.] {
            let r = 1. + gap * b;
            let x = (r - 1.) / b;
            let f = |t: f64| (-t * t - 2. * x * t).exp() * -(-2. * b * t).exp_m1();
            let h = 10. / 8192.;
            let mut sum = 0.;
            for i in 0..4096 {
                let t = 2. * i as f64 * h;
                sum += f(t) + 4. * f(t + h) + f(t + 2. * h);
            }
            let expected =
                std::f64::consts::FRAC_2_SQRT_PI * sum * h / 3. * (-x * x).exp() / (2. * r);
            let actual = kernel.association(r).unwrap();
            assert!(
                (actual / expected - 1.).abs() < 1e-8,
                "{b} {x} {actual} {expected}"
            );
        }
    }
}

#[test]
fn limits_scaling_and_monotonicity() {
    let k = PairKernel3D::new(40., 0.1, 2., 988.19).unwrap();
    let large = PairKernel3D::new(4000., 0.1, 20., 988190.).unwrap();
    let mut last = 1.;
    for i in 0..300 {
        let r = 2. + 0.5 * i as f64;
        let p = k.association(r).unwrap();
        assert!(p <= last);
        close(p, large.association(r * 10.).unwrap());
        last = p;
    }
    assert_eq!(last, 0.);
    assert_eq!(k.density_ratio(2., 1000., 0.01).unwrap(), 1.);
    // Absolute density tolerance matters even if the formal ratio is far from one.
    let dilute = PairKernel3D::new(4e9, 0.1, 2e4, 988.19e12).unwrap();
    assert_eq!(dilute.density_ratio(2e4, 2e4, 0.01).unwrap(), 1.);
    let tiny = PairKernel3D::new(1., 1e-28, 1., 4. * std::f64::consts::PI).unwrap();
    assert!(
        (tiny.association(1.).unwrap() / 1e-14 - std::f64::consts::FRAC_2_SQRT_PI).abs() < 5e-14
    );
}

#[test]
fn surviving_encounters_and_reentry() {
    let k = PairKernel3D::new(40., 0.1, 2., 988.19).unwrap();
    let first = k.encounter(1.9, None).unwrap().unwrap();
    assert_eq!(first.distance(), 2.);
    assert_eq!(first.weight(), 1.);
    let next = k.encounter(3., Some(first)).unwrap().unwrap();
    close(next.weight(), 0.6953754769291892);
    close(
        next.probability(),
        k.association(3.).unwrap() * next.weight(),
    );
    let gone = k.encounter(k.cutoff(), Some(next)).unwrap();
    assert!(gone.is_none());
    assert_eq!(k.encounter(2., gone).unwrap(), Some(first));
    let other = PairKernel3D::new(40., 0.2, 2., 988.19).unwrap();
    assert!(other.encounter(3., Some(next)).is_err());
    assert!(PairKernel3D::new(1., 1., 1., 0.)
        .unwrap()
        .encounter(1., None)
        .unwrap()
        .is_none());
}

#[test]
fn invalid_domains() {
    let k = PairKernel3D::new(1., 1., 1., 1.).unwrap();
    for x in [-1., 0., f64::NAN, f64::INFINITY] {
        assert!(PairKernel3D::new(x, 1., 1., 1.).is_err());
        assert!(PairKernel3D::new(1., x, 1., 1.).is_err());
        assert!(PairKernel3D::new(1., 1., x, 1.).is_err());
        assert!(k.association(x).is_err());
        assert!(k.density_ratio(1., 1., x).is_err());
        if x != 0. {
            assert!(PairKernel3D::new(1., 1., 1., x).is_err());
            assert!(k.encounter(x, None).is_err());
        }
    }
    assert!(k.density_ratio(1., 1., 1.01).is_err());
    assert!(PairKernel3D::new(1., f64::MIN_POSITIVE, 1., 1.).is_err());
}
