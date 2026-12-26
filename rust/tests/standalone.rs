//! The archive and generator are the only files given to the standalone
//! reader. The comparison path still uses the original input and templates.
mod common;
use common::Temp;
use nerdss_rs::{Model, Simulation};
use std::{fs, path::Path};

fn run(dir: &Temp, args: &[&str]) {
    let output = dir.cmd().args(args).output().unwrap();
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn same(dir: &Temp, a: &str, b: &str) {
    for name in [
        "copy_numbers_time.dat",
        "histogram_complexes_time.dat",
        "mono_dimer_time.dat",
        "bound_pair_time.dat",
        "event_counters_time.dat",
        "trajectory.xyz",
        "final_coords.xyz",
        "system.psf",
        "rng_state",
    ] {
        assert_eq!(
            fs::read(dir.0.join(a).join(name)).unwrap(),
            fs::read(dir.0.join(b).join(name)).unwrap(),
            "{a} {b} {name}"
        );
    }
}

#[test]
fn standalone_archive_replays_the_original_state_and_schedule() {
    let dir = Temp::new();
    let fixtures = Path::new("tests/fixtures/rng");
    let original = Temp::case("unimolecular_reverse");
    fs::copy(fixtures.join("108-short.inp"), original.input()).unwrap();
    fs::copy(
        fixtures.join("108-restart17.txt"),
        dir.0.join("restart17.dat"),
    )
    .unwrap();
    fs::copy(fixtures.join("108-rng17.bin"), dir.0.join("rng_state17")).unwrap();
    fs::copy(fixtures.join("schedule.inp"), dir.0.join("more.inp")).unwrap();
    run(
        &dir,
        &[
            "-r",
            "restart17.dat",
            "-a",
            "more.inp",
            "--out",
            "direct",
            "--export-cpp",
        ],
    );
    let model = Model::load_with_add(original.input(), dir.0.join("more.inp")).unwrap();
    let mut expected = Simulation::import_cpp_with_rng(
        &model,
        dir.0.join("restart17.dat"),
        dir.0.join("rng_state17"),
    )
    .unwrap();
    expected.run_to_with_cpp(59, dir.0.join("control")).unwrap();
    same(&dir, "direct", "control");
    assert_eq!(
        fs::read(dir.0.join("direct/rng_state")).unwrap(),
        fs::read(fixtures.join("108-rng59.bin")).unwrap()
    );
    run(
        &dir,
        &["-r", "restart17.dat", "--until", "34", "--out", "partial"],
    );
    run(
        &dir,
        &[
            "--cpp-model",
            "restart17.dat",
            "-r",
            "partial/restart.rsdat",
            "-a",
            "more.inp",
            "--out",
            "continued",
        ],
    );
    assert_eq!(
        fs::read(dir.0.join("continued/restart.rsdat")).unwrap(),
        fs::read(dir.0.join("direct/restart.rsdat")).unwrap()
    );
}

#[test]
fn bound_archive_resolves_the_release_rate_and_an_edit_without_templates() {
    let dir = Temp::new();
    let base = Path::new("tests/fixtures/labeled_pair");
    fs::copy(base.join("bound.txt"), dir.0.join("state.dat")).unwrap();
    fs::copy(base.join("bound.bin"), dir.0.join("rng_state")).unwrap();
    let rates = dir.0.join("hold.inp");
    fs::write(&rates,"start reactions\nA(ser~P)+A(ser~U)<->A(ser~P!1).A(ser~U!1)\nonRate3Dka=100000000\noffRatekb=0\nend reactions\n").unwrap();
    for (label, files) in [("original", vec![]), ("edited", vec![rates.clone()])] {
        let mut args = vec!["-r", "state.dat", "--out", label, "--export-cpp"];
        if !files.is_empty() {
            args.extend(["-a", "hold.inp"]);
        }
        run(&dir, &args);
        let model = Model::load_with_additions(base.join("short.inp"), &files).unwrap();
        let mut expected =
            Simulation::import_cpp_with_rng(&model, base.join("bound.txt"), base.join("bound.bin"))
                .unwrap();
        let control = format!("{label}-control");
        expected.run_to_with_cpp(10, dir.0.join(&control)).unwrap();
        same(&dir, label, &control);
    }
    assert_ne!(
        fs::read(dir.0.join("original/copy_numbers_time.dat")).unwrap(),
        fs::read(dir.0.join("edited/copy_numbers_time.dat")).unwrap()
    );
}

#[test]
fn encounter_history_and_unlinked_rigid_poses_resume_without_the_input() {
    for (model, archive, stream) in [
        (
            "network/history.inp",
            "serial_pairs/history-3.txt",
            "serial_pairs/history-3.bin",
        ),
        (
            "rigid/labeled/model.inp",
            "rigid/labeled/frame.txt",
            "rigid/labeled/frame.bin",
        ),
    ] {
        let dir = Temp::new();
        let base = Path::new("tests/fixtures");
        fs::copy(base.join(archive), dir.0.join("state.dat")).unwrap();
        fs::copy(base.join(stream), dir.0.join("stream")).unwrap();
        let original = Model::load(base.join(model)).unwrap();
        let mut expected =
            Simulation::import_cpp_with_rng(&original, base.join(archive), base.join(stream))
                .unwrap();
        let end = original.last_iteration().min(expected.iteration() + 2);
        run(
            &dir,
            &[
                "--import-cpp",
                "state.dat",
                "--cpp-rng",
                "stream",
                "--until",
                &end.to_string(),
                "--out",
                "direct",
                "--export-cpp",
            ],
        );
        expected
            .run_to_with_cpp(end, dir.0.join("control"))
            .unwrap();
        same(&dir, "direct", "control");
    }
}

#[test]
fn incomplete_legacy_geometry_requires_a_matching_format_before_output() {
    let dir = Temp::new();
    fs::copy(
        "tests/fixtures/labeled_pair/bound.txt",
        dir.0.join("old.dat"),
    )
    .unwrap();
    dir.replace(
        "old.dat",
        "implicitLipidsParams = 0 0 1 0 0.00000000000000000000 0 0.00000000000000000000",
        "implicitLipidsParams = 0 0 1 0 0.00000000000000000000",
    );
    let result = dir
        .cmd()
        .args(["-r", "old.dat", "-s", "123", "--out", "absent"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("seven geometry fields"));
    assert!(!dir.0.join("absent").exists());
}

#[test]
fn archived_transfer_and_conditional_geometry_reproduce_the_next_stock_step() {
    // These are the same checkpoint pairs used by the explicit model
    // reader in coupled.rs. Only the archive and its stream are copied.
    for (prefix, state, stream, expected, cells) in [
        (
            "serial_network",
            "arm1gated_2-1.txt",
            "arm1gated_2-1.bin",
            "arm1gated_2-2",
            true,
        ),
        (
            "serial_cross",
            "bridge_join-1.txt",
            "bridge_join-1.bin",
            "bridge_join-2",
            true,
        ),
        (
            "serial_compartment",
            "swap.txt",
            "swap-1.bin",
            "swap-2",
            false,
        ),
    ] {
        let dir = Temp::new();
        let base = Path::new("tests/fixtures").join(prefix);
        fs::copy(base.join(state), dir.0.join("restart.dat")).unwrap();
        fs::copy(base.join(stream), dir.0.join("rng_state")).unwrap();
        let mut args = vec![
            "-r",
            "restart.dat",
            "--until",
            "2",
            "--out",
            "continued",
            "--export-cpp",
        ];
        if cells {
            args.push("--serial-neighbors");
        }
        run(&dir, &args);
        let path = dir.0.join("continued");
        assert!(
            fs::read(path.join("rng_state")).unwrap()
                == fs::read(base.join(format!("{expected}.bin"))).unwrap(),
            "{prefix}"
        );
        if cells {
            let xyz = fs::read_to_string(path.join("final_coords.xyz")).unwrap();
            assert_eq!(
                xyz.splitn(3, '\n').nth(2).unwrap(),
                fs::read_to_string(base.join(format!("{expected}.xyz.txt"))).unwrap(),
                "{prefix}"
            );
        }
    }
}

#[test]
fn compartment_without_a_tx1_record_identifies_the_required_input() {
    let dir = Temp::new();
    fs::copy(
        "tests/fixtures/serial_compartment/inside.txt",
        dir.0.join("old.dat"),
    )
    .unwrap();
    let result = dir
        .cmd()
        .args(["-r", "old.dat", "-s", "123", "--out", "absent"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Supply -f and --import-cpp"));
    assert!(!dir.0.join("absent").exists());
}

#[test]
fn point_population_edits_share_the_archive_with_contact_and_release_rules() {
    let fixture = Path::new("tests/fixtures/gui/state");
    for (name, edit, rate, seed, cut) in [
        ("coupled", "NULL -> B(s~P)", 5, 123, 9),
        ("convert", "A(s) -> NULL", 1_000_000, 3, 1),
    ] {
        let input = Temp::new();
        for f in ["A.mol", "B.mol"] {
            fs::copy(fixture.join(f), input.0.join(f)).unwrap();
        }
        let mut text = fs::read_to_string(fixture.join(format!("{name}.inp")))
            .unwrap()
            .replace("A : 12", "A : 1")
            .replace("B : 4", "B : 1")
            .replace(
                "start reactions",
                &format!(
                    "start reactions\n    {edit}\n    rate = {rate}\n    observeLabel = edit\n"
                ),
            );
        if name == "convert" {
            text = text.replace(
                "end reactions",
                "    observeLabel = switched\nend reactions",
            );
        }
        fs::write(input.input(), text).unwrap();
        let model = Model::load(input.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut direct =
            Simulation::with_coordinates(&model, seed, fixture.join("contact.txt")).unwrap();
        let dir = Temp::new();
        let initial = input.0.join("cut");
        direct.run_to_with_cpp(cut, &initial).unwrap();
        for f in ["restart.dat", "rng_state"] {
            fs::copy(initial.join(f), dir.0.join(f)).unwrap();
        }
        let serial = dir.0.join("restart.dat");
        let rng = dir.0.join("rng_state");
        let saved = fs::read_to_string(&serial).unwrap();
        assert!(saved.contains(" RX1 "));
        let recovered = Simulation::import_cpp_with_rng(&model, &serial, &rng).unwrap();
        assert_eq!(recovered.snapshot(), direct.snapshot());
        let expected = dir.0.join("expected");
        direct.run_to_with_cpp(10, &expected).unwrap();
        run(
            &dir,
            &[
                "-r",
                "restart.dat",
                "--serial-neighbors",
                "--out",
                "direct",
                "--export-cpp",
            ],
        );
        same(&dir, "expected", "direct");
        for file in ["observables_time.dat", "transition_matrix_time.dat"] {
            assert_eq!(
                fs::read(expected.join(file)).unwrap(),
                fs::read(dir.0.join("direct").join(file)).unwrap()
            );
        }
        if name == "convert" {
            let source = Model::from_cpp_restart(&serial, &[] as &[&Path])
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
            let mut start = Simulation::import_cpp_with_rng(&source, &serial, &rng).unwrap();
            let native = dir.0.join("native");
            start.run_to_with_cpp(5, &native).unwrap();
            let mut second = Simulation::restore(&source, native.join("restart.rsdat")).unwrap();
            assert_eq!(start.snapshot(), second.snapshot());
            second.run_to_with_cpp(10, dir.0.join("resumed")).unwrap();
            assert_eq!(
                second.snapshot(),
                fs::read_to_string(dir.0.join("direct/restart.rsdat")).unwrap()
            );

            let id = saved
                .split_once(" PC1 ")
                .unwrap()
                .1
                .split_whitespace()
                .next()
                .unwrap();
            let other = id.parse::<u64>().unwrap() ^ 1;
            let prior = saved.replace(&format!(" PC1 {id} {id} "), &format!(" PC1 {id} {other} "));
            assert_ne!(prior, saved);
            fs::write(&serial, prior).unwrap();
            let missing = Model::from_cpp_restart(&serial, &[] as &[&Path])
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
            assert!(Simulation::import_cpp_with_rng(&missing, &serial, &rng)
                .err()
                .unwrap()
                .contains("earlier contact rates"));
            let unrelated = saved.replace(
                &format!(" PC1 {id} {id} "),
                &format!(" PC1 {other} {other} "),
            );
            fs::write(&serial, unrelated).unwrap();
            for m in [&model, &source] {
                assert!(Simulation::import_cpp_with_rng(m, &serial, &rng).is_err());
            }
        }
        if name == "coupled" {
            assert_eq!(recovered.population(), 3);
            let incorrect = saved.replace("2 0 1 1 P 0\n", "1 0 1 1 P 0\n");
            assert_ne!(saved, incorrect);
            // A current tagged writer must always encode the state-specific index.
            fs::write(&serial, &incorrect).unwrap();
            assert!(Simulation::import_cpp_with_rng(&model, &serial, &rng).is_err());
            let (before, after) = incorrect.split_once(" RX1 ").unwrap();
            fs::write(
                &serial,
                format!("{before}\n{}", after.split_once('\n').unwrap().1),
            )
            .unwrap();
            let stock = Simulation::import_cpp_with_rng(&model, &serial, &rng).unwrap();
            assert_eq!(stock.snapshot(), recovered.snapshot());
        }
    }
}

#[test]
fn inclusive_mpi_cut_preserves_the_declared_period_and_default_serial_prefix() {
    let dir = Temp::case("unimolecular_reverse");
    let raw = include_str!("fixtures/rng/108-short.inp")
        .replace("nItr = 40", "nItr = 19")
        .replace("checkPoint = 17", "checkPoint = -1");
    fs::write(dir.input(), raw).unwrap();
    run(
        &dir,
        &[
            "-f",
            "short.inp",
            "-s",
            "123",
            "--export-cpp",
            "--out",
            "serial",
        ],
    );
    run(
        &dir,
        &[
            "-f",
            "short.inp",
            "-s",
            "123",
            "--export-cpp",
            "--mpi-inclusive",
            "--out",
            "inclusive",
        ],
    );
    let get = |file: &str| fs::read(dir.0.join(file)).unwrap();
    let header = fs::read_to_string(dir.0.join("inclusive/restart.dat")).unwrap();
    assert!(header.contains("numItr = 19\ncurrItr = 19\n"));
    assert!(header.contains("checkPoint = 1\n"));
    assert!(dir.0.join("inclusive/RESTARTS/restart17.dat").is_file());
    assert_eq!(
        get("serial/restart.dat"),
        get("inclusive/RESTARTS/restart18.dat")
    );
    run(
        &dir,
        &[
            "-f",
            "short.inp",
            "-r",
            "serial/restart.rsdat",
            "--mpi-inclusive",
            "--out",
            "next",
        ],
    );
    run(
        &dir,
        &[
            "-f",
            "short.inp",
            "-r",
            "next/restart.rsdat",
            "--mpi-inclusive",
            "--out",
            "final",
        ],
    );
    run(
        &dir,
        &[
            "-r",
            "inclusive/restart.dat",
            "--cpp-rng",
            "inclusive/rng_state",
            "--mpi-inclusive",
            "--export-cpp",
            "--out",
            "archive",
        ],
    );
    for file in ["next", "final"] {
        assert_eq!(
            get("inclusive/restart.rsdat"),
            get(&format!("{file}/restart.rsdat"))
        );
    }
    for file in ["final_coords.xyz", "rng_state"] {
        assert_eq!(
            get(&format!("archive/{file}")),
            get(&format!("inclusive/{file}"))
        );
    }
    for args in [
        &["--until", "19"][..],
        &["--mpi-inclusive", "--until", "20"][..],
        &["-r", "next/restart.rsdat"][..],
    ] {
        let err = dir
            .cmd()
            .args(["-f", "short.inp", "--out", "blocked"])
            .args(args)
            .output()
            .unwrap();
        assert!(!err.status.success(), "{args:?}");
        assert!(!dir.0.join("blocked").exists());
    }
}
