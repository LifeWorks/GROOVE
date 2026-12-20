#[allow(dead_code)]
mod common;

use common::Temp;
use nerdss_rs::{Model, PairKernel1D, Simulation};
use std::{fs, path::Path};

#[test]
fn fiber_invalid_geometry_and_exchange_are_rejected() {
    let dir = Temp::new();
    let root = Path::new("tests/fixtures/fiber");
    for name in ["area.inp", "A.mol", "R.mol", "contact.txt"] {
        fs::copy(root.join(name), dir.0.join(name)).unwrap();
    }
    let inp = dir.0.join("area.inp");
    let model = Model::load(&inp).unwrap();
    let xyz = dir.0.join("contact.txt");
    let sim = Simulation::with_coordinates(&model, 123, &xyz).unwrap();
    let out = dir.0.join("serial");
    assert!(sim.clone().run_to_with_cpp(1, &out).is_err());
    assert!(!out.exists());
    dir.replace("contact.txt", "   1.000   0.000", "   1.000   1.000");
    assert!(Simulation::with_coordinates(&model, 123, &xyz).is_err());
    let text = fs::read_to_string(&inp).unwrap();
    for (from, to) in [
        ("A : 1", "A : 2"),
        ("1.25", "0"),
        ("sigma = 2.0", "sigma = 0"),
    ] {
        fs::write(&inp, text.replace(from, to)).unwrap();
        assert!(Model::load(&inp).is_err(), "{from} -> {to}");
    }
    fs::write(&inp, text).unwrap();
    let a = fs::read_to_string(root.join("A.mol")).unwrap();
    for (from, to) in [
        ("true", "false"),
        ("[20.0,0.0", "[20.0,1.0"),
        ("Dr      = [0.0", "Dr      = [1.0"),
    ] {
        fs::write(dir.0.join("A.mol"), a.replace(from, to)).unwrap();
        assert!(Model::load(&inp).is_err(), "{from} -> {to}");
    }
}

#[test]
fn fiber_kernel_limits() {
    for bad in [f64::NAN, -1., f64::INFINITY] {
        assert!(PairKernel1D::new(bad, 1., 0., 1.).is_err());
        assert!(PairKernel1D::new(1., bad, 0., 1.).is_err());
        assert!(PairKernel1D::new(1., 1., bad, 1.).is_err());
        assert!(PairKernel1D::new(1., 1., 0., bad).is_err());
    }
    let fixed = PairKernel1D::new(0., 1., 1., 1.).unwrap();
    assert_eq!(fixed.association(1.).unwrap(), 1.);
    assert_eq!(fixed.association(1.001).unwrap(), 0.);
    let k = PairKernel1D::new(1., 1., 1., 1.).unwrap();
    let old = k.encounter(k.cutoff(), None).unwrap().unwrap();
    assert_eq!(k.encounter(1., Some(old)).unwrap().unwrap().weight(), 1.);
    assert!(k.encounter(k.cutoff() + 1e-9, None).unwrap().is_none());
    assert!(k.density_ratio(1., 1., 0.).is_err());
    assert!(k.density_ratio(0., 1., 1.).is_err());
    assert!(k.encounter(-1., None).is_err());
    assert!(PairKernel1D::new(1., 1., 1., 0.)
        .unwrap()
        .encounter(1., None)
        .unwrap()
        .is_none());
    let large = PairKernel1D::new(1., 1., 0., 1e10).unwrap();
    let r = large.density_ratio(0., 0., 1.).unwrap();
    assert!((r / 5e-21 - 1.).abs() < 1e-12);
    let slow = PairKernel1D::new(1., 1., 0., 1e-20).unwrap();
    assert!(slow.association(0.).unwrap() > 0.);
}
