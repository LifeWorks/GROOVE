mod common;
use common::Temp;
use nerdss_rs::{Model, Simulation};
use std::{fs, path::Path};

const BASE: &str = "tests/fixtures/coupled";
const REAL: &str = "../sample_inputs/VALIDATE_SUITE/michaelis_menten";

fn case(name: &str) -> Temp {
    let tmp = Temp::case("michaelis_menten");
    fs::copy(Path::new(BASE).join(format!("{name}.inp")), tmp.input()).unwrap();
    tmp
}

fn start<'a>(model: &'a Model, name: &str) -> Simulation<'a> {
    if name == "original" {
        Simulation::new(model, 123)
    } else {
        Simulation::with_coordinates(model, 123, Path::new(BASE).join(format!("{name}.txt")))
    }
    .unwrap()
}

fn check(name: &str, ns: usize, ne: usize) {
    let tmp = case(name);
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = start(&model, name);
    let out = tmp.0.join("out");
    sim.run_to(10, &out).unwrap();
    let xyz = fs::read_to_string(out.join("trajectory.xyz")).unwrap();
    let counts = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
    let reference = fs::read_to_string(Path::new(BASE).join(format!("{name}.trace"))).unwrap();
    let mut expected = reference.lines();
    let mut actual = counts.lines();
    assert_eq!(actual.next(), expected.next());
    let mut split = start(&model, name);
    let mut previous = 0;
    let path = tmp.0.join("split.rsdat");
    let rows = xyz.split_inclusive('\n').collect::<Vec<_>>();
    let width = 2 + 2 * (ns + ne);
    assert_eq!(rows.len(), 11 * width);
    for (step, frame) in rows.chunks_exact(width).enumerate() {
        if step > 0 {
            split.step().unwrap();
        }
        let snapshot = split.snapshot();
        let cursor = if step == 0 {
            "-"
        } else {
            snapshot
                .lines()
                .nth(1)
                .unwrap()
                .split_whitespace()
                .nth(3)
                .unwrap()
        };
        let count = actual.next().unwrap();
        let hash = frame.concat().bytes().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        assert_eq!(
            format!("{step} {cursor} {count} {hash:016x}"),
            expected.next().unwrap(),
            "{name} step {step}"
        );
        let values = count
            .split(',')
            .skip(1)
            .map(|x| x.parse::<usize>().unwrap())
            .collect::<Vec<_>>();
        let [u, p, e, bound]: [usize; 4] = values.try_into().unwrap();
        assert_eq!(u + p + bound, ns);
        assert_eq!(e + bound, ne);
        assert!(p >= previous);
        previous = p;
        assert_eq!(split.links().count(), bound);
        assert_eq!(split.complex_count() + bound, ns + ne);
        fs::write(&path, &snapshot).unwrap();
        split = Simulation::restore(&model, &path).unwrap();
        assert_eq!(split.snapshot(), snapshot);
    }
    assert!(actual.next().is_none() && expected.next().is_none());
    assert_eq!(split.snapshot(), sim.snapshot());
}

#[test]
fn full_initial_population() {
    check("original", 108, 9);
}
#[test]
fn converted_state_loses_eligibility() {
    check("convert", 1, 1);
}
#[test]
fn ordinary_release_retains_eligibility() {
    check("return", 1, 1);
}
#[test]
fn initially_mixed_states() {
    check("mixed", 2, 1);
}
#[test]
fn simultaneous_releases_and_partial_conversion() {
    check("many", 4, 4);
}
#[test]
fn free_encounters_with_state() {
    check("survive", 1, 1);
}

#[test]
fn unmodified_example_resumes() {
    let tmp = Temp::new();
    let model = Model::load(Path::new(REAL).join("michaelis.inp")).unwrap();
    assert_eq!(model.last_iteration(), 19_999_999);
    let mut full = Simulation::new(&model, 123).unwrap();
    full.run_to(10, tmp.0.join("full")).unwrap();
    let mut seg = Simulation::new(&model, 123).unwrap();
    seg.run_to(4, tmp.0.join("first")).unwrap();
    let mut resumed = Simulation::restore(&model, tmp.0.join("first/restart.rsdat")).unwrap();
    resumed.run_to(10, tmp.0.join("rest")).unwrap();
    assert_eq!(full.snapshot(), resumed.snapshot());
    let ref_case = case("original");
    let short = Model::load(ref_case.input()).unwrap();
    let mut shortened = start(&short, "original");
    shortened.run_to(10, tmp.0.join("short")).unwrap();
    for file in [
        "final_coords.xyz",
        "mono_dimer_time.dat",
        "copy_numbers_time.dat",
    ] {
        let read = |dir: &str| fs::read_to_string(tmp.0.join(dir).join(file)).unwrap();
        let full = read("full");
        let short = read("short");
        if file.ends_with("xyz") {
            assert_eq!(full, short);
        } else {
            assert_eq!(full.lines().last(), short.lines().last());
        }
    }
}

#[test]
fn invalid_coupling_is_rejected_before_simulation() {
    for (old, new) in [
        ("rxnLabel = autoP", "rxnLabel = other"),
        ("coupledRxnLabel", "coupledRxn"),
        ("rate = 0.0", "rate = 0.001"),
        ("kcat = 1000000000.0", "kcat = -1"),
        ("kcat = 1000000000.0", "kcat = 0"),
        ("kcat = 1000000000.0", ""),
        ("S(ser~U) -> S(ser~P)", "S(ser~P) -> S(ser~U)"),
        ("S(ser~U) -> S(ser~P)", "S(ser~U) -> S(ser~U)"),
        ("S(ser~U) -> S(ser~P)", "S(ser~U) -> E(kin)"),
        ("S(ser~U!1)", "S(ser~P!1)"),
        ("~U", ""),
        ("onRate3Dka = 100000000.0", "onRate3DMacro = 1"),
        (
            "end reactions",
            "S(ser~P) -> S(ser~U)\nrate = 1\nend reactions",
        ),
    ] {
        let tmp = case("convert");
        tmp.replace("short.inp", old, new);
        assert!(Model::load(tmp.input()).is_err(), "{new}");
    }
}

#[test]
fn cli_label_mismatch_creates_no_output() {
    let tmp = case("convert");
    tmp.replace("short.inp", "rxnLabel = autoP", "rxnLabel = other");
    let result = tmp
        .cmd()
        .args(["-f", "short.inp", "--until", "1"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("no matching state change"));
    assert!(!tmp.0.join("DATA").exists());
}

#[test]
fn reject_ineligible_bound_or_surviving_state() {
    for name in ["convert", "survive"] {
        let tmp = case(name);
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = start(&model, name);
        sim.step().unwrap();
        let saved = sim.snapshot();
        let mut rows = saved
            .lines()
            .skip(1)
            .map(str::to_string)
            .collect::<Vec<_>>();
        assert!(rows[2].ends_with(" 0"));
        rows[2].pop();
        rows[2].push('1');
        let body = rows.join("\n") + "\n";
        let hash = body.bytes().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        let path = tmp.0.join("damaged");
        fs::write(&path, format!("NERDSS-RS 3 {hash:016x}\n{body}")).unwrap();
        let error = Simulation::restore(&model, &path).err().unwrap();
        assert!(
            error.contains(if name == "convert" {
                "bond geometry"
            } else {
                "pair history"
            }),
            "{error}"
        );
    }
}
