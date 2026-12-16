mod common;
use common::Temp;
use nerdss_rs::{Model, Simulation};
use std::{fs, path::Path};

const FILE: &str = "assoc_dissoc_time.dat";
const ANCHORS: &str = "mem_localization/SmallBox/FastDsol/IL";

fn capture(tmp: &Temp, case: &str, model: &Model, coords: &Path) -> String {
    let mut sim = Simulation::with_coordinates(model, 123, coords).unwrap();
    let out = tmp.0.join(case);
    sim.run_to(10, &out).unwrap();
    let actual = fs::read_to_string(out.join(FILE)).unwrap();
    let mut prefix = Simulation::with_coordinates(model, 123, coords).unwrap();
    let first = tmp.0.join("first");
    let second = tmp.0.join("second");
    prefix.run_to(3, &first).unwrap();
    let mut suffix = Simulation::restore(model, first.join("restart.rsdat")).unwrap();
    suffix.run_to(10, &second).unwrap();
    assert_eq!(suffix.snapshot(), sim.snapshot());
    assert_eq!(
        fs::read_to_string(first.join(FILE)).unwrap()
            + &fs::read_to_string(second.join(FILE)).unwrap(),
        actual
    );
    actual
}

#[test]
fn reference_changes_match_including_simultaneous_events_and_reversed_sites() {
    let root = Path::new("tests/fixtures");
    for (case, template, name) in [
        ("pair", "pair", "bonded/pair/short"),
        ("two", "homoTrimer", "sites/homoTrimer-cycle"),
        ("seven", "clathrin", "branches/1-cycle"),
        ("convert", "michaelis_menten", "coupled/convert"),
        ("dual", "network", "network/dual"),
        ("implicit", "implicit_lipid", "implicit/cycle"),
        ("sphere", "sphere", "sphere/cycle"),
        (
            "explicit",
            "mem_localization/SmallBox/FastDsol",
            "localization/fast-memcycle",
        ),
        ("anchors", ANCHORS, "localization/implicit-memcycle"),
        ("rods", ANCHORS, "localization/implicit-paircycle"),
    ] {
        let tmp = if template == "network" {
            let tmp = Temp::new();
            for f in ["A.mol", "B.mol", "C.mol", "R.mol"] {
                fs::copy(root.join("network").join(f), tmp.0.join(f)).unwrap();
            }
            tmp
        } else {
            Temp::case(template)
        };
        let file = root.join(name);
        let coords = if case == "pair" {
            root.join("bonded/pair/start.txt")
        } else {
            file.with_extension("txt")
        };
        fs::copy(file.with_extension("inp"), tmp.input()).unwrap();
        tmp.replace(
            "short.inp",
            "start parameters",
            "start parameters\n    assocDissocWrite = true",
        );
        let model = Model::load(tmp.input()).unwrap();
        let actual = capture(&tmp, case, &model, &coords);
        let reference =
            |name: &str| fs::read_to_string(root.join(format!("bond_events/{name}.txt"))).unwrap();
        if case == "implicit" {
            let breaks: String = actual
                .split_inclusive('\n')
                .filter(|r| r.contains(",BREAK,"))
                .collect();
            assert_eq!(breaks, reference(case));
            assert_eq!(actual, reference("implicit-from-counts"));
        } else {
            assert_eq!(actual, reference(case), "{case}");
        }
    }
}

#[test]
fn schedule_is_independent_of_sampling_and_preserves_random_stream() {
    let tmp = Temp::case("pair");
    let root = Path::new("tests/fixtures/bonded/pair");
    fs::copy(root.join("short.inp"), tmp.input()).unwrap();
    tmp.replace("short.inp", "timeWrite = 1", "timeWrite = 10");
    let base = Model::load(tmp.input()).unwrap();
    let schedule = tmp.0.join("add.inp");
    let change = |value: &str| {
        fs::write(
            &schedule,
            format!("start parameters\nassocDissocWrite = {value}\nend parameters\n"),
        )
        .unwrap();
        Model::load_with_add(tmp.input(), &schedule).unwrap()
    };
    let on = change("1");
    let off = change("false");
    let enabled = capture(&tmp, "all", &on, &root.join("start.txt"));
    assert_eq!(enabled.lines().count(), 10);
    let mut sim = Simulation::with_coordinates(&base, 123, root.join("start.txt")).unwrap();
    sim.run_to(10, tmp.0.join("plain")).unwrap();
    assert!(!tmp.0.join("plain").join(FILE).exists());
    assert_eq!(
        fs::read(tmp.0.join("plain/restart.rsdat")).unwrap(),
        fs::read(tmp.0.join("all/restart.rsdat")).unwrap()
    );
    let saved = tmp.0.join("first/restart.rsdat");
    let mut resumed = Simulation::restore(&on, &saved).unwrap();
    resumed.run_to(3, tmp.0.join("empty")).unwrap();
    assert!(fs::read(tmp.0.join("empty").join(FILE)).unwrap().is_empty());
    let mut disabled = Simulation::restore(&off, &saved).unwrap();
    disabled.run_to(10, tmp.0.join("off")).unwrap();
    assert_eq!(disabled.snapshot(), sim.snapshot());
    assert!(!tmp.0.join("off").join(FILE).exists());
}

#[test]
fn export_uses_serial_spelling_and_bad_boolean_creates_no_output() {
    let tmp = Temp::case("unimolecular_reverse");
    tmp.replace(
        "short.inp",
        "start parameters",
        "start parameters\nassocDissocWrite = true",
    );
    let model = Model::load(tmp.input()).unwrap();
    let dir = tmp.0.join("serial");
    Simulation::new(&model, 123)
        .unwrap()
        .run_to_with_cpp(1, &dir)
        .unwrap();
    assert!(fs::read(dir.join(FILE)).unwrap().is_empty());
    assert!(fs::read_to_string(dir.join("restart.dat"))
        .unwrap()
        .contains("accocDissocWrite = 1\n"));
    tmp.replace(
        "short.inp",
        "assocDissocWrite = true",
        "assocDissocWrite = maybe",
    );
    let r = tmp
        .cmd()
        .args(["-f", "short.inp", "--out", "bad"])
        .output()
        .unwrap();
    assert!(!r.status.success());
    assert!(String::from_utf8_lossy(&r.stderr).contains("assocDissocWrite"));
    assert!(!tmp.0.join("bad").exists());
}

#[test]
fn repeated_shared_surface_changes_use_the_carrier_index() {
    let tmp = Temp::case(ANCHORS);
    let base = Path::new("tests/fixtures/localization/implicit-escape");
    fs::copy(base.with_extension("inp"), tmp.input()).unwrap();
    tmp.replace(
        "short.inp",
        "start parameters",
        "start parameters\n assocDissocWrite = TRUE",
    );
    let model = Model::load(tmp.input()).unwrap();
    let actual = capture(&tmp, "escape", &model, &base.with_extension("txt"));
    let expected: String = (1..=10)
        .map(|step| {
            let action = if step % 2 == 1 { "BOND" } else { "BREAK" };
            format!("ITR:{step},{action},A,1,1,M,0,0\n")
        })
        .collect();
    assert_eq!(actual, expected);
}
