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

#[test]
fn diagnostic_modes_are_part_of_the_restart_identity() {
    let dir = Temp::case("pair");
    let start = fs::canonicalize("tests/fixtures/pair/contact.txt").unwrap();
    let run = |args: &[&str], fresh: bool, success: bool| {
        let mut cmd = dir.cmd();
        cmd.args(["-f", "short.inp"]).args(args);
        if fresh {
            cmd.args(["-s", "123", "-c"]).arg(&start);
        }
        let result = cmd.output().unwrap();
        assert_eq!(
            result.status.success(),
            success,
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    };
    let a = "--debug-force-assoc";
    let d = "--debug-force-dissoc";
    run(&[a, d, "--out", "full"], true, true);
    run(&[a, d, "--until", "4", "--out", "prefix"], true, true);
    let snapshot = "prefix/restart.rsdat";
    run(&[d, a, "-r", snapshot, "--out", "continued"], false, true);
    assert_eq!(
        fs::read(dir.0.join("full/restart.rsdat")).unwrap(),
        fs::read(dir.0.join("continued/restart.rsdat")).unwrap()
    );
    for flags in [&[a][..], &[d], &[]] {
        let mut args = vec!["-r", snapshot, "--out", "wrong"];
        args.extend(flags);
        run(&args, false, false);
    }
    assert!(!dir.0.join("wrong").exists());
    for other in [a, "--inspect", "--check", "--export-cpp"] {
        run(&[a, other], false, false);
    }
    run(&[d, "--contacts", "1"], false, false);
    assert!(!dir.0.join("DATA").exists());
}

#[test]
fn forced_events_follow_the_serial_reference() {
    for (pair, expected) in [(true, "01111111111"), (false, "01010101010")] {
        let dir = Temp::case(if pair { "pair" } else { "implicit_lipid" });
        let start = if pair {
            "pair/contact.txt"
        } else {
            "implicit/cycle.txt"
        };
        if !pair {
            let model = fs::read_to_string("tests/fixtures/implicit/cycle.inp").unwrap();
            fs::write(dir.input(), model.replace("1000000000.0", "0.1")).unwrap();
        }
        let result = dir
            .cmd()
            .args(["-f", "short.inp", "-s", "123", "-c"])
            .arg(fs::canonicalize(Path::new("tests/fixtures").join(start)).unwrap())
            .args([
                "--debug-force-assoc",
                "--debug-force-dissoc",
                "--print-system-info",
            ])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let counts = fs::read_to_string(dir.0.join("DATA/copy_numbers_time.dat")).unwrap();
        let states = counts
            .lines()
            .skip(1)
            .map(|line| line.rsplit(',').next().unwrap())
            .collect::<String>();
        assert_eq!(states, expected);
        if !pair {
            let text = fs::read_to_string(dir.0.join("DATA/system_information.dat")).unwrap();
            assert_eq!(text.matches("Partner: implicit surface").count(), 5);
            assert_eq!(text.matches("Implicit sites free: 3900").count(), 6);
        }
    }
}
