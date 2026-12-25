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
