use super::{common::Temp, make_teams, point_origins::run_import};
use nerdss_rs::{distributed::space::Assemblies, Model, Simulation};
use std::fs;

fn setup() -> (Temp, Model) {
    let dir = Temp::case("homoTrimer");
    fs::copy("tests/fixtures/sites/homoTrimer-cycle.inp", dir.input()).unwrap();
    dir.replace("short.inp", "restartWrite = 10", "restartWrite = 5");
    let model = Model::load(dir.input()).unwrap();
    (dir, model)
}

#[test]
fn missing_rigid_input_returns_the_source_error_and_informs_every_peer() {
    let (dir, _) = setup();
    for option in ["-c", "--import-native", "--import-cpp"] {
        let errors = run_import(&dir, "unused", 4, option, "absent");
        assert!(errors.iter().all(Result::is_err));
        assert!(!errors[0].as_ref().unwrap_err().contains("rigid origin"));
        for response in &errors[1..] {
            assert!(
                response.as_ref().unwrap_err().contains("rigid origin"),
                "{response:?}"
            );
        }
        assert!(!dir.0.join("unused").exists());
    }
}

#[test]
fn bound_rigid_origin_preserves_both_endpoint_orders_through_a_manifest_restart() {
    let (dir, model) = setup();
    let mut serial =
        Simulation::with_coordinates(&model, 123, "tests/fixtures/sites/homoTrimer-cycle.txt")
            .unwrap();
    let cut = dir.0.join("cut");
    serial.run_to_with_cpp(1, &cut).unwrap();
    assert_eq!(serial.links().count(), 1);
    for (mode, option, file) in [
        ("native", "--import-native", "cut/restart.rsdat"),
        ("serial", "--import-cpp", "cut/restart.dat"),
    ] {
        for result in run_import(&dir, mode, 4, option, file) {
            result.unwrap();
        }
        let tail = format!("{mode}-tail");
        for result in run_import(&dir, &tail, 2, "-r", &format!("{mode}/restart-5/manifest")) {
            result.unwrap();
        }
        let initial = if mode == "native" {
            Simulation::restore(&model, dir.0.join(file)).unwrap()
        } else {
            Simulation::import_cpp(&model, dir.0.join(file), 123).unwrap()
        };
        let mut team = make_teams(1).remove(0);
        let mut reference =
            Assemblies::from_simulation(&model, [1; 3], &mut team, 123, Some(&initial)).unwrap();
        assert_eq!(reference.iteration(), 1);
        assert_eq!(reference.bonds().count(), 1);
        let mut releases = 0;
        for t in 2..=model.last_iteration() {
            releases += reference.step(&mut team).unwrap().releases;
            if t == 5 || t == model.last_iteration() {
                let mut expected: Vec<_> = reference.records().collect();
                expected.sort_unstable();
                for name in [mode, &tail] {
                    if name == tail && t == 5 {
                        continue;
                    }
                    let path = dir.0.join(format!("{name}/restart-{t}/manifest"));
                    let check = Assemblies::resume(&model, &path, [1; 3], &mut team).unwrap();
                    let mut saved: Vec<_> = check.records().collect();
                    saved.sort_unstable();
                    assert_eq!(check.iteration(), t);
                    assert_eq!(saved, expected, "{name} at {t}");
                }
            }
        }
        assert!(releases > 0);
    }
}

#[test]
fn added_rigid_templates_enter_once_on_the_new_owners() {
    use super::point_origins::run_import_with;
    let dir = Temp::case("hetTrimer");
    let input = include_str!("../fixtures/trimers/shared-cycle.inp");
    fs::write(dir.input(), input).unwrap();
    let template = fs::read_to_string(dir.0.join("B.mol")).unwrap();
    let (_, reaction) = input.split_once("A(a1) + B(b2) <-> ").unwrap();
    for name in ["D", "E"] {
        fs::write(
            dir.0.join(format!("{name}.mol")),
            template.replace("Name = B", &format!("Name = {name}")),
        )
        .unwrap();
        let file = format!("start molecules\n{name}:4\nend molecules\nstart reactions\nA(a1) + B(b2) <-> {reaction}");
        fs::write(dir.0.join(name), file.replace("B(", &format!("{name}("))).unwrap();
    }
    for (name, on) in [("hold", "0"), ("active", "1e7")] {
        fs::write(dir.0.join(name), format!("start reactions\nA(a1) + B(b2) <-> A(a1!1).B(b2!1)\nonRate3Dka={on}\noffRatekb=1e9\nend reactions\n")).unwrap();
    }
    let files = ["hold", "D", "active", "E"].map(|name| dir.0.join(name));
    let args = |n: usize| {
        files[..n]
            .iter()
            .flat_map(|path| ["-a".into(), path.display().to_string()])
            .collect::<Vec<_>>()
    };
    let base = Model::load(dir.input()).unwrap();
    let mut serial =
        Simulation::with_coordinates(&base, 123, "tests/fixtures/trimers/shared-both.txt").unwrap();
    serial.run_to_with_cpp(1, dir.0.join("base")).unwrap();
    let input = dir.0.join("base/restart.rsdat");
    let middle = Model::load_with_additions(dir.input(), &files[..2]).unwrap();
    let mut next = Simulation::restore(&middle, &input).unwrap();
    next.run_to_with_cpp(2, dir.0.join("middle")).unwrap();
    let full = Model::load_with_additions(dir.input(), &files).unwrap();
    for (start, cut, prefix) in [("base", 1, 0), ("middle", 2, 2)] {
        for (option, file) in [
            ("--import-native", "restart.rsdat"),
            ("--import-cpp", "restart.dat"),
        ] {
            let name = format!("{start}-{file}");
            let origin = format!("{start}/{file}");
            let run = |label: &str, ranks, how: &str, source: &str, options: &[String]| {
                let out = format!("{name}-{label}");
                for result in run_import_with(&dir, &out, ranks, how, source, options) {
                    result.unwrap();
                }
                out
            };
            let mut previous = args(prefix);
            previous.extend(["--until".into(), cut.to_string()]);
            let home = run("home", 1, option, &origin, &previous);
            let staged = run(
                "staged",
                4,
                "-r",
                &format!("{home}/restart-{cut}/manifest"),
                &args(4),
            );
            let mut edits = args(4);
            if option == "--import-cpp" && prefix == 0 {
                edits.extend(["--cpp-stage".into(), "0".into()]);
            }
            let direct = run("direct", 4, option, &origin, &edits);
            let path = |folder: &str| dir.0.join(folder).join("restart-10");
            for entry in fs::read_dir(path(&staged)).unwrap() {
                let file = entry.unwrap().file_name();
                assert_eq!(
                    fs::read(path(&staged).join(&file)).unwrap(),
                    fs::read(path(&direct).join(&file)).unwrap(),
                    "{name} {file:?}"
                );
            }
            let mut team = make_teams(1).remove(0);
            let check =
                Assemblies::resume(&full, &path(&direct).join("manifest"), [1; 3], &mut team)
                    .unwrap();
            assert_eq!(check.centers().count(), 11);
        }
    }
}

#[test]
fn elapsed_seconds_follow_point_and_rigid_shards_across_rank_counts() {
    let (rigid, model) = setup();
    let mut serial =
        Simulation::with_coordinates(&model, 123, "tests/fixtures/sites/homoTrimer-cycle.txt")
            .unwrap();
    serial.run_to_with_cpp(1, rigid.0.join("cut")).unwrap();
    let point = Temp::new();
    let base = std::path::Path::new("tests/fixtures/labeled_pair");
    fs::copy(base.join("short.inp"), point.input()).unwrap();
    fs::copy(base.join("A.mol"), point.0.join("A.mol")).unwrap();
    point.replace("short.inp", "restartWrite = 10", "restartWrite = 5");
    for (dir, file, start, end) in [
        (&point, base.join("bound.txt"), "2.4e-05", "2.9e-05"),
        (
            &rigid,
            rigid.0.join("cut/restart.dat"),
            "2.12e-05",
            "2.27e-05",
        ),
    ] {
        let old = fs::read_to_string(file).unwrap();
        let line = old
            .lines()
            .find(|s| s.starts_with("currSimTime (s)"))
            .unwrap();
        fs::write(
            dir.0.join("clock.txt"),
            old.replacen(line, "currSimTime (s) = 2e-5", 1),
        )
        .unwrap();
        for result in run_import(dir, "direct", 4, "--import-cpp", "clock.txt") {
            result.unwrap();
        }
        for result in run_import(dir, "split", 2, "-r", "direct/restart-5/manifest") {
            result.unwrap();
        }
        for (name, ranks, first) in [("direct", 4, "2e-05"), ("split", 2, start)] {
            for rank in 0..ranks {
                let table = fs::read_to_string(
                    dir.0
                        .join(format!("{name}/DATA/copy_numbers_time_{rank}.dat")),
                )
                .unwrap();
                let times: Vec<_> = table
                    .lines()
                    .skip(1)
                    .map(|s| s.split_once(',').unwrap().0)
                    .collect();
                assert_eq!(times[0], first);
                assert_eq!(times.last(), Some(&end));
            }
        }
    }
}
