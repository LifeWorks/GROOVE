mod common;
use common::Temp;
use nerdss_rs::{Endpoint as E, Model, Simulation};
use std::{fs, path::Path, process::Command};

fn frames(dir: &Path) -> Vec<u64> {
    let mut result: Vec<_> = fs::read_dir(dir.join("COMPLEXES"))
        .unwrap()
        .map(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_str()
                .unwrap()
                .strip_suffix(".json")
                .unwrap()
                .parse()
                .unwrap()
        })
        .collect();
    result.sort_unstable();
    result
}

fn enable(tmp: &Temp) {
    tmp.replace(
        "short.inp",
        "start parameters",
        "start parameters\n bondedComplexWrite = 3",
    );
}

#[test]
fn output_schedule_is_absolute_and_does_not_change_the_continuation() {
    let tmp = Temp::case("pair");
    tmp.replace("short.inp", "988.19", "1e7");
    tmp.replace("short.inp", "99.15", "1e9");
    let base = Model::load(tmp.input()).unwrap();
    let schedule = tmp.0.join("add.inp");
    fs::write(
        &schedule,
        "start parameters\n bondedComplexWrite = 3\nend parameters\n",
    )
    .unwrap();
    let model = Model::load_with_add(tmp.input(), schedule).unwrap();
    let coords = Path::new("tests/fixtures/pair/contact.txt");
    let mut original = Simulation::with_coordinates(&base, 123, coords).unwrap();
    let mut full = Simulation::with_coordinates(&model, 123, coords).unwrap();
    let dir = tmp.0.join("all");
    full.run_to(10, &dir).unwrap();
    assert_eq!(frames(&dir), [3, 6, 9, 10]);
    let read = |d: &Path, i| fs::read_to_string(d.join(format!("COMPLEXES/{i}.json"))).unwrap();
    assert!(read(&dir, 3).contains(r#""names":["A", "R"]"#));
    assert_eq!(read(&dir, 6), "[]\n");
    assert_eq!(read(&dir, 10), "[]\n");
    let prefix = tmp.0.join("first");
    let suffix = tmp.0.join("second");
    original.run_to(3, &prefix).unwrap();
    assert!(!prefix.join("COMPLEXES").exists());
    let mut resumed = Simulation::restore(&model, prefix.join("restart.rsdat")).unwrap();
    resumed.run_to(10, &suffix).unwrap();
    assert_eq!(frames(&suffix), [6, 9, 10]);
    for i in [6, 9, 10] {
        assert_eq!(read(&dir, i), read(&suffix, i));
    }
    original.run_to(10, tmp.0.join("disabled")).unwrap();
    assert_eq!(resumed.snapshot(), full.snapshot());
    assert_eq!(original.snapshot(), full.snapshot());
}

#[test]
fn zero_length_segment_includes_parallel_edges_and_local_indices() {
    let tmp = Temp::new();
    for name in ["A.mol", "B.mol", "box.inp"] {
        let dest = if name == "box.inp" {
            tmp.input()
        } else {
            tmp.0.join(name)
        };
        fs::copy(Path::new("tests/fixtures/rigid").join(name), dest).unwrap();
    }
    enable(&tmp);
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    sim.replace_links([
        (E::new(0, 0), E::new(1, 0)),
        (E::new(0, 1), E::new(1, 1)),
        (E::new(2, 0), E::new(3, 0)),
        (E::new(3, 1), E::new(4, 0)),
    ])
    .unwrap();
    let dir = tmp.0.join("fixed");
    sim.run_to(0, &dir).unwrap();
    assert_eq!(frames(&dir), [0]);
    let text = fs::read_to_string(dir.join("COMPLEXES/0.json")).unwrap();
    assert_eq!(text.matches("\"bond_types\"").count(), 2);
    assert_eq!(text.matches("\"molindex1\":0,\"molindex2\":1").count(), 3);
    assert_eq!(text.matches("\"molindex1\":1,\"molindex2\":2").count(), 1);
    assert!(text.contains(r#""type":"fixed_0_1_1_1""#));
    assert!(text.contains(r#""names":["A", "A", "B"]"#));
}

#[test]
fn cpp_export_records_interval_and_schedule_can_disable_snapshots() {
    let tmp = Temp::case("unimolecular_reverse");
    enable(&tmp);
    let model = Model::load(tmp.input()).unwrap();
    let dir = tmp.0.join("first");
    Simulation::new(&model, 123)
        .unwrap()
        .run_to_with_cpp(4, &dir)
        .unwrap();
    assert_eq!(frames(&dir), [3, 4]);
    assert!(fs::read_to_string(dir.join("restart.dat"))
        .unwrap()
        .contains("bondedComplexWrite = 3\n"));
    assert_eq!(
        fs::read_to_string(dir.join("COMPLEXES/4.json")).unwrap(),
        "[]\n"
    );
    let schedule = tmp.0.join("off.inp");
    fs::write(
        &schedule,
        "start parameters\n bondedComplexWrite = -1\nend parameters\n",
    )
    .unwrap();
    let off = Model::load_with_add(tmp.input(), schedule).unwrap();
    let next = tmp.0.join("second");
    Simulation::restore(&off, dir.join("restart.rsdat"))
        .unwrap()
        .run_to(7, &next)
        .unwrap();
    assert!(!next.join("COMPLEXES").exists());
}

#[test]
fn rejects_unsupported_intervals_before_creating_output() {
    for invalid in ["0", "-2", "1.5"] {
        let tmp = Temp::case("pair");
        enable(&tmp);
        tmp.replace("short.inp", "Write = 3", &format!("Write = {invalid}"));
        let out = tmp
            .cmd()
            .args(["-f", "short.inp", "-s", "123", "--out", "bad"])
            .output()
            .unwrap();
        assert!(!out.status.success());
        assert!(!tmp.0.join("bad").exists());
    }
}

#[test]
#[ignore = "serial JSON fixture comparison needs Python 3.8+"]
fn decode_all_serial_bonded_snapshots() {
    assert!(Command::new("python3")
        .args([
            "-B",
            "tests/check_bonded.py",
            env!("CARGO_BIN_EXE_nerdss-rs")
        ])
        .status()
        .unwrap()
        .success());
}
