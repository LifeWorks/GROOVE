//! Independent multisite state changes use template order.
#[allow(dead_code)]
mod common;
use common::Temp;
use nerdss_rs::{Model, Simulation};
use std::{fs, path::Path};

const DIR: &str = "tests/fixtures/site_switch";

#[test]
fn first_success_uses_site_order_and_retains_serial_ids() {
    let tmp = Temp::new();
    let model = Model::load(Path::new(DIR).join("order.inp")).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    sim.run_to_with_cpp(1, tmp.0.join("first")).unwrap();
    let mut imported = Simulation::import_cpp_with_rng(
        &model,
        tmp.0.join("first/restart.dat"),
        tmp.0.join("first/rng_state"),
    )
    .unwrap();
    let counts = fs::read_to_string(tmp.0.join("first/copy_numbers_time.dat")).unwrap();
    assert!(counts.ends_with(",0,1,1,0\n"), "{counts}");
    sim.run_to_with_cpp(10, tmp.0.join("direct")).unwrap();
    imported
        .run_to_with_cpp(10, tmp.0.join("imported"))
        .unwrap();
    for name in ["copy_numbers_time.dat", "rng_state", "trajectory.xyz"] {
        assert_eq!(
            fs::read(tmp.0.join("direct").join(name)).unwrap(),
            fs::read(tmp.0.join("imported").join(name)).unwrap(),
            "{name}"
        );
    }
    // Absolute site coordinates in a serial file are converted back to
    // COM-relative offsets. Measure the error before printed rounding.
    let particle = |s: &str| {
        s.lines()
            .last()
            .unwrap()
            .split_whitespace()
            .map(|v| v.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
    };
    let (a, b) = (particle(&sim.snapshot()), particle(&imported.snapshot()));
    assert_eq!(a.len(), 13);
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(b) {
        assert!((x - y).abs() < 1e-12);
    }
}

#[test]
fn conditions_filter_without_a_draw_and_survive_native_restart() {
    let tmp = Temp::new();
    let base = Path::new(DIR);
    let model = Model::load(base.join("conditional.inp")).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    assert!(sim.run_to_with_cpp(1, tmp.0.join("unsupported")).is_err());
    sim.run_to(1, tmp.0.join("first")).unwrap();
    let mut resumed = Simulation::restore(&model, tmp.0.join("first/restart.rsdat")).unwrap();
    resumed.run_to(3, tmp.0.join("last")).unwrap();
    sim.run_to(3, tmp.0.join("direct")).unwrap();
    assert_eq!(resumed.snapshot(), sim.snapshot());
    let counts = fs::read_to_string(tmp.0.join("last/copy_numbers_time.dat")).unwrap();
    assert!(counts.lines().nth(1).unwrap().ends_with(",0,1,1,0"));
    assert!(counts.lines().nth(2).unwrap().ends_with(",0,1,0,1"));
}

#[test]
fn require_one_changed_site_and_disjoint_conditions() {
    let tmp = Temp::new();
    let base = Path::new(DIR);
    fs::copy(base.join("A.mol"), tmp.0.join("A.mol")).unwrap();
    let raw = fs::read_to_string(base.join("conditional.inp")).unwrap();
    let check = |s: String| {
        fs::write(tmp.input(), s).unwrap();
        Model::load(tmp.input()).is_ok()
    };
    for product in ["y~P", "y~P,x~U", "y~P,y~P", "y~P,x", "y~U,x~P", "y~P,z~P"] {
        assert!(!check(raw.replace("y~P,x~P", product)), "{product}");
    }
    assert!(check(raw.replace("y~P,x~P", "x~P,y~P")));
    let with = |condition: &str| {
        raw.replace(
            "end reactions",
            &format!("    A(y~U{condition}) -> A(y~P{condition})\n    rate = 0\nend reactions"),
        )
    };
    assert!(check(with(",x~U")));
    assert!(!check(with(",x~P")));
    assert!(!check(with("")));
}
