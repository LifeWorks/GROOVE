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
    sim.run_to_with_cpp(1, tmp.0.join("first")).unwrap();
    let path = tmp.0.join("first/restart.dat");
    let rng = tmp.0.join("first/rng_state");
    let mut imported = Simulation::import_cpp_with_rng(&model, &path, &rng).unwrap();
    imported.run_to(3, tmp.0.join("serial")).unwrap();
    let raw = fs::read_to_string(&path).unwrap();
    assert!(raw.contains("0 x 1 0 P 0"));
    fs::write(&path, raw.replace("0 x 1 0 P 0", "0 x 0 0 U 0")).unwrap();
    assert!(Simulation::import_cpp_with_rng(&model, &path, &rng).is_err());
    let mut resumed = Simulation::restore(&model, tmp.0.join("first/restart.rsdat")).unwrap();
    resumed.run_to(3, tmp.0.join("last")).unwrap();
    sim.run_to(3, tmp.0.join("direct")).unwrap();
    assert_eq!(resumed.snapshot(), sim.snapshot());
    let counts = fs::read_to_string(tmp.0.join("last/copy_numbers_time.dat")).unwrap();
    assert_eq!(
        counts,
        fs::read_to_string(tmp.0.join("serial/copy_numbers_time.dat")).unwrap()
    );
    assert!(counts.lines().nth(1).unwrap().ends_with(",0,1,1,0"));
    assert!(counts.lines().nth(2).unwrap().ends_with(",0,1,0,1"));
}

#[test]
fn require_one_changed_site_and_distinct_conditions() {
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
    // Distinct conditions can match at once. The last eligible rate wins.
    assert!(check(with("")));
    assert!(!check(with("").replace(
        "end reactions",
        "A(y~U) -> A(y~P)\n    rate = 1\nend reactions"
    )));
}

#[test]
fn alternative_conditions_use_only_matching_rate() {
    let tmp = Temp::new();
    let base = Path::new(DIR);
    fs::copy(base.join("A.mol"), tmp.0.join("A.mol")).unwrap();
    let raw = fs::read_to_string(base.join("conditional.inp")).unwrap();
    let rules = "    A(x~U,y~U) -> A(x~P,y~U)\n    rate = 0\n    A(x~U,y~P) -> A(x~P,y~P)\n    rate = 1e10\n    A(y~U) -> A(y~P)\n    rate = 1e10\n";
    fs::write(
        tmp.input(),
        format!(
            "{}start reactions\n{rules}end reactions\n",
            raw.split_once("start reactions").unwrap().0
        ),
    )
    .unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    let cpp = tmp.0.join("cpp");
    sim.run_to_with_cpp(1, &cpp).unwrap();
    let mut original =
        Simulation::import_cpp_with_rng(&model, cpp.join("restart.dat"), cpp.join("rng_state"))
            .unwrap();
    let text = fs::read_to_string(cpp.join("restart.dat")).unwrap();
    assert!(text.contains("#Reactions\n2 2 0 0 0 4\n"));
    assert!(text.contains("numTotalSpecies = 4\n"));
    for bad in [
        text.replacen("numTotalSpecies = 4", "numTotalSpecies = 3", 1),
        text.replacen("2 2 0 0 0 4\n", "2 2 0 0 0 3\n", 1),
        text.replacen("0 y 3 1 P 0", "0 y 2 1 U 0", 1),
    ] {
        assert_ne!(bad, text);
        fs::write(cpp.join("bad.dat"), bad).unwrap();
        assert!(Simulation::import_cpp_with_rng(
            &model,
            cpp.join("bad.dat"),
            cpp.join("rng_state")
        )
        .is_err());
    }
    sim.run_to(1, tmp.0.join("first")).unwrap();
    let mut split = Simulation::restore(&model, tmp.0.join("first/restart.rsdat")).unwrap();
    split.run_to(2, tmp.0.join("second")).unwrap();
    original.run_to(2, tmp.0.join("from-cpp")).unwrap();
    let counts = fs::read_to_string(tmp.0.join("second/copy_numbers_time.dat")).unwrap();
    assert_eq!(
        counts,
        fs::read_to_string(tmp.0.join("from-cpp/copy_numbers_time.dat")).unwrap()
    );
    assert!(counts.lines().nth(1).unwrap().ends_with(",1,0,0,1"));
    assert!(counts.lines().nth(2).unwrap().ends_with(",0,1,0,1"));
}

#[test]
fn last_matching_rate_supplies_exactly_one_trial_per_site() {
    let tmp = Temp::new();
    let dir = Path::new(DIR);
    fs::copy(dir.join("A.mol"), tmp.0.join("A.mol")).unwrap();
    let raw = fs::read_to_string(dir.join("conditional.inp")).unwrap();
    let head = raw.split_once("start reactions").unwrap().0;
    let guard = "A(x~U,y~U) -> A(x~P,y~U)\nrate = 1e10\n";
    let default = "A(x~U) -> A(x~P)\nrate = 0\n";
    let y = "A(y~U) -> A(y~P)\nrate = 1e10\n";
    for (first, last, expected, name) in [
        (guard, default, ",1,0,0,1", "default"),
        (default, guard, ",0,1,1,0", "guard"),
    ] {
        fs::write(
            tmp.input(),
            format!("{head}start reactions\n{first}{y}{last}end reactions\n"),
        )
        .unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let out = tmp.0.join(name);
        let mut sim = Simulation::new(&model, 17).unwrap();
        sim.run_to_with_cpp(1, &out).unwrap();
        let records = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
        assert!(
            records.lines().last().unwrap().ends_with(expected),
            "{records}"
        );
        // The corresponding single matching rate gives the same draw stream.
        fs::write(
            tmp.input(),
            format!("{head}start reactions\n{last}{y}end reactions\n"),
        )
        .unwrap();
        let control = Model::load(tmp.input()).unwrap();
        let single = tmp.0.join(format!("{name}-single"));
        Simulation::new(&control, 17)
            .unwrap()
            .run_to_with_cpp(1, &single)
            .unwrap();
        for file in ["rng_state", "copy_numbers_time.dat", "trajectory.xyz"] {
            assert!(
                fs::read(out.join(file)).unwrap() == fs::read(single.join(file)).unwrap(),
                "{name} {file}"
            );
        }
    }
}
