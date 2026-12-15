use nerdss_rs::{PairKernel3D, SurfaceKernel3D};
use std::f64::consts::PI;

#[test]
fn production_integrals_release_and_both_compartment_directions() {
    let mut worst = [0_f64; 2];
    let mut rows = 0;
    for row in include_str!("fixtures/surface.txt").lines() {
        let [d, k, z, area, release, enter, exit]: [f64; 7] = row
            .split_whitespace()
            .map(|v| v.parse().unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let kernel = SurfaceKernel3D::new(d, 0.2, 1., k).unwrap();
        let values = [
            (kernel.capture_area(z).unwrap(), area),
            (
                kernel
                    .dissociation(if k == 0. { 0. } else { 2090. })
                    .unwrap(),
                release,
            ),
            (kernel.compartment(10. + z, 10., 0.0125).unwrap(), enter),
            (
                kernel.compartment(10. - z.max(1.), 10., 0.0125).unwrap(),
                exit,
            ),
        ];
        let i = usize::from(k == 1e6);
        for (got, expected) in values {
            let diff = (got - expected).abs();
            worst[i] = worst[i].max(diff);
            assert!(
                diff < [1e-10, 1e-9][i],
                "{row} expected {expected} got {got}"
            );
        }
        rows += 1;
    }
    assert_eq!(rows, 72);
    eprintln!("worst surface differences {worst:?}");
}

#[test]
fn area_agrees_with_radial_quadrature() {
    for (d, dt, sigma, rate) in [
        (0.5, 1e-7, 1., 0.1),
        (12., 0.2, 1., 174.),
        (1., 1., 0.5, 1e6),
    ] {
        let kernel = SurfaceKernel3D::new(d, dt, sigma, rate).unwrap();
        let pair = PairKernel3D::new(d, dt, sigma, 2. * rate).unwrap();
        for x in [0., 0.5, 2.] {
            let dz = 2. * (d * dt).sqrt();
            let z = sigma + x * dz;
            let h = dz * 8. / 1024.;
            let f = |i| {
                let r = z + i as f64 * h;
                2. * PI * r * pair.association(r).unwrap()
            };
            let sum = (1..1024)
                .map(|i| if i % 2 == 1 { 4. * f(i) } else { 2. * f(i) })
                .sum::<f64>();
            let integral = h * (f(0) + sum + f(1024)) / 3.;
            let area = kernel.capture_area(z).unwrap();
            assert!(
                (area - integral).abs() < integral * 2e-7,
                "{area} vs {integral}"
            );
        }
    }
}

#[test]
fn limits_and_invalid_scales() {
    let k = SurfaceKernel3D::new(12., 0.2, 1., 173.59).unwrap();
    let offset = k.reflection_offset();
    assert!(offset > 0. && offset < 1.);
    assert_eq!(k.capture_area(0.), k.capture_area(1.));
    assert_eq!(k.planar(1., 0.).unwrap(), 0.);
    assert_eq!(k.dissociation(0.).unwrap(), 0.);
    assert_eq!(k.capture_area(1e6).unwrap(), 0.);
    let center = k.compartment(0., 10., 0.01).unwrap();
    assert!((center - k.compartment(1e-6, 10., 0.01).unwrap()).abs() < 1e-12);
    let plane = k.planar(2., 0.01).unwrap();
    for r in [1e9 - 2., 1e9 + 2.] {
        assert!((plane - k.compartment(r, 1e9, 0.01).unwrap()).abs() < 1e-9);
    }
    assert!(k.planar(1., 1e6).is_err());
    assert!(k.compartment(2., 0.2, 0.1).is_err());
    for bad in [f64::INFINITY, f64::NAN, -1.] {
        assert!(SurfaceKernel3D::new(1., 1., 1., bad).is_err());
        assert!(k.capture_area(bad).is_err());
        assert!(k.planar(1., bad).is_err());
        assert!(k.dissociation(bad).is_err());
    }
}
