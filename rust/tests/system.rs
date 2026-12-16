#[allow(dead_code)]
mod common;
use common::Temp;
use nerdss_rs::{Model, Simulation};
use std::{fs, path::Path};

fn report(s: &Simulation<'_>) -> String {
    let mut buf = Vec::new();
    s.write_system_information(&mut buf).unwrap();
    String::from_utf8(buf).unwrap()
}

#[test]
fn reciprocal_sites_and_mass_weighted_body() {
    let base = Path::new("tests/fixtures/rigid");
    let m = Model::load(base.join("box.inp")).unwrap();
    let mut s = Simulation::with_coordinates(&m, 123, base.join("crossing.txt")).unwrap();
    s.load_links(base.join("pairs.links")).unwrap();
    let text = report(&s);
    let (particles, bodies) = text.split_once("COMPLEXES").unwrap();
    assert_eq!(particles.matches("Parent complex index:").count(), 5);
    assert_eq!(particles.matches("Partner index:").count(), 4);
    assert!(particles.contains("Partner index: 2\n\t\tPartner interface index 1"));
    assert!(particles.contains("Partner index: 4\n\t\tPartner interface index 0"));
    assert_eq!(bodies.matches("Member molecules:").count(), 3);
    assert!(bodies.contains("Mass: 3\n"));
    assert!(bodies.contains("Member molecules: 2 4\n"));
    assert!(bodies.contains("Radius: 4.25\nCenter of mass coordinate: [0.0, 0.0, 0.0]"));
    assert!(bodies.contains("Dx = 2\n"));
}

#[test]
fn state_labels_and_empty_frame() {
    let file = Path::new("tests/fixtures/flat_free/states.inp");
    let m = Model::load(file).unwrap();
    let s = Simulation::new(&m, 123).unwrap();
    assert_eq!(report(&s).matches("Current state: U").count(), 12);
    let dir = Temp::new();
    fs::copy(file.with_file_name("A.mol"), dir.0.join("A.mol")).unwrap();
    fs::write(
        dir.input(),
        fs::read_to_string(file).unwrap().replace("A:12", "A:0"),
    )
    .unwrap();
    let m = Model::load(dir.input()).unwrap();
    let text = report(&Simulation::new(&m, 123).unwrap());
    assert!(text.contains("MOLECULES") && text.contains("COMPLEXES"));
    assert!(!text.contains("Index:"));
}

#[test]
fn read_only_output_on_edges_and_count_schedule() {
    let dir = Temp::new();
    let model = fs::canonicalize("tests/fixtures/rigid/box.inp").unwrap();
    let run = |args: &[&str]| {
        let result = dir.cmd().arg("-f").arg(&model).args(args).output().unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    };
    run(&["-s", "123", "--until", "7", "--out", "plain"]);
    run(&[
        "-s",
        "123",
        "--until",
        "7",
        "--out",
        "info",
        "--print-system-info",
    ]);
    run(&[
        "-r",
        "plain/restart.rsdat",
        "--until",
        "10",
        "--out",
        "resume",
        "--print-system-info",
    ]);
    for name in [
        "restart.rsdat",
        "trajectory.xyz",
        "copy_numbers_time.dat",
        "final_coords.xyz",
    ] {
        assert_eq!(
            fs::read(dir.0.join("plain").join(name)).unwrap(),
            fs::read(dir.0.join("info").join(name)).unwrap()
        );
    }
    assert!(!dir.0.join("plain/system_information.dat").exists());
    for (out, expected) in [("info", vec!["0", "5", "7"]), ("resume", vec!["7", "10"])] {
        let text = fs::read_to_string(dir.0.join(out).join("system_information.dat")).unwrap();
        assert_eq!(
            text.lines()
                .filter_map(|l| l.strip_prefix("Iteration: "))
                .collect::<Vec<_>>(),
            expected
        );
    }
    for flag in ["--inspect", "--check", "--contacts", "--print-system-info"] {
        let mut cmd = dir.cmd();
        cmd.arg("-f")
            .arg(&model)
            .args(["--print-system-info", flag]);
        if flag == "--contacts" {
            cmd.arg("1");
        }
        assert!(!cmd.output().unwrap().status.success());
    }
    assert!(!dir.0.join("DATA").exists());
}
