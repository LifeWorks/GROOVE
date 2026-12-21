//! Restart schedules must not change dynamics, IDs, or the base fingerprint.
mod common;
use common::Temp;
use nerdss_rs::{Document, Model, Simulation};
use std::fs;

fn schedule(tmp: &Temp, params: &str) {
    fs::write(
        tmp.0.join("schedule.inp"),
        format!("start parameters\n{params}\nend parameters\n"),
    )
    .unwrap();
}

#[test]
fn successive_pair_extensions_change_only_output_and_deadline() {
    let tmp = Temp::case("pair");
    let base = Model::load(tmp.input()).unwrap();
    let mut s =
        Simulation::with_coordinates(&base, 123, "tests/fixtures/pair/contact.txt").unwrap();
    s.run_to(10, tmp.0.join("before")).unwrap();

    let run = |src: &str, dst: &str| {
        let result = tmp
            .cmd()
            .args([
                "-f",
                "short.inp",
                "-r",
                src,
                "-a",
                "schedule.inp",
                "--out",
                dst,
            ])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    };
    schedule(
        &tmp,
        "nItr=16\nPDBwrite=3\nrestartWrite=4\nRNGwrite=true\ncheckPoint=3",
    );
    run("before/restart.rsdat", "middle");
    for step in [10, 12, 15] {
        assert!(tmp.0.join(format!("middle/PDB/{step}.pdb")).is_file());
    }
    assert!(tmp.0.join("middle/RESTARTS/rng_state12").is_file());

    schedule(&tmp, "nItr=22\ntrajWrite=4\nPDBwrite=-1\nRNGwrite=false");
    run("middle/restart.rsdat", "after");
    assert!(!tmp.0.join("after/PDB").exists());
    assert!(!tmp.0.join("after/rng_state").exists());
    let xyz = fs::read_to_string(tmp.0.join("after/trajectory.xyz")).unwrap();
    assert_eq!(
        xyz.lines()
            .filter_map(|l| l.strip_prefix("iteration: "))
            .collect::<Vec<_>>(),
        ["15", "16", "20", "21"]
    );
    let longer = Model::load_with_add(tmp.input(), tmp.0.join("schedule.inp")).unwrap();
    let mut direct =
        Simulation::with_coordinates(&longer, 123, "tests/fixtures/pair/contact.txt").unwrap();
    direct.run_to(21, tmp.0.join("full")).unwrap();
    assert_eq!(
        direct.snapshot(),
        fs::read_to_string(tmp.0.join("after/restart.rsdat")).unwrap()
    );
}

#[test]
fn invalid_schedules_and_wrong_model_fail_before_writing() {
    let tmp = Temp::case("pair");
    let base = Model::load(tmp.input()).unwrap();
    let mut s = Simulation::new(&base, 123).unwrap();
    s.run_to(10, tmp.0.join("before")).unwrap();
    let run = |extra: &[&str]| {
        tmp.cmd()
            .args([
                "-f",
                "short.inp",
                "-r",
                "before/restart.rsdat",
                "-a",
                "schedule.inp",
            ])
            .args(extra)
            .output()
            .unwrap()
    };
    for params in [
        "",
        "nItr=10",
        "nItr=0",
        "nItr=25\ntimeStep=1",
        "nItr=25\nnItr=30",
        "checkPoint=0",
        "RNGwrite=maybe",
        "pdbWrite=-2",
        "transitionWrite=1",
        "timeWrite=0",
        "scaleMaxDisplace=2",
    ] {
        schedule(&tmp, params);
        assert!(!run(&[]).status.success(), "{params}");
        assert!(!tmp.0.join("DATA").exists());
    }
    schedule(&tmp, "nItr=20");
    assert!(!run(&["--serial-add"]).status.success());
    assert!(!run(&["--until", "20"]).status.success());
    tmp.replace("short.inp", "timeStep = 0.1", "timeStep = 0.2");
    assert!(!run(&[]).status.success());
    assert!(!tmp.0.join("DATA").exists());
}

#[test]
fn output_only_override_keeps_original_duration_and_required_model_sections() {
    let tmp = Temp::case("pair");
    schedule(&tmp, "trajWrite=3");
    let path = tmp.0.join("schedule.inp");
    assert!(Document::parse(&fs::read_to_string(&path).unwrap()).is_err());
    assert_eq!(
        Model::load_with_add(tmp.input(), &path)
            .unwrap()
            .last_iteration(),
        10
    );
    for suffix in [
        "start boundaries\nWaterBox=[1,1,1]\nend boundaries",
        "start reactions\nA(a) -> A(a)\nend reactions",
        "start molecules\nR:1\nend molecules",
    ] {
        fs::write(
            &path,
            format!("start parameters\nnItr=20\nend parameters\n{suffix}"),
        )
        .unwrap();
        assert!(Model::load_with_add(tmp.input(), &path).is_err());
    }
}

#[test]
fn schedules_around_a_surface_addition_do_not_repeat_placement() {
    let tmp = Temp::case("testAdd/box");
    fs::copy("tests/fixtures/add/occupied-before.inp", tmp.input()).unwrap();
    let add = tmp.0.join("add.inp");
    fs::copy("tests/fixtures/add/occupied-after.inp", &add).unwrap();
    let base = Model::load(tmp.input()).unwrap();
    let mut sim =
        Simulation::with_coordinates(&base, 123, "tests/fixtures/add/occupied-before.txt").unwrap();
    sim.run_to(10, tmp.0.join("first")).unwrap();
    schedule(&tmp, "nItr=26\ntrajWrite=2");
    let params = tmp.0.join("schedule.inp");
    let model = Model::load_with_additions(tmp.input(), &[&params, &add, &params]).unwrap();
    assert_eq!(model.last_iteration(), 25);
    let mut resumed = Simulation::restore(&model, tmp.0.join("first/restart.rsdat")).unwrap();
    assert_eq!(resumed.population(), 2);
    resumed.run_to(12, tmp.0.join("second")).unwrap();
    let single = Model::load_with_add(tmp.input(), &add).unwrap();
    let state = Simulation::restore(&single, tmp.0.join("second/restart.rsdat")).unwrap();
    assert_eq!(state.snapshot(), resumed.snapshot());
    assert!(Model::load_with_additions(tmp.input(), &[&add, &add]).is_err());
}
