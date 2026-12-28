use nerdss_rs::{Document, Model, Simulation};
mod common;
use common::Temp;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[test]
fn groove_and_previous_command_share_the_same_help() {
    let help = |exe| {
        let run = std::process::Command::new(exe)
            .arg("--help")
            .output()
            .unwrap();
        assert!(run.status.success());
        String::from_utf8(run.stdout).unwrap()
    };
    let current = help(env!("CARGO_BIN_EXE_groove"));
    assert_eq!(current, help(env!("CARGO_BIN_EXE_nerdss-rs")));
    assert!(current
        .lines()
        .take(3)
        .all(|line| line.starts_with("groove ")));
    assert!(!current.contains("nerdss-rs"));
}

#[test]
fn parent_pip2_uses_the_documented_template_and_retains_the_rate_diagnostic() {
    let parent = Path::new("../sample_inputs/clathrin_pioneer");
    let definition = |path: &str| {
        fs::read_to_string(parent.join(path))
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let pip2 = definition("pip2.mol");
    assert_eq!(
        pip2,
        definition("p.mol").replacen("Name = p", "Name = pip2", 1)
    );
    // Native restart identity includes the exact bytes of the mapped file.
    assert_eq!(
        fs::read(parent.join("pip2.mol")).unwrap(),
        fs::read(parent.join("macro/pip2.mol")).unwrap()
    );
    Model::load(parent.join("parms.inp")).unwrap();
    let err = Model::load(parent.join("parmsMacroRate.inp")).unwrap_err();
    assert!(err.contains("reaction line 184: inconsistent release rates"));
}

fn reference(name: &str) {
    let dir = Temp::case(name);
    let model = Model::load(dir.input()).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    let out = dir.0.join("out");
    sim.run_to(39, &out).unwrap();
    assert!(sim.step().is_err());
    let fixture = Path::new("tests/fixtures").join(name);
    let expected = fs::read_to_string(fixture.join("counts.csv")).unwrap();
    let actual = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
    assert_eq!(expected, actual);
    for row in fs::read_to_string(fixture.join("outputs.txt"))
        .unwrap()
        .lines()
    {
        let (file, digest) = row.split_once(' ').unwrap();
        let mut bytes = fs::read(out.join(file)).unwrap();
        if file == "system.psf" {
            // The original fixtures declare two remarks but emit three (#118).
            // Require a correct count, then compare every other byte to C++.
            let text = String::from_utf8(bytes).unwrap();
            let mut lines = text.lines().skip(2);
            assert_eq!(lines.next(), Some("       3 !NTITLE"));
            for _ in 0..3 {
                assert!(lines.next().unwrap().starts_with("REMARKS "));
            }
            assert_eq!(lines.next(), Some(""));
            assert!(lines.next().unwrap().ends_with(" !NATOM"));
            bytes = text.replacen("3 !NTITLE", "2 !NTITLE", 1).into_bytes();
        }
        let hash = bytes.iter().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
        });
        assert_eq!(format!("{hash:016x}"), digest, "{file}");
    }
    let xyz = fs::read_to_string(out.join("trajectory.xyz")).unwrap();
    let mut lines = xyz.split_inclusive('\n');
    for row in fs::read_to_string(fixture.join("frames.txt"))
        .unwrap()
        .lines()
    {
        let info: Vec<_> = row.split_whitespace().collect();
        let n = info[2].parse::<usize>().unwrap();
        if info[1] != info[2] {
            assert_eq!(
                (name, &info[..3]),
                ("create_destroy", &["39", "274", "270"][..])
            )
        }
        assert_eq!(lines.next().unwrap().trim(), info[2]);
        assert_eq!(lines.next().unwrap(), format!("iteration: {}\n", info[0]));
        let mut hash = 0xcbf29ce484222325u64;
        for _ in 0..n {
            for byte in lines.next().unwrap().bytes() {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
            }
        }
        assert_eq!(format!("{hash:016x}"), info[3], "frame {}", info[0]);
    }
    assert_eq!(lines.next(), None);
}
#[test]
fn cpp_unimolecular() {
    reference("unimolecular_reverse")
}
#[test]
fn cpp_creation_and_removal() {
    reference("create_destroy")
}

#[test]
fn restart_matches_continuous_for_both_cases() {
    for name in ["create_destroy", "unimolecular_reverse"] {
        let dir = Temp::case(name);
        let model = Model::load(dir.input()).unwrap();
        let mut full = Simulation::new(&model, 123).unwrap();
        full.run_to(39, dir.0.join("full")).unwrap();
        let mut first = Simulation::new(&model, 123).unwrap();
        first.run_to(17, dir.0.join("first")).unwrap();
        let mut second = Simulation::restore(&model, dir.0.join("first/restart.rsdat")).unwrap();
        assert_eq!(second.iteration(), 17);
        assert_eq!(first.snapshot(), second.snapshot());
        second.run_to(39, dir.0.join("second")).unwrap();
        assert_eq!(full.snapshot(), second.snapshot());
        for file in ["trajectory.xyz", "copy_numbers_time.dat"] {
            let read = |d: &str| fs::read_to_string(dir.0.join(d).join(file)).unwrap();
            let all = read("full");
            let suffix = if file == "trajectory.xyz" {
                "iteration: 20"
            } else {
                all.lines().nth(5).unwrap()
            };
            assert_eq!(
                all.split_once(suffix).unwrap().1,
                read("second").split_once(suffix).unwrap().1
            );
        }
    }
}

#[test]
fn checkpoint_rejects_truncation_foreign_model_and_legacy_format() {
    let dir = Temp::case("unimolecular_reverse");
    let m = Model::load(dir.input()).unwrap();
    let snapshot = Simulation::new(&m, 77).unwrap().snapshot();
    let path = dir.0.join("restart");
    for bad in ["legacy", "", &snapshot[..snapshot.len() - 1]] {
        fs::write(&path, bad).unwrap();
        assert!(Simulation::restore(&m, &path).is_err());
    }
    fs::write(&path, snapshot).unwrap();
    dir.replace("A.mol", "20.0", "30.0");
    let other = Model::load(dir.input()).unwrap();
    assert!(Simulation::restore(&other, &path).is_err());
}

#[test]
fn cli_split_and_overwrite_protection() {
    let dir = Temp::case("create_destroy");
    let run = |args: &[&str]| {
        dir.cmd()
            .args(["-f", "short.inp"])
            .args(args)
            .output()
            .unwrap()
    };
    assert!(run(&["-s", "123", "--until", "10"]).status.success());
    let before = fs::read(dir.0.join("DATA/restart.rsdat")).unwrap();
    assert!(!run(&["--until", "1"]).status.success());
    assert_eq!(before, fs::read(dir.0.join("DATA/restart.rsdat")).unwrap());
    assert!(run(&["-r", "DATA/restart.rsdat", "--out", "resumed"])
        .status
        .success());
    assert!(run(&["--seed", "123", "--out", "full"]).status.success());
    assert_eq!(
        fs::read(dir.0.join("resumed/restart.rsdat")).unwrap(),
        fs::read(dir.0.join("full/restart.rsdat")).unwrap()
    );
}

#[test]
fn cli_invalid_options_leave_no_outputs() {
    let dir = Temp::case("unimolecular_reverse");
    for args in [
        "-f",
        "--bad",
        "-f short.inp -s",
        "-f short.inp --seed -2",
        "-f short.inp -s 1 -r file",
        "-f short.inp --until 40",
        "-f short.inp --check --inspect",
        "-f short.inp -f other",
    ] {
        let output = dir.cmd().args(args.split_whitespace()).output().unwrap();
        assert!(
            !output.status.success() && !output.stderr.is_empty(),
            "{args}"
        );
        assert!(!dir.0.join("DATA").exists())
    }
}

#[test]
fn structural_inspection_is_not_native_support() {
    let tmp = Temp::case("mem_localization/SmallBox/FastDsol/EL");
    tmp.replace("M.mol", "0.0001", "-0.0001");
    let file = &tmp.input();
    let doc = Document::parse(&fs::read_to_string(file).unwrap()).unwrap();
    assert_eq!((doc.molecule_count(), doc.reaction_count()), (3, 3));
    assert!(Model::load(file).is_err());
}

#[test]
fn mixed_case_crlf_and_scientific_counts() {
    let d = Temp::case("unimolecular_reverse");
    d.replace("short.inp", "nItr = 40", "NITR = 3e4 # comment");
    d.replace("short.inp", "\n", "\r\n");
    assert_eq!(Model::load(d.input()).unwrap().last_iteration(), 29999);
}
#[test]
fn bad_declarations() {
    for text in [
        "start molecules\nA:1",
        "start molecules\n../A:1\nend molecules",
        "start molecules\nA:1\nA:2\nend molecules",
        "start molecules\nA:1\nend molecules\nstart reactions\nrate=2\nend reactions",
    ] {
        assert!(Document::parse(text).is_err(), "{text}");
    }
}
#[test]
fn invalid_models() {
    for (file, from, to) in [
        ("short.inp", "nItr = 40", "nItr = 0"),
        ("short.inp", "timeStep = 0.1", "timeStep = nan"),
        ("short.inp", "timeWrite = 5", "timeWrite = 0"),
        ("short.inp", "A:108", "A:0.5"),
        ("short.inp", "A:108", "Absent:1"),
        ("short.inp", "144.22", "-1"),
        ("short.inp", "rate = 20.12", "rate = -1"),
        ("short.inp", "ser~P", "ser~Q"),
        ("short.inp", "ser~U", "absent~U"),
        ("A.mol", "20.0", "inf"),
        ("A.mol", "COM ser", "COM unknown"),
        ("A.mol", "ser~U~P", "ser~U~U"),
        ("A.mol", "Name    = A", "Name=B"),
    ] {
        let dir = Temp::case("unimolecular_reverse");
        dir.replace(file, from, to);
        assert!(Model::load(dir.input()).is_err(), "accepted {to}");
    }
}
#[test]
fn state_transitions_and_conservation() {
    let dir = Temp::case("unimolecular_reverse");
    dir.replace("short.inp", "rate = 20.12", "rate = 1e12");
    dir.replace("short.inp", "rate = 10.", "rate = 0");
    dir.replace("short.inp", "timeWrite = 5", "timeWrite = 1");
    let model = Model::load(dir.input()).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    sim.run_to(3, dir.0.join("data")).unwrap();
    let output = fs::read_to_string(dir.0.join("data/copy_numbers_time.dat")).unwrap();
    assert_eq!(output.lines().count(), 5);
    for row in output.lines().skip(2) {
        assert!(row.ends_with(",0,108"))
    }
    assert_eq!(sim.population(), 108);
}
#[test]
fn zero_step_segment_has_one_frame() {
    let dir = Temp::case("create_destroy");
    let model = Model::load(dir.input()).unwrap();
    let mut sim = Simulation::new(&model, 1).unwrap();
    sim.run_to(0, dir.0.join("data")).unwrap();
    let xyz = fs::read_to_string(dir.0.join("data/trajectory.xyz")).unwrap();
    assert_eq!(xyz.lines().count(), 4);
    assert!(sim.run_to(40, dir.0.join("bad")).is_err());
    assert!(!dir.0.join("bad").exists())
}

#[test]
fn explicit_initial_states() {
    let d = Temp::case("unimolecular_reverse");
    d.replace("short.inp", "A:108", "A:3(ser~P) 4(ser~U) 2");
    let model = Model::load(d.input()).unwrap();
    let mut sim = Simulation::new(&model, 10).unwrap();
    sim.run_to(0, d.0.join("out")).unwrap();
    let text = fs::read_to_string(d.0.join("out/copy_numbers_time.dat")).unwrap();
    assert_eq!(text.lines().nth(1), Some("0,6,3"));
    d.replace("short.inp", "3(ser~P)", "3(ser~Q)");
    assert!(Model::load(d.input()).is_err());
}

#[test]
fn coordinate_input_and_output_conventions() {
    let d = Temp::case("unimolecular_reverse");
    d.replace("short.inp", "A:108", "A:1");
    d.replace("short.inp", "#    pdbWrite = 1000", "pdbWrite = 2");
    let file = d.0.join("input.pdb");
    let record = format!(
        "ATOM      1 COM    A     1    {:8.3}{:8.3}{:8.3}\n",
        1.0, -2.0, 0.0
    );
    fs::write(&file, &record).unwrap();
    let result = d
        .cmd()
        .args(["-f", "short.inp", "-c", "input.pdb", "--until", "3"])
        .output()
        .unwrap();
    assert!(result.status.success(), "{:?}", result.stderr);
    let initial = fs::read_to_string(d.0.join("DATA/initial_crds.xyz")).unwrap();
    assert_eq!(
        initial
            .lines()
            .nth(2)
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>(),
        ["A", "1.000000", "-2.000000", "0.000000"]
    );
    let pdb = fs::read_to_string(d.0.join("DATA/PDB/0.pdb")).unwrap();
    let atom = pdb.lines().nth(2).unwrap();
    assert_eq!(&atom[12..16], "COM ");
    assert_eq!(&atom[30..54], "    73.1    70.1    72.1");
    assert!(!d.0.join("DATA/PDB/1.pdb").exists());
    assert!(d.0.join("DATA/PDB/2.pdb").exists());
    assert!(d.0.join("DATA/PDB/3.pdb").exists());
    let m = Model::load(d.input()).unwrap();
    for bad in [
        "ATOM".into(),
        "END".into(),
        record.repeat(2),
        record.replace("1.000", "1e100"),
        record.replace(" A ", " B "),
    ] {
        fs::write(&file, bad).unwrap();
        assert!(Simulation::with_coordinates(&m, 123, &file).is_err());
    }
}

#[test]
fn rigid_motion_stays_in_box() {
    let d = Temp::case("unimolecular_reverse");
    d.replace("short.inp", "A:108", "A:5");
    d.replace("short.inp", "144.22", "6");
    d.replace("short.inp", "trajWrite = 10", "trajWrite = 1");
    d.replace("A.mol", "[0,0,0]", "[1,1,1]");
    d.replace("A.mol", "ser       0.0000", "ser       2.0000");
    let model = Model::load(d.input()).unwrap();
    Simulation::new(&model, 22)
        .unwrap()
        .run_to(39, d.0.join("out"))
        .unwrap();
    let xyz = fs::read_to_string(d.0.join("out/trajectory.xyz")).unwrap();
    let parse = |line: &str| {
        line.split_whitespace()
            .skip(1)
            .map(|s| s.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
    };
    let mut lines = xyz.lines();
    for i in 0..40 {
        assert_eq!(lines.next(), Some("10"));
        assert_eq!(lines.next().unwrap(), format!("iteration: {i}"));
        for _ in 0..5 {
            let a = parse(lines.next().unwrap());
            let b = parse(lines.next().unwrap());
            assert!(a.iter().chain(&b).all(|x| x.abs() <= 3.));
            let separation = a
                .iter()
                .zip(&b)
                .map(|(x, y)| (x - y).powi(2))
                .sum::<f64>()
                .sqrt();
            assert!((separation - 2.).abs() < 2e-6)
        }
    }
}

#[test]
fn validation_inventory() {
    fn inputs(path: &Path, list: &mut Vec<PathBuf>) {
        for file in fs::read_dir(path).unwrap() {
            let file = file.unwrap();
            if file.file_name() == ".ipynb_checkpoints" {
                continue;
            }
            if file.file_type().unwrap().is_dir() {
                inputs(&file.path(), list)
            } else if file.path().extension().is_some_and(|e| e == "inp") {
                list.push(file.path())
            }
        }
    }
    let mut files = vec![];
    let suite = Path::new("../sample_inputs/VALIDATE_SUITE");
    inputs(suite, &mut files);
    files.sort();
    let mut expected = include_str!("fixtures/inventory/validation.tsv")
        .lines()
        .skip(1);
    for path in files {
        let relative = path.strip_prefix(suite).unwrap();
        let row = expected
            .next()
            .unwrap_or_else(|| panic!("unlisted input {}", relative.display()));
        let mut fields = row.splitn(4, '\t');
        assert_eq!(
            Path::new(fields.next().unwrap()),
            relative,
            "inventory mismatch"
        );
        let doc = Document::parse(&fs::read_to_string(&path).unwrap())
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(
            doc.molecule_count(),
            fields.next().unwrap().parse::<usize>().unwrap(),
            "{path:?}"
        );
        assert_eq!(
            doc.reaction_count(),
            fields.next().unwrap().parse::<usize>().unwrap(),
            "{path:?}"
        );
        let result = match Model::load(&path) {
            Ok(_) => "ok".to_owned(),
            Err(message) => message.replace(&format!("{}/", suite.display()), ""),
        };
        assert_eq!(result, fields.next().unwrap(), "{path:?}");
    }
    assert_eq!(expected.next(), None, "missing input from validation suite");
}

#[test]
#[ignore = "submit rust/pbs/validation.pbs for multi-seed statistics"]
fn ensemble() {
    // 128 independent streams. The gates are six standard errors of the
    // analytical ensemble means. Use elevated rates to observe both states.
    let seeds = 128;
    let steps = 200;
    let d = Temp::case("unimolecular_reverse");
    d.replace("short.inp", "nItr = 40", "nItr = 201");
    d.replace("short.inp", "rate = 20.12", "rate = 200000");
    d.replace("short.inp", "rate = 10.", "rate = 100000");
    d.replace("short.inp", "timeWrite = 5", "timeWrite = 200");
    d.replace("short.inp", "trajWrite = 10", "trajWrite = 200");
    let model = Model::load(d.input()).unwrap();
    let mut total = 0.;
    for seed in 1..=seeds {
        let mut sim = Simulation::new(&model, seed).unwrap();
        let out = d.0.join(seed.to_string());
        sim.run_to(steps, &out).unwrap();
        assert_eq!(sim.population(), 108);
        let csv = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
        total += csv
            .lines()
            .last()
            .unwrap()
            .split(',')
            .next_back()
            .unwrap()
            .parse::<f64>()
            .unwrap();
    }
    let a = 1. - (-0.02f64).exp();
    let b = 1. - (-0.01f64).exp();
    let expected = a / (a + b) * (1. - (1. - a - b).powi(steps as i32));
    let n = f64::from(seeds) * 108.;
    let observed = total / n;
    println!("state fraction {observed}, expected {expected}");
    assert!((observed - expected).abs() < 6. * (expected * (1. - expected) / n).sqrt());
    let d = Temp::case("create_destroy");
    d.replace("short.inp", "nItr = 40", "nItr = 201");
    let model = Model::load(d.input()).unwrap();
    let mut total = 0.;
    for seed in 1..=seeds {
        let mut sim = Simulation::new(&model, seed).unwrap();
        for _ in 0..steps {
            sim.step().unwrap()
        }
        total += (sim.population() - 1) as f64;
    }
    let observed = total / f64::from(seeds);
    let survival = (-0.0005f64).exp();
    let expected = 3.011 * (1. - survival.powi(steps as i32)) / (1. - survival);
    println!("source population {observed}, expected {expected}");
    assert!((observed - expected).abs() < 6. * (expected / f64::from(seeds)).sqrt());
}

#[test]
fn cpp_import_reseeds_and_can_resume_natively() {
    let d = Temp::case("unimolecular_reverse");
    d.replace("short.inp", "A:108", "A:1");
    d.replace("short.inp", "nItr = 40", "nItr = 43");
    let m = Model::load(d.input()).unwrap();
    let file = Path::new("tests/fixtures/unimolecular_reverse/one-particle.txt");
    let mut a = Simulation::import_cpp(&m, file, 321).unwrap();
    let b = Simulation::import_cpp(&m, file, 322).unwrap();
    assert_eq!(a.iteration(), 39);
    assert_eq!(a.population(), 1);
    assert_ne!(a.snapshot(), b.snapshot());
    a.run_to(40, d.0.join("first")).unwrap();
    let xyz = fs::read_to_string(d.0.join("first/initial_crds.xyz")).unwrap();
    assert_eq!(
        xyz.lines().nth(2),
        Some("   A    52.199466    11.050268   -50.331665")
    );
    let mut resumed = Simulation::restore(&m, d.0.join("first/restart.rsdat")).unwrap();
    a.step().unwrap();
    resumed.step().unwrap();
    assert_eq!(a.snapshot(), resumed.snapshot());
    let original = fs::read_to_string(file).unwrap();
    for bad in [
        original.replace("0 0 0 0 U 0", "0 0 0 0 U 1"),
        original.replace("currItr = 39", "currItr = 43"),
        original.replace("0 A\n", "0 Unknown\n"),
        original[..original.len() / 2].to_owned(),
    ] {
        let path = d.0.join("bad");
        fs::write(&path, bad).unwrap();
        assert!(Simulation::import_cpp(&m, path, 1).is_err());
    }
}

#[test]
fn empty_population_can_restart() {
    let d = Temp::case("create_destroy");
    d.replace("short.inp", "Phos:1", "Phos:0");
    d.replace("short.inp", "onRate3Dka = 0.01", "onRate3Dka = 0");
    let model = Model::load(d.input()).unwrap();
    let mut sim = Simulation::new(&model, 13).unwrap();
    sim.run_to(7, d.0.join("run")).unwrap();
    let mut resumed = Simulation::restore(&model, d.0.join("run/restart.rsdat")).unwrap();
    resumed.step().unwrap();
    assert_eq!(resumed.population(), 0);
    assert_eq!(
        fs::read_to_string(d.0.join("run/trajectory.xyz")).unwrap(),
        "0\niteration: 0\n0\niteration: 7\n"
    );
}

#[test]
fn cluster_switch_only_selects_a_surface_sweep() {
    let original = Temp::case("pair");
    let model = Model::load(original.input()).unwrap();
    let mut baseline = Simulation::new(&model, 123).unwrap();
    baseline.step().unwrap();
    for setting in ["false", "0", "true", "1", "unrecognized"] {
        let tmp = Temp::case("pair");
        tmp.replace(
            "short.inp",
            "start parameters",
            &format!("start parameters\n    clusterOverlapCheck = {setting}"),
        );
        let parsed = Model::load(tmp.input());
        if setting != "unrecognized" {
            let model = parsed.unwrap();
            let mut sim = Simulation::new(&model, 123).unwrap();
            sim.step().unwrap();
            // Model input bytes differ, so skip the checksum and fingerprint.
            let payload = |s: &Simulation<'_>| {
                s.snapshot()
                    .split_once('\n')
                    .unwrap()
                    .1
                    .split_once(' ')
                    .unwrap()
                    .1
                    .to_owned()
            };
            assert_eq!(payload(&sim), payload(&baseline));
        } else {
            assert!(parsed.is_err());
        }
    }
    for case in ["implicit_lipid", "sphere"] {
        let tmp = Temp::case(case);
        let off = Model::load(tmp.input()).unwrap();
        tmp.replace(
            "short.inp",
            "start parameters",
            "start parameters\n    clusterOverlapCheck = true",
        );
        let on = Model::load(tmp.input()).unwrap();
        let run = |model: &Model, dest: &str| {
            let mut sim = Simulation::new(model, 123).unwrap();
            let out = tmp.0.join(dest);
            sim.run_to(7, &out).unwrap();
            let mut restored = Simulation::restore(model, out.join("restart.rsdat")).unwrap();
            sim.step().unwrap();
            restored.step().unwrap();
            assert_eq!(sim.snapshot(), restored.snapshot());
        };
        run(&off, "off");
        run(&on, "on");
        for file in ["trajectory.xyz", "copy_numbers_time.dat"] {
            assert_eq!(
                fs::read(tmp.0.join("on").join(file)).unwrap(),
                fs::read(tmp.0.join("off").join(file)).unwrap()
            );
        }
    }
    let tmp = Temp::case("bimolecular_reversible/rev_2D");
    tmp.replace(
        "short.inp",
        "start parameters",
        "start parameters\n    clusterOverlapCheck = true",
    );
    let model = Model::load(tmp.input()).unwrap();
    let mut clustered = Simulation::new(&model, 123).unwrap();
    clustered.run_to(1, tmp.0.join("cluster")).unwrap();
    let mut restored = Simulation::restore(&model, tmp.0.join("cluster/restart.rsdat")).unwrap();
    clustered.step().unwrap();
    restored.step().unwrap();
    assert_eq!(clustered.snapshot(), restored.snapshot());
}

mod independent {
    use super::*;

    fn setup(name: &str) -> Temp {
        let tmp = Temp::case("create_destroy");
        fs::copy(
            format!("tests/fixtures/independent/{name}.inp"),
            tmp.input(),
        )
        .unwrap();
        tmp
    }

    fn hash(bytes: &[u8]) -> String {
        let value = bytes.iter().fold(0xcbf29ce484222325u64, |h, &b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        format!("{value:016x}")
    }

    #[test]
    fn independent_observables_preserve_signed_counts_and_vacancy_order() {
        for shared in [true, false] {
            let tmp = setup("growth");
            let (source, sink) = if shared {
                ("copies", "copies")
            } else {
                ("made", "lost")
            };
            for (rule, name) in [("NULL  -> A(ser)", source), ("A(ser) -> NULL", sink)] {
                tmp.replace(
                    "short.inp",
                    rule,
                    &format!("{rule}\n    observeLabel = {name}"),
                );
            }
            let model = Model::load(tmp.input()).unwrap();
            let mut full = Simulation::new(&model, 1).unwrap();
            assert!(full.snapshot().starts_with("NERDSS-RS 36 "));
            let mut first = full.clone();
            full.run_to(10, tmp.0.join("full")).unwrap();
            first.run_to_with_cpp(7, tmp.0.join("first")).unwrap();
            let record = tmp.0.join("first/restart.dat");
            let imported =
                || Simulation::import_cpp_with_rng(&model, &record, tmp.0.join("first/rng_state"));
            let mut decoded = imported().unwrap();
            assert_eq!(decoded.snapshot(), first.snapshot());
            let mut split = Simulation::restore(&model, tmp.0.join("first/restart.rsdat")).unwrap();
            decoded.run_to(10, tmp.0.join("import")).unwrap();
            split.run_to(10, tmp.0.join("last")).unwrap();
            assert_eq!(decoded.snapshot(), full.snapshot());
            assert_eq!(split.snapshot(), full.snapshot());
            let read = |part: &str| {
                fs::read_to_string(tmp.0.join(part).join("observables_time.dat")).unwrap()
            };
            let data = read("full");
            if shared {
                assert!(data.starts_with("Time (s),copies\n0,0\n5e-07,44\n"));
                assert!(data.ends_with("5e-06,149\n"));
            } else {
                assert!(data.starts_with("Time (s),lost,made\n5e-07,24,44\n"));
                assert!(read("last").starts_with("Time (s),lost,made\n3.5e-06,-6,147\n"));
            }
            assert_eq!(read("last"), read("import"));
            let text = fs::read_to_string(&record).unwrap();
            let invalid = text.replacen(&format!("1 {source}\n"), "1 incorrect\n", 1);
            assert_ne!(invalid, text);
            fs::write(&record, invalid).unwrap();
            assert!(imported().is_err());
        }
    }

    #[test]
    fn source_sink_trace_and_restart_at_every_step() {
        for name in ["zero", "reuse", "growth"] {
            let tmp = setup(name);
            let model = Model::load(tmp.input()).unwrap();
            let mut full = Simulation::new(&model, 123).unwrap();
            let mut split = full.clone();
            let out = tmp.0.join("out");
            full.run_to(model.last_iteration(), &out).unwrap();
            let text =
                fs::read_to_string(format!("tests/fixtures/independent/{name}.trace")).unwrap();
            let mut reference = text.lines();
            let counts = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
            let mut actual = counts.lines();
            let xyz = fs::read_to_string(out.join("trajectory.xyz")).unwrap();
            let mut rows = xyz.split_inclusive('\n');
            assert_eq!(reference.next(), actual.next());
            let path = tmp.0.join("resume");
            for step in 0..=model.last_iteration() {
                let [i, count, original_header, frame, rng]: [&str; 5] = reference
                    .next()
                    .unwrap()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap();
                assert_eq!(i, step.to_string());
                assert_eq!(actual.next(), Some(count));
                if step != 0 {
                    split.step().unwrap();
                    let state = fs::read(out.join(format!("RESTARTS/rng_state{step}"))).unwrap();
                    assert_eq!(state.len(), 5000);
                    assert_eq!(hash(&state), rng);
                }
                let length = split.population() * 2;
                assert_eq!(rows.next().unwrap().trim(), length.to_string());
                let body = rows.by_ref().take(length + 1).collect::<String>();
                let serial = format!("{original_header}\n{body}");
                assert_eq!(hash(serial.as_bytes()), frame, "{name} step {step}");
                let snapshot = split.snapshot();
                fs::write(&path, &snapshot).unwrap();
                split = Simulation::restore(&model, &path).unwrap();
                assert_eq!(split.snapshot(), snapshot);
            }
            assert!(reference.next().is_none() && actual.next().is_none() && rows.next().is_none());
            assert_eq!(split.snapshot(), full.snapshot());
            assert_eq!(full.snapshot().starts_with("NERDSS-RS 12 "), name != "zero");
        }
    }

    #[test]
    fn independent_serial_exchange_preserves_retired_ids_and_future_births() {
        for name in ["reuse", "growth", "zero"] {
            let tmp = setup(name);
            let model = Model::load(tmp.input()).unwrap();
            let mut full = Simulation::new(&model, 123).unwrap();
            let end = model.last_iteration();
            let dir = tmp.0.join("direct");
            full.run_to_with_cpp(end, &dir).unwrap();
            for step in 1..=end {
                let out = dir.join("RESTARTS");
                let mut decoded = Simulation::import_cpp_with_rng(
                    &model,
                    out.join(format!("restart{step}.dat")),
                    out.join(format!("rng_state{step}")),
                )
                .unwrap();
                while decoded.iteration() < end {
                    decoded.step().unwrap();
                }
                assert_eq!(decoded.snapshot(), full.snapshot(), "{name} step {step}");
            }
        }
    }

    #[test]
    fn independent_empty_exchange_does_not_reissue_the_last_retired_id() {
        let tmp = setup("reuse");
        tmp.replace("short.inp", "A:24", "A:1");
        tmp.replace("short.inp", "Phos:1", "");
        tmp.replace("short.inp", "0.024", "0.001");
        tmp.replace("short.inp", "100000   # s-1", "1000000000   # s-1");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        let out = tmp.0.join("out");
        sim.run_to_with_cpp(1, &out).unwrap();
        assert_eq!(sim.population(), 0);
        let mut resumed =
            Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        assert_eq!(sim.snapshot(), resumed.snapshot());
        let mut born = false;
        while sim.iteration() < model.last_iteration() {
            sim.step().unwrap();
            resumed.step().unwrap();
            assert_eq!(sim.snapshot(), resumed.snapshot());
            for (id, _) in sim.particle_centers() {
                assert!(id.0 > 0);
                born = true;
            }
        }
        assert!(born);
    }

    #[test]
    fn independent_exchange_checks_order_against_the_removable_type_list() {
        let tmp = setup("reuse");
        let model = Model::load(tmp.input()).unwrap();
        let dir = tmp.0.join("out");
        let mut trial = Simulation::new(&model, 123).unwrap();
        trial.run_to_with_cpp(3, &dir).unwrap();
        let record = dir.join("restart.dat");
        let text = fs::read_to_string(&record).unwrap();
        let raw = text.split_once(" RX1 ").unwrap().1.lines().next().unwrap();
        let (_, body) = raw.split_once(' ').unwrap();
        let (ids, order) = body.split_once(" RO1 ").unwrap();
        let verify = |data: &str, expected: &str| {
            let sum = u64::from_str_radix(&hash(data.as_bytes()), 16).unwrap();
            fs::write(&record, text.replace(raw, &format!("{sum} {data}"))).unwrap();
            let error = Simulation::import_cpp(&model, &record, 123).err().unwrap();
            assert!(error.contains(expected), "{error}");
        };
        let mut sequence: Vec<_> = order.split_whitespace().collect();
        sequence.swap(1, 2);
        verify(&format!("{ids} RO1 {}", sequence.join(" ")), "RO1 order");
        sequence[2] = sequence[1];
        verify(&format!("{ids} RO1 {}", sequence.join(" ")), "RO1 slot");
        let mut live: Vec<_> = ids.split_whitespace().collect();
        live[4] = live[3];
        verify(&live.join(" "), "RX1 live ID");
        // Older data with IDs but no global interleaving remains readable.
        let sum = u64::from_str_radix(&hash(ids.as_bytes()), 16).unwrap();
        fs::write(&record, text.replace(raw, &format!("{sum} {ids}"))).unwrap();
        let loaded = Simulation::import_cpp(&model, &record, 123).unwrap();
        assert!(trial.particle_centers().eq(loaded.particle_centers()));
    }

    #[test]
    fn serial_removal_pools_resume_through_a_second_native_split() {
        for (name, start) in [("reuse", 3), ("growth", 1), ("zero", 2)] {
            let tmp = setup(name);
            let model = Model::load(tmp.input()).unwrap();
            let fixtures = Path::new("tests/fixtures/independent");
            let serial = fixtures.join(format!("{name}-restart{start}.txt"));
            let stream = fixtures.join(format!("{name}-rng{start}.bin"));
            let mut imported = Simulation::import_cpp_with_rng(&model, serial, stream).unwrap();
            assert_eq!(imported.iteration(), start);
            assert_eq!(
                imported.snapshot().starts_with("NERDSS-RS 12 "),
                name != "zero"
            );
            let saved = tmp.0.join("second.rsdat");
            let mut full = Simulation::new(&model, 123).unwrap();
            let out = tmp.0.join("full");
            full.run_to(model.last_iteration(), &out).unwrap();
            let trace = fs::read_to_string(fixtures.join(format!("{name}.trace"))).unwrap();
            let mut again = imported.clone();
            let dir = tmp.0.join("serial");
            imported.run_to(model.last_iteration(), &dir).unwrap();
            let xyz = fs::read_to_string(dir.join("trajectory.xyz")).unwrap();
            let mut rows = xyz.split_inclusive('\n');
            let counts = fs::read_to_string(dir.join("copy_numbers_time.dat")).unwrap();
            let mut numbers = counts.lines().skip(1);
            for line in trace.lines().skip(1 + start as usize) {
                let [i, count, header, frame, rng]: [&str; 5] = line
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap();
                assert_eq!(numbers.next(), Some(count));
                let n = rows.next().unwrap().trim().parse::<usize>().unwrap();
                let body = rows.by_ref().take(n + 1).collect::<String>();
                assert_eq!(
                    hash(format!("{header}\n{body}").as_bytes()),
                    frame,
                    "{name} step {i}"
                );
                if i != start.to_string() {
                    again.step().unwrap();
                    let bytes = fs::read(dir.join(format!("RESTARTS/rng_state{i}"))).unwrap();
                    assert_eq!(hash(&bytes), rng, "{name} step {i}");
                }
                fs::write(&saved, again.snapshot()).unwrap();
                again = Simulation::restore(&model, &saved).unwrap();
            }
            assert!(rows.next().is_none() && numbers.next().is_none());
            assert_eq!(again.snapshot(), imported.snapshot());
            for file in ["final_coords.xyz", "rng_state"] {
                assert_eq!(
                    fs::read(dir.join(file)).unwrap(),
                    fs::read(out.join(file)).unwrap(),
                    "{name} {file}"
                );
            }
        }
    }

    #[test]
    fn serial_removal_pool_corruption_is_rejected() {
        let tmp = setup("reuse");
        let model = Model::load(tmp.input()).unwrap();
        let serial = fs::read_to_string("tests/fixtures/independent/reuse-restart3.txt").unwrap();
        let target = tmp.0.join("corrupt.txt");
        let needle = "\n38 0 2 3 4 6 ";
        assert_eq!(serial.matches(needle).count(), 1);
        for replacement in [
            "38 0 0 3 4 6",
            "38 0 24 3 4 6",
            "38 99 2 3 4 6",
            "37 0 2 3 4 6",
            "37 0 3 4 6",
            "38 x 2 3 4 6",
        ] {
            fs::write(
                &target,
                serial.replace(needle, &format!("\n{replacement} ")),
            )
            .unwrap();
            let err = Simulation::import_cpp(&model, &target, 123).err().unwrap();
            assert!(
                err.contains("monomer list") || err.contains("invalid index"),
                "{err}"
            );
        }
    }

    #[test]
    fn reject_corrupt_removal_orders_with_valid_checksums() {
        let tmp = setup("growth");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        sim.step().unwrap();
        let snapshot = sim.snapshot();
        assert!(snapshot.starts_with("NERDSS-RS 12 "));
        let (_, body) = snapshot.split_once('\n').unwrap();
        let (prefix, order) = body.trim_end().rsplit_once('\n').unwrap();
        let mut slots = order.split_whitespace().collect::<Vec<_>>();
        assert_eq!(slots.len(), sim.population());
        let path = tmp.0.join("bad");
        let invalid = |order: &str| {
            let payload = format!("{prefix}\n{order}\n");
            let digest = hash(payload.as_bytes());
            fs::write(&path, format!("NERDSS-RS 12 {digest}\n{payload}")).unwrap();
            assert!(Simulation::restore(&model, &path).is_err());
        };
        invalid(&slots[1..].join(" "));
        invalid(&format!("{order} 0"));
        invalid(
            &(0..sim.population())
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join(" "),
        );
        slots[0] = slots[1];
        invalid(&slots.join(" "));
        slots[0] = "9999";
        invalid(&slots.join(" "));
    }

    #[test]
    fn failed_birth_keeps_the_stream_ids_and_population() {
        let tmp = Temp::case("create_destroy");
        tmp.replace("A.mol", "ser       0.0000", "ser       5000.0000");
        tmp.replace("short.inp", "A(ser) -> NULL", "Phos(de) -> NULL");
        tmp.replace("short.inp", "onRate3Dka = 1000", "onRate3Dka = 1e12");
        tmp.replace("short.inp", "onRate3Dka = 0.01", "onRate3Dka = 0.05");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        let before = sim.snapshot();
        assert!(sim.step().unwrap_err().contains("failed to place A"));
        assert_eq!(before, sim.snapshot());
    }

    #[test]
    fn repeated_compaction_and_empty_tail() {
        let tmp = setup("zero");
        tmp.replace("short.inp", "onRate3Dka = 0   # s-1", "onRate3Dka = 350000");
        let model = Model::load(tmp.input()).unwrap();
        let mut full = Simulation::new(&model, 123).unwrap();
        let mut split = full.clone();
        let file = tmp.0.join("restart");
        let mut retired = std::collections::BTreeSet::new();
        for _ in 0..10 {
            let before = full
                .particle_ids()
                .collect::<std::collections::BTreeSet<_>>();
            full.step().unwrap();
            split.step().unwrap();
            let after = full
                .particle_ids()
                .collect::<std::collections::BTreeSet<_>>();
            assert_eq!(after.len(), full.population());
            assert!(after.is_disjoint(&retired));
            retired.extend(before.difference(&after).copied());
            assert!(after.contains(&nerdss_rs::ParticleId(24)));
            fs::write(&file, split.snapshot()).unwrap();
            split = Simulation::restore(&model, &file).unwrap();
            assert_eq!(split.snapshot(), full.snapshot());
        }
        assert!(retired.len() > 12);
    }
}

#[test]
fn serial_array_spellings_preserve_the_simulated_state() {
    for (case, population) in [
        ("unimolecular_reverse", None),
        ("pair", None),
        ("hexamer", Some(("hex : 1000", "hex : 3"))),
        ("implicit_lipid", Some(("B  : 200", "B  : 3"))),
        ("sphere", Some(("A  : 500", "A  : 3"))),
    ] {
        let dir = Temp::case(case);
        if let Some((before, after)) = population {
            dir.replace("short.inp", before, after);
        }
        let original = Model::load(dir.input()).unwrap();
        for entry in fs::read_dir(&dir.0).unwrap() {
            let path = entry.unwrap().path();
            let text = fs::read_to_string(&path).unwrap();
            let alternate = text
                .replace('[', "(")
                .replace(']', ")")
                .replace("M_PI", "pI")
                .replace("0,0,1", "-0.0, 0.0, 1e0");
            fs::write(path, alternate).unwrap();
        }
        let alternate = Model::load(dir.input()).unwrap();
        let mut a = Simulation::new(&original, 123).unwrap();
        let mut b = Simulation::new(&alternate, 123).unwrap();
        for step in 0..=5 {
            if step != 0 {
                a.step().unwrap();
                b.step().unwrap();
            }
            let saved = a.snapshot();
            let changed = b.snapshot();
            // Input fingerprint and payload checksum include the spelling.
            assert_ne!(saved, changed);
            assert!(
                saved
                    .split_whitespace()
                    .skip(4)
                    .eq(changed.split_whitespace().skip(4)),
                "{case} at {step}"
            );
        }
    }
}

#[test]
fn malformed_serial_arrays_fail_before_output() {
    for (file, from, to) in [
        ("short.inp", "[939.993,939.993,939.993]", "(939,939,939]"),
        ("short.inp", "[939.993,939.993,939.993]", "(939,939,939,)"),
        ("short.inp", "[0,0,1]", "[0,0,1junk]"),
        ("short.inp", "[0,0,1]", "[0,0,nan]"),
        ("short.inp", "[nan,nan,nan,nan,nan]", "(nan,nan,nan,nan)"),
        ("short.inp", "[nan,nan,nan,nan,nan]", "[nan,nan,nan,nan,pi]"),
        ("A.mol", "[20.0,20.0,20.0]", "(nan,nan,nan)"),
        ("A.mol", "[20.0,20.0,20.0]", "(-1,-1,-1)"),
        ("A.mol", "[20.0,20.0,20.0]", "((20,20,20))"),
    ] {
        let dir = Temp::case("pair");
        dir.replace(file, from, to);
        assert!(
            !dir.cmd()
                .args(["-f", "short.inp"])
                .output()
                .unwrap()
                .status
                .success(),
            "{to}"
        );
        assert!(!dir.0.join("DATA").exists());
    }
}

#[test]
fn initial_count_group_separators_are_not_empty_counts() {
    for groups in [
        ",1(ser~U)",
        "1(ser~U),",
        "1(ser~U),,2(ser~P)",
        "1(ser~U),(ser~P)",
        "1,2(ser~U)",
        "1(ser~U),2(ser~Q)",
        "1(ser~P,ser~U)",
        "1(ser~U,)",
        "1(ser~P),2(ser~pp)",
    ] {
        let d = Temp::case("unimolecular_reverse");
        d.replace("short.inp", "A:108", &format!("A:{groups}"));
        assert!(Model::load(d.input()).is_err(), "{groups}");
    }
}

#[test]
fn reversed_rigid_sources_keep_the_active_body_across_both_formats() {
    let dir = Temp::new();
    let inputs = Path::new("../sample_inputs/gagLatticeRemodeling/1-initialAssemblyInSolution");
    let rename = |s: String| s.replace("gag", "B").replace("pol", "D");
    for (old, new) in [("IL", "IL"), ("gag", "B"), ("pol", "D")] {
        let definition = fs::read_to_string(inputs.join(format!("{old}.mol"))).unwrap();
        fs::write(dir.0.join(format!("{new}.mol")), rename(definition)).unwrap();
    }
    let base = rename(fs::read_to_string(inputs.join("parm.inp")).unwrap());
    let (header, rules) = base.split_once("start reactions").unwrap();
    let (_, pairs) = rules.split_once("### B+IL").unwrap();
    let source =
        |kind: &str, rate: &str| format!("0 -> {kind}(mem,hom,hx1,hx2,ref)\nonRate3Dka = {rate}\n");
    let load = |a: &str, b: &str| {
        fs::write(
            dir.input(),
            format!("{header}start reactions\n{a}{b}{pairs}"),
        )
        .unwrap();
        Model::load(dir.input())
    };
    assert!(load(&source("D", "1"), &source("D", "0")).is_err());
    for (active, first, second) in [(2, "0.32", "0"), (1, "0", "0.32")] {
        let model = load(&source("D", first), &source("B", second)).unwrap();
        let mut run = Simulation::new(&model, 123).unwrap();
        let out = dir.0.join(format!("active{active}"));
        run.run_to_with_cpp(5, &out).unwrap();
        assert!(run.population() > 2);
        let kinds = |sim: &Simulation<'_>| {
            sim.snapshot()
                .lines()
                .skip(3)
                .take(sim.population())
                .map(|row| {
                    row.split_whitespace()
                        .nth(1)
                        .unwrap()
                        .parse::<usize>()
                        .unwrap()
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(kinds(&run)[..2], [1, 2]);
        assert!(kinds(&run)[2..].iter().all(|&k| k == active));
        let mut native = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
        let mut serial =
            Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        for _ in 0..3 {
            run.step().unwrap();
            native.step().unwrap();
            serial.step().unwrap();
            assert_eq!(native.snapshot(), run.snapshot());
            assert_eq!(kinds(&serial), kinds(&run));
            assert!(run.particle_ids().eq(serial.particle_ids()));
        }
    }
}

#[test]
fn serial_multisite_and_rod_membrane_exchange() {
    for (path, version) in [
        ("clathrin_coat/flat_clat.dir/parms_rev.inp", 7),
        ("membrane_rev_localization/SmallBox/FastDsol/parms.inp", 9),
        ("VALIDATE_SUITE/clock_model/clock_model.inp", 4),
        ("genetic_oscillator/clock_model.inp", 4),
        ("enzyme/parms_clat_enzyme.inp", 19),
        (
            "gagLatticeRemodeling/1-initialAssemblyInSolution/parm.inp",
            20,
        ),
        ("gagsphere/parms.inp", 21),
    ] {
        let tmp = Temp::new();
        let model = Model::load(Path::new("../sample_inputs").join(path))
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        let out = tmp.0.join("exchange");
        sim.run_to_with_cpp(1, &out).unwrap();
        assert!(sim.snapshot().starts_with(&format!("NERDSS-RS {version} ")));
        let mut resumed =
            Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        let direct = tmp.0.join("direct");
        let reload = tmp.0.join("reload");
        sim.run_to_with_cpp(2, &direct).unwrap();
        resumed.run_to_with_cpp(2, &reload).unwrap();
        for name in ["final_coords.xyz", "rng_state"] {
            assert!(
                fs::read(direct.join(name)).unwrap() == fs::read(reload.join(name)).unwrap(),
                "{path} {name}"
            );
        }
    }
}

#[test]
fn free_gui_models_keep_empty_transition_tables_across_native_restarts() {
    for boundary in ["WaterBox = [100,100,100]", "isSphere = true\nsphereR = 100"] {
        let dir = Temp::new();
        fs::write(
            dir.input(),
            format!(
                "start parameters
nItr = 11
timeStep = 0.1
timeWrite = 1
trajWrite = 1
transitionWrite = 5
restartWrite = 100
scaleMaxDisplace = 100
overlapSepLimit = 0.1
clusterOverlapCheck = False
end parameters
start boundaries
{boundary}
end boundaries
start molecules
A : 12
end molecules
start reactions
end reactions
"
            ),
        )
        .unwrap();
        fs::write(
            dir.0.join("A.mol"),
            "Name = A
checkOverlap = True
countTransition = True
transitionMatrixSize = 2
D = [10,10,10]
Dr = [0.1,0.1,0.1]
COM 0 0 0
s 0 0 0
bonds = 1
com s
",
        )
        .unwrap();
        let model = Model::load(dir.input()).unwrap();
        assert!(!model.uses_assembly());
        let mut sim = Simulation::new(&model, 207).unwrap();
        let cpp = dir.0.join("cpp");
        sim.clone().run_to_with_cpp(4, &cpp).unwrap();
        sim.run_to(4, dir.0.join("prefix")).unwrap();
        let imported =
            Simulation::import_cpp_with_rng(&model, cpp.join("restart.dat"), cpp.join("rng_state"))
                .unwrap();
        assert_eq!(imported.snapshot(), sim.snapshot());
        let mut resumed = Simulation::restore(&model, dir.0.join("prefix/restart.rsdat")).unwrap();
        let out = dir.0.join("suffix");
        resumed.run_to(10, &out).unwrap();
        let mut full = Simulation::new(&model, 207).unwrap();
        full.run_to(10, dir.0.join("full")).unwrap();
        assert_eq!(full.snapshot(), resumed.snapshot());
        let rows = fs::read_to_string(out.join("transition_matrix_time.dat")).unwrap();
        let blocks: Vec<_> = rows.split("time: ").skip(1).collect();
        assert_eq!(blocks.len(), 3);
        for block in blocks {
            assert_eq!(block.split_once('\n').unwrap().1,"transition matrix for each mol type: \nA\n 0 0\n 0 0\nlifetime for each mol type: \nA\nsize of the cluster:1\n\nsize of the cluster:2\n\n");
        }
        dir.replace("short.inp", "end reactions", "A(s) -> A(s)\nend reactions");
        assert!(Model::load(dir.input()).is_err());
    }
}

#[test]
fn independent_gui_rules_use_the_supplied_schedule_and_population() {
    for case in ["source", "sink", "state/switch"] {
        let model = Model::load(format!("tests/fixtures/gui/{case}.inp")).unwrap();
        assert!(!model.uses_assembly() && !model.uses_dynamic_pairs());
        let dir = Temp::new();
        let mut full = Simulation::new(&model, 207).unwrap();
        assert_eq!(full.population(), 12);
        full.run_to(10, dir.0.join("full")).unwrap();
        match case {
            "source" => assert!(full.population() > 12),
            "sink" => assert!(full.population() < 12),
            _ => {
                assert_eq!(full.population(), 12);
                let counts = fs::read_to_string(dir.0.join("full/copy_numbers_time.dat")).unwrap();
                assert_ne!(
                    counts.lines().nth(1).unwrap().split_once(',').unwrap().1,
                    counts.lines().last().unwrap().split_once(',').unwrap().1
                );
            }
        }
        let mut first = Simulation::new(&model, 207).unwrap();
        first.run_to(4, dir.0.join("first")).unwrap();
        let mut resume = Simulation::restore(&model, dir.0.join("first/restart.rsdat")).unwrap();
        resume.run_to(10, dir.0.join("last")).unwrap();
        assert_eq!(full.snapshot(), resume.snapshot());
        for name in ["final_coords.xyz", "restart.rsdat"] {
            assert_eq!(
                fs::read(dir.0.join("full").join(name)).unwrap(),
                fs::read(dir.0.join("last").join(name)).unwrap()
            );
        }
        let matrix = fs::read_to_string(dir.0.join("full/transition_matrix_time.dat")).unwrap();
        assert_eq!(
            matrix
                .matches("transition matrix for each mol type:")
                .count(),
            3
        );
        assert_eq!(matrix.matches("size of the cluster:").count(), 48);
    }
}

#[test]
fn describe_lists_compiled_types_sites_rates_and_conditions_without_placement() {
    let dir = Temp::new();
    let describe = |input: &str| {
        let output = dir
            .cmd()
            .arg("-f")
            .arg(Path::new(input).canonicalize().unwrap())
            .arg("--describe")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{input} {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!dir.0.join("DATA").exists());
        String::from_utf8(output.stdout).unwrap()
    };
    let state = describe("../sample_inputs/VALIDATE_SUITE/unimolecular_reverse/uni_reverse.inp");
    for item in [
        "Template 0 A copies=108",
        "Site 0 ser",
        "U=0 P=1",
        "state A(ser~U) -> A(ser~P)",
        "rate=20.12",
        "state A(ser~P) -> A(ser~U)",
    ] {
        assert!(state.contains(item), "{item}: {state}");
    }
    let pair = describe("tests/fixtures/gui/child.inp");
    for item in [
        "binding A(s) + B(s) <->",
        "sigma=2 on=988.19 off=99.15",
        "creation A(s) -> A(s) + B(s)",
        "rate=100000",
    ] {
        assert!(pair.contains(item), "{item}: {pair}");
    }
    let transfer = describe("tests/fixtures/compartment/transit/model.inp");
    assert!(transfer.contains("transfer A(x) <-> B(x) sigma=1"));
    let macro_model = describe("../sample_inputs/clathrin_pioneer/macro/parmsMacroRate.inp");
    for item in [
        "observe=ap2Mem",
        "ap2(m2muh):bound",
        "angles=[",
        "length3Dto2D=",
    ] {
        assert!(macro_model.contains(item), "{item}: {macro_model}");
    }
}

#[test]
fn describe_uses_the_applied_schedule_and_excludes_run_options() {
    let tmp = Temp::case("pair");
    fs::write(
        tmp.0.join("later.inp"),
        "start parameters\nnItr=31\ncheckPoint=-1\nend parameters\n",
    )
    .unwrap();
    let describe = |args: &[&str]| {
        tmp.cmd()
            .args(["-f", "short.inp", "--describe"])
            .args(args)
            .output()
            .unwrap()
    };
    let run = describe(&["-a", "later.inp"]);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let text = String::from_utf8(run.stdout).unwrap();
    assert!(text.contains("Iterations 31") && text.contains("checkPoint=3"));
    for other in [
        &["--inspect"][..],
        &["--check"],
        &["-s", "1"],
        &["--out", "other"],
    ] {
        assert!(!describe(other).status.success());
    }
    assert_eq!(fs::read_dir(&tmp.0).unwrap().count(), 4);
}

#[test]
fn affirmative_boundary_flag_needs_the_implicit_template_and_preserves_motion() {
    for (templates, fixture) in [("implicit_lipid", "implicit"), ("sphere", "sphere")] {
        let tmp = Temp::case(templates);
        let path = Path::new("tests/fixtures").join(fixture);
        let input = fs::read_to_string(path.join("cycle.inp")).unwrap();
        for (name, src) in [
            ("inferred", input.clone()),
            (
                "explicit",
                input.replace("start boundaries", "start boundaries\nimplicitLipid=true"),
            ),
        ] {
            fs::write(tmp.input(), src).unwrap();
            let model = Model::load(tmp.input()).unwrap();
            assert!(model.uses_implicit_surface());
            let mut sim =
                Simulation::with_coordinates(&model, 123, path.join("cycle.txt")).unwrap();
            sim.run_to_with_cpp(10, tmp.0.join(name)).unwrap();
            let result = tmp
                .cmd()
                .args(["-f", "short.inp", "--describe"])
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            let text = String::from_utf8(result.stdout).unwrap();
            assert!(text.contains("implicit=true") && text.contains("implicit IL(m) + "));
        }
        for file in [
            "copy_numbers_time.dat",
            "trajectory.xyz",
            "final_coords.xyz",
            "rng_state",
        ] {
            assert!(
                fs::read(tmp.0.join("inferred").join(file)).unwrap()
                    == fs::read(tmp.0.join("explicit").join(file)).unwrap(),
                "{templates} {file}"
            );
        }
    }
    let pair = Temp::case("pair");
    pair.replace(
        "short.inp",
        "start boundaries",
        "start boundaries\nimplicitLipid=1",
    );
    assert!(Model::load(pair.input())
        .unwrap_err()
        .contains("implicit first template"));
}

#[test]
fn top_level_annotations_warn_but_invalid_physics_still_fails() {
    let tmp = Temp::case("pair");
    let input = fs::read_to_string(tmp.input()).unwrap();
    let read = |s: &str| {
        fs::write(tmp.input(), s).unwrap();
        tmp.cmd()
            .args(["-f", "short.inp", "--describe"])
            .output()
            .unwrap()
    };
    let decorated = input
        .replace("start parameters", "start parameters\narchivedNote=trial")
        .replace("start boundaries", "start boundaries\nmodelNote=box");
    let baseline = read(&input);
    let checked = read(&decorated);
    assert!(checked.status.success());
    assert_eq!(checked.stdout, baseline.stdout);
    let log = String::from_utf8(checked.stderr).unwrap();
    assert!(log.contains("archivednote") && log.contains("modelnote"));
    for wrong in [
        decorated.replace("start parameters", "start parameters\nfromRestart=unknown"),
        decorated.replace("start boundaries", "start boundaries\nxBCtype=periodic"),
        decorated.replace("start boundaries", "start boundaries\nsphereR=20"),
        decorated.replace(
            "start boundaries",
            "start boundaries\nhasCompartment=false\ncompartmentR=20",
        ),
        decorated.replace("end reactions", "invalidPhysicalRate=3\nend reactions"),
    ] {
        assert!(!read(&wrong).status.success());
    }
    fs::write(tmp.0.join("rng_state"), "unused in preflight").unwrap();
    assert!(
        read(&input.replace("start parameters", "start parameters\nfromRestart=true"))
            .status
            .success()
    );
    assert!(!tmp.0.join("DATA").exists());
}

#[test]
fn independent_body_edits_preserve_declarations_and_live_ids() {
    for (name, reaction, step, live) in [
        ("sink", "B(z) -> NULL\nrate=1e9", 1, 4),
        ("source", "NULL -> B(z)\nonRate3Dka=0.4", 2, 7),
        ("whole", "A(y,x) -> NULL\nrate=1e9", 1, 1),
    ] {
        let tmp = Temp::new();
        let root = Path::new("tests/fixtures/rigid");
        for file in ["A.mol", "B.mol", "short.inp"] {
            fs::copy(root.join(file), tmp.0.join(file)).unwrap();
        }
        tmp.replace(
            "short.inp",
            "end reactions",
            &format!("{reaction}\nend reactions"),
        );
        let model = Model::load(tmp.input()).unwrap();
        let out = tmp.0.join("cut");
        let mut full = Simulation::new(&model, 123).unwrap();
        full.run_to_with_cpp(step, &out).unwrap();
        assert_eq!(full.population(), live, "{name}");
        let text = out.join("restart.dat");
        let stream = out.join("rng_state");
        let payload = fs::read_to_string(&text).unwrap();
        assert!(payload.contains("numComplexs = 5\n"));
        let extracted = Model::from_cpp_restart(&text, &[] as &[&Path]).unwrap();
        let restored = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
        assert_eq!(restored.snapshot(), full.snapshot());
        for (label, target) in [("paired", &model), ("standalone", &extracted)] {
            let mut sim = Simulation::import_cpp_with_rng(target, &text, &stream).unwrap();
            assert!(sim.particle_ids().eq(full.particle_ids()));
            assert!(sim.particle_states().eq(full.particle_states()));
            assert!(sim.particle_centers().eq(full.particle_centers()));
            let returned = tmp.0.join(label);
            sim.run_to_with_cpp(step + 1, &returned).unwrap();
            let mut direct = full.clone();
            let expected = returned.join("direct");
            direct.run_to(step + 1, &expected).unwrap();
            for field in ["rng_state", "copy_numbers_time.dat", "final_coords.xyz"] {
                assert!(
                    fs::read(expected.join(field)).unwrap()
                        == fs::read(returned.join(field)).unwrap(),
                    "{name} {label} {field}"
                );
            }
        }
        let wrong = tmp.0.join("wrong.dat");
        for bad in [
            payload.replace("numComplexs = 5\n", "numComplexs = 4\n"),
            payload.replace("numTotalUnits = ", "numTotalUnits = 1"),
        ] {
            assert_ne!(bad, payload);
            fs::write(&wrong, bad).unwrap();
            assert!(Simulation::import_cpp_with_rng(&model, &wrong, &stream).is_err());
        }
    }
}

#[test]
fn independent_whole_body_state_filters_use_every_site() {
    let tmp = Temp::new();
    let root = Path::new("tests/fixtures/rigid");
    for file in ["A.mol", "B.mol", "short.inp"] {
        fs::copy(root.join(file), tmp.0.join(file)).unwrap();
    }
    let mol = tmp.0.join("A.mol");
    let mut template = fs::read_to_string(&mol).unwrap();
    template.push_str("\nstate = y~U~P\n");
    fs::write(mol, template).unwrap();
    let input = fs::read_to_string(tmp.input()).unwrap();
    for invalid in ["A(x)", "A(x,x)", "A(y~P,z)", "A(x,y~P,x)"] {
        fs::write(
            tmp.input(),
            input.replace(
                "end reactions",
                &format!("{invalid} -> NULL\nrate=1e9\nend reactions"),
            ),
        )
        .unwrap();
        assert!(Model::load(tmp.input()).is_err(), "{invalid}");
    }
    let actions = "NULL -> A(y~P,x)\nrate=0.4\nA(x,y~P) -> NULL\nrate=1e9\nend reactions";
    fs::write(tmp.input(), input.replace("end reactions", actions)).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let mut continuous = Simulation::new(&model, 123).unwrap();
    let mut produced = false;
    let mut prior = vec![];
    for step in 1..=5 {
        let cut = tmp.0.join(format!("cut-{step}"));
        continuous.run_to_with_cpp(step, &cut).unwrap();
        assert!(continuous.particle_ids().all(|id| !prior.contains(&id)));
        prior.clear();
        for (id, states) in continuous.particle_states() {
            if id.0 < 4 {
                assert_eq!(states, [0, 0]);
            } else if id.0 > 4 {
                assert_eq!(states, [0, 1]);
                produced = true;
                prior.push(id);
            }
        }
        assert_eq!(continuous.population(), 5 + prior.len());
        let resumed =
            Simulation::import_cpp_with_rng(&model, cut.join("restart.dat"), cut.join("rng_state"))
                .unwrap();
        assert!(resumed.particle_states().eq(continuous.particle_states()));
        let native = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
        assert_eq!(native.snapshot(), continuous.snapshot());
    }
    assert!(produced);
}

#[test]
fn unmarked_body_ids_use_possible_edits_and_reject_hidden_replacements() {
    for (source, rate, known) in [
        ("B(z)", "0", true),
        ("A(y,x)", "0.4", true),
        ("B(z)", "-1", false),
    ] {
        let tmp = Temp::new();
        for file in ["A.mol", "B.mol", "short.inp"] {
            fs::copy(
                Path::new("tests/fixtures/rigid").join(file),
                tmp.0.join(file),
            )
            .unwrap();
        }
        tmp.replace("short.inp","end reactions",&format!("    B(z) -> NULL\n    rate=1e9\n    NULL -> {source}\n    rate={rate}\nend reactions"));
        let model = Model::load(tmp.input()).unwrap();
        let mut direct = Simulation::new(&model, 123).unwrap();
        let out = tmp.0.join("out");
        direct.run_to_with_cpp(1, &out).unwrap();
        let text = out.join("restart.dat");
        let rng = out.join("rng_state");
        let tagged = Simulation::import_cpp_with_rng(&model, &text, &rng).unwrap();
        assert!(tagged.particle_ids().eq(direct.particle_ids()));
        let saved = fs::read_to_string(&text).unwrap();
        let (geometry, rest) = saved.split_once(" RX1 ").unwrap();
        let (ids, following) = rest.split_once('\n').unwrap();
        let bare = out.join("bare.dat");
        fs::write(&bare, format!("{geometry}\n{following}")).unwrap();
        let recovered = Simulation::import_cpp_with_rng(&model, &bare, &rng);
        if known {
            let mut sim = recovered.unwrap();
            assert!(sim.particle_ids().eq(direct.particle_ids()));
            let returned = out.join("returned");
            sim.run_to_with_cpp(1, &returned).unwrap();
            let next = fs::read_to_string(returned.join("restart.dat")).unwrap();
            assert_eq!(
                next.split_once(" RX1 ").unwrap().1.lines().next().unwrap(),
                ids
            );
        } else {
            assert!(recovered.err().unwrap().contains("requires RX1"));
        }
    }
}

#[test]
fn mol_directories_and_explicit_paths_cover_initial_and_added_types() {
    let d = Temp::case("pair");
    let tree = d.0.join("tree");
    let flat = tree.join("one");
    let cases = d.0.join("cases");
    for path in [&flat, &tree.join(".skip"), &tree.join("two"), &cases] {
        fs::create_dir_all(path).unwrap();
    }
    let validate = |args: &[&str], success: bool, detail: &str| {
        let out = d.cmd().arg("--check").args(args).output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.success(), success, "{args:?}: {err}");
        assert!(err.contains(detail), "{err}");
    };
    for name in ["A.mol", "R.mol"] {
        fs::rename(d.0.join(name), flat.join(name)).unwrap();
    }
    fs::copy(flat.join("A.mol"), tree.join(".skip/A.mol")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&flat, tree.join("loop")).unwrap();
    validate(&["-f", "short.inp", "-m", "tree/one"], true, "");
    validate(
        &["--parmfile=short.inp", "--mol-dir-recursive=tree"],
        true,
        "",
    );
    validate(
        &["-f", "short.inp", "-m", "tree/one", "-M", "tree"],
        false,
        "choose one",
    );
    let new = fs::read_to_string(flat.join("A.mol"))
        .unwrap()
        .replace("= A", "= C");
    fs::write(tree.join("two/C.mol"), &new).unwrap();
    let add = "start molecules\nC:1\nend molecules\n";
    fs::write(cases.join("add.inp"), add).unwrap();
    let args = ["-f", "short.inp", "-M", "tree", "-a", "cases/add.inp"];
    validate(&args, true, "");
    fs::copy(flat.join("A.mol"), tree.join("two/A.mol")).unwrap();
    validate(&args, false, "ambiguous A.mol");
    let original = fs::read_to_string(d.input()).unwrap();
    let mapped = format!("{original}\nstart molFiles\nA=tree/one/A.mol # relative\nend molFiles\n");
    fs::write(d.input(), &mapped).unwrap();
    fs::rename(tree.join("two/C.mol"), cases.join("extra type.mol")).unwrap();
    validate(&args, false, "no C.mol");
    fs::write(
        cases.join("add.inp"),
        format!("{add}start molFiles\nC = extra type.mol\nend molFiles\n"),
    )
    .unwrap();
    validate(&args, true, "");
    for bad in [
        "start molFiles\nA=one\nend molFiles\n",
        "start molFiles\nX=\nend molFiles\n",
        "start molFiles\nB=mol\n",
    ] {
        assert!(Document::parse(&format!("{mapped}{bad}")).is_err(), "{bad}");
    }
}
