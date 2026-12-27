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

#[test]
fn original_automatic_periods_and_template_recording_follow_the_final_deadline() {
    let tmp = Temp::case("pair");
    for line in ["timeWrite = 1", "trajWrite = 1", "restartWrite = 1000000"] {
        tmp.replace("short.inp", line, "");
    }
    tmp.replace("short.inp", "nItr = 11", "nItr = 21\ncheckPoint=-1\ntransitionWrite=-1\nname=contact\nmass=2\nnumMolTypes=2\nnumTotalComplex=0");
    tmp.replace(
        "A.mol",
        "Name    = A",
        "Name = A\ncountTransition = true\ntransitionMatrixSize = 4",
    );
    let model = Model::load(tmp.input()).unwrap();
    let dir = tmp.0.join("fresh");
    let mut sim =
        Simulation::with_coordinates(&model, 123, "tests/fixtures/pair/contact.txt").unwrap();
    sim.run_to_with_cpp(4, &dir).unwrap();
    let saved = fs::read_to_string(dir.join("restart.dat")).unwrap();
    for field in [
        "timeWrite = 10",
        "trajWrite = 10",
        "restartWrite = 10",
        "checkPoint = 2",
        "transitionWrite = 2",
    ] {
        assert!(saved.lines().any(|v| v == field), "{field}");
    }
    assert!(dir.join("RESTARTS/restart2.dat").is_file());
    assert!(!dir.join("RESTARTS/restart1.dat").exists());
    let tables = fs::read_to_string(dir.join("transition_matrix_time.dat")).unwrap();
    assert_eq!(tables.lines().filter(|s| s.starts_with("time:")).count(), 3);
    assert!(tables.lines().any(|s| s == "A"));
    let add = tmp.0.join("schedule.inp");
    schedule(
        &tmp,
        "checkPoint=-1\ntransitionWrite=-1\nnItr=31\ntimeWrite=4\nrestartWrite=10",
    );
    let next = Model::load_with_additions(tmp.input(), &[&add]).unwrap();
    let after = tmp.0.join("next");
    Simulation::restore(&next, dir.join("restart.rsdat"))
        .unwrap()
        .run_to_with_cpp(7, &after)
        .unwrap();
    let text = fs::read_to_string(after.join("restart.dat")).unwrap();
    assert!(text.contains("restartWrite = 10\n"));
    assert!(text.contains("checkPoint = 3\n") && text.contains("transitionWrite = 3\n"));
    assert!(after.join("RESTARTS/restart6.dat").is_file());
    let restored = Model::from_cpp_restart(after.join("restart.dat"), &[] as &[&str]).unwrap();
    let round = tmp.0.join("round");
    Simulation::import_cpp_with_rng(
        &restored,
        after.join("restart.dat"),
        after.join("rng_state"),
    )
    .unwrap()
    .run_to_with_cpp(8, &round)
    .unwrap();
    assert!(fs::read_to_string(round.join("restart.dat"))
        .unwrap()
        .contains("restartWrite = 10\n"));
}

#[test]
fn molecules_block_aligns_restart_period_but_does_not_change_table_interval() {
    let tmp = Temp::case("pair");
    tmp.replace("short.inp", "timeWrite = 1", "timeWrite = 4");
    tmp.replace("short.inp", "restartWrite = 1000000", "restartWrite = 10");
    let save = |m: Model, name: &str| {
        let dir = tmp.0.join(name);
        Simulation::new(&m, 123)
            .unwrap()
            .run_to_with_cpp(2, &dir)
            .unwrap();
        fs::read_to_string(dir.join("restart.dat")).unwrap()
    };
    let fresh = save(Model::load(tmp.input()).unwrap(), "fresh");
    assert!(fresh.contains("restartWrite = 8\n") && fresh.contains("timeWrite = 4\n"));
    let path = tmp.0.join("schedule.inp");
    fs::write(
        &path,
        "start parameters\nrestartWrite=2\nend parameters\nstart molecules\nend molecules\n",
    )
    .unwrap();
    let added = save(
        Model::load_with_additions(tmp.input(), &[path]).unwrap(),
        "added",
    );
    assert!(added.contains("restartWrite = 4\n"));
}

#[test]
fn canceled_point_join_keeps_both_visits_and_resumes_on_both_formats() {
    for (threshold, line) in [
        ("overlapSepLimit=2.1", "0 2 0 0 0 0 0 0 20"),
        ("scaleMaxDisplace=0.000001", "0 0 0 0 2 0 0 0 20"),
    ] {
        let tmp = Temp::case("pair");
        tmp.replace("short.inp", "988.19", "1e9");
        tmp.replace(
            "short.inp",
            "end parameters",
            &format!("{threshold}\nend parameters"),
        );
        for k in ["A", "R"] {
            tmp.replace(
                &format!("{k}.mol"),
                &format!("Name    = {k}"),
                &format!(
                    "Name = {k}\ncheckOverlap=true\ncountTransition=1\ntransitionMatrixSize=4"
                ),
            );
        }
        let coords = tmp.0.join("coords");
        fs::write(
            &coords,
            fs::read_to_string("tests/fixtures/pair/contact.txt")
                .unwrap()
                .replace(" 1.000", " 1.002"),
        )
        .unwrap();
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&model, 1, &coords).unwrap();
        let dir = tmp.0.join("first");
        sim.run_to_with_cpp(1, &dir).unwrap();
        assert_eq!(sim.links().count(), 0);
        let native = dir.join("restart.rsdat");
        let cpp = dir.join("restart.dat");
        assert!(fs::read_to_string(&native)
            .unwrap()
            .starts_with("NERDSS-RS 55 "));
        assert!(fs::read_to_string(&cpp).unwrap().lines().any(|v| v == line));
        let extracted = Model::from_cpp_restart(&cpp, &[] as &[&str]).unwrap();
        let direct = tmp.0.join("direct");
        sim.run_to_with_cpp(10, &direct).unwrap();
        for (name, mut resumed) in [
            ("native", Simulation::restore(&model, &native).unwrap()),
            (
                "serial",
                Simulation::import_cpp_with_rng(&extracted, &cpp, dir.join("rng_state")).unwrap(),
            ),
        ] {
            let output = tmp.0.join(name);
            resumed.run_to_with_cpp(10, &output).unwrap();
            for file in [
                "rng_state",
                "final_coords.xyz",
                "bound_pair_time.dat",
                "transition_matrix_time.dat",
            ] {
                assert!(
                    fs::read(direct.join(file)).unwrap() == fs::read(output.join(file)).unwrap(),
                    "{threshold} {name} {file}"
                );
            }
            assert!(fs::read_to_string(output.join("restart.dat"))
                .unwrap()
                .lines()
                .any(|v| v == line));
        }
    }
}

#[test]
fn optimized_disabled_writers_preserve_endpoints_and_restart_identity() {
    let tmp = Temp::case("pair");
    let base = Model::load_optimized(tmp.input()).unwrap();
    let start =
        || Simulation::with_coordinates(&base, 123, "tests/fixtures/pair/contact.txt").unwrap();
    start().run_to(4, tmp.0.join("first")).unwrap();
    start().run_to(10, tmp.0.join("direct")).unwrap();
    let saved = tmp.0.join("first/restart.rsdat");
    assert!(Simulation::restore(&Model::load(tmp.input()).unwrap(), &saved).is_err());
    schedule(&tmp, "timeWrite=0\ntrajWrite=-1\nrestartWrite=0\nPDBwrite=-2.0\ncheckPoint=0\nbondedComplexWrite=-1e2\ntransitionWrite=0\nRNGwrite=true");
    let changed = base.with_schedule(tmp.0.join("schedule.inp")).unwrap();
    let mut resumed = Simulation::restore(&changed, &saved).unwrap();
    let out = tmp.0.join("second");
    resumed.run_to(10, &out).unwrap();
    assert_eq!(
        fs::read(out.join("restart.rsdat")).unwrap(),
        fs::read(tmp.0.join("direct/restart.rsdat")).unwrap()
    );
    assert_eq!(
        fs::read_to_string(out.join("copy_numbers_time.dat"))
            .unwrap()
            .lines()
            .count(),
        3
    );
    for path in ["PDB", "trajectory.xyz", "COMPLEXES"] {
        assert!(!out.join(path).exists(), "{path}");
    }
    for path in [
        "initial_crds.xyz",
        "final_coords.xyz",
        "rng_state",
        "restart.rsdat",
    ] {
        assert!(out.join(path).is_file(), "{path}");
    }
    assert_eq!(fs::read_dir(out.join("RESTARTS")).unwrap().count(), 0);
}

#[test]
fn optimized_automatic_periods_below_ten_and_invalid_values() {
    let tmp = Temp::case("pair");
    tmp.replace(
        "short.inp",
        "nItr = 11",
        "nItr = 7\ncheckPoint=-1.0\ntransitionWrite=-1e0\nRNGwrite=true",
    );
    let model = Model::load_optimized(tmp.input()).unwrap();
    let mut sim =
        Simulation::with_coordinates(&model, 123, "tests/fixtures/pair/contact.txt").unwrap();
    let out = tmp.0.join("short");
    sim.run_to(6, &out).unwrap();
    assert_eq!(fs::read_dir(out.join("RESTARTS")).unwrap().count(), 0);
    for s in [
        "timeWrite=-1.5",
        "checkPoint=--1",
        "trajWrite=-+2",
        "transitionWrite=abc",
        "nItr=0",
        "histogramMolStates=maybe",
    ] {
        schedule(&tmp, s);
        assert!(
            Model::load_optimized(tmp.input())
                .unwrap()
                .with_schedule(tmp.0.join("schedule.inp"))
                .is_err(),
            "{s}"
        );
    }
}
