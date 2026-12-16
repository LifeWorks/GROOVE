//! Native v4 to v13 rate changes compared against C++ restart suffixes.
mod common;
use common::Temp;
use nerdss_rs::{Document, Model, Simulation};
use std::{fs, path::Path};

const DIR: &str = "tests/fixtures/rate_restart";

fn case(kind: &str, mode: &str) -> Temp {
    let tmp = Temp::case(kind);
    for (ext, file) in [("inp", "short.inp"), ("add", "rates.inp")] {
        fs::copy(
            Path::new(DIR).join(format!("{kind}-{mode}.{ext}")),
            tmp.0.join(file),
        )
        .unwrap();
    }
    fs::copy(
        format!("tests/fixtures/{kind}/contact.txt"),
        tmp.0.join("contact.txt"),
    )
    .unwrap();
    tmp
}
fn parent(tmp: &Temp) -> Model {
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&model, 123, tmp.0.join("contact.txt")).unwrap();
    sim.step().unwrap();
    fs::write(tmp.0.join("parent"), sim.snapshot()).unwrap();
    model
}
fn update(tmp: &Temp) -> Model {
    Model::load_with_add(tmp.input(), tmp.0.join("rates.inp")).unwrap()
}

#[test]
fn four_serial_suffixes_every_rng_and_intermediate_checkpoint() {
    for kind in ["pair", "symmetric"] {
        for mode in ["release", "history"] {
            let name = format!("{DIR}/{kind}-{mode}");
            let tmp = case(kind, mode);
            let base = parent(&tmp);
            let model = update(&tmp);
            assert!(Simulation::new(&model, 123).is_err());
            let start = tmp.0.join("parent");
            let mut sim = Simulation::restore(&model, &start).unwrap();
            let original = Simulation::restore(&base, &start).unwrap();
            assert_eq!(
                original.links().collect::<Vec<_>>(),
                sim.links().collect::<Vec<_>>()
            );
            assert_eq!(sim.links().count(), usize::from(mode == "release"));
            assert_eq!(sim.iteration(), 1);
            assert_eq!(sim.association_count(), original.association_count());
            let out = tmp.0.join("out");
            sim.run_to_with_cpp(10, &out).unwrap();
            let hashes = fs::read_to_string(format!("{name}.hashes")).unwrap();
            assert_eq!(hashes.lines().count(), 13);
            for row in hashes.lines() {
                let (file, expected) = row.split_once(' ').unwrap();
                let hash = fs::read(out.join(file))
                    .unwrap()
                    .iter()
                    .fold(0xcbf29ce484222325u64, |h, &b| {
                        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
                    });
                assert_eq!(format!("{hash:016x}"), expected, "{name} {file}");
            }
            assert!(fs::read(out.join("observables_time.dat"))
                .unwrap()
                .is_empty());
            if mode == "history" {
                // These numbers distinguish use of the old survival probability
                // from recomputing it with the new association rate.
                let bytes = fs::read(out.join("RESTARTS/restart2.dat")).unwrap();
                let text = String::from_utf8_lossy(&bytes);
                let rows = text
                    .split_once("#All Molecules and coordinates")
                    .unwrap()
                    .1
                    .lines();
                let actual = rows
                    .skip(14)
                    .take(3)
                    .map(|line| {
                        line.split_whitespace()
                            .nth(1)
                            .unwrap()
                            .parse::<f64>()
                            .unwrap()
                    })
                    .collect::<Vec<_>>();
                assert_eq!(actual.len(), 3);
                let expected = fs::read_to_string(format!("{name}.previous")).unwrap();
                for (x, y) in actual.iter().zip(expected.split_whitespace()) {
                    assert!(
                        (x - y.parse::<f64>().unwrap()).abs() < 1e-12,
                        "{name} {x} {y}"
                    );
                }
            }
            let mut split = Simulation::restore(&model, start).unwrap();
            let file = tmp.0.join("split");
            for i in 1..=10 {
                let snapshot = split.snapshot();
                assert!(snapshot.starts_with("NERDSS-RS 13 "));
                fs::write(&file, &snapshot).unwrap();
                assert!(Simulation::restore(&base, &file).is_err());
                split = Simulation::restore(&model, &file).unwrap();
                assert_eq!(snapshot, split.snapshot());
                if i < 10 {
                    split.step().unwrap();
                }
            }
            assert_eq!(split.snapshot(), sim.snapshot());
        }
    }
}

#[test]
fn new_schedule_and_serial_neighbors_require_the_correct_parent_and_overlay() {
    let tmp = case("pair", "history");
    let base = parent(&tmp);
    let original = tmp.0.join("parent");
    let add = tmp.0.join("rates.inp");
    let rates = fs::read_to_string(&add).unwrap();
    fs::write(
        &add,
        format!("start parameters\nnItr=17\ntimeWrite=2\nend parameters\n{rates}"),
    )
    .unwrap();
    let model = update(&tmp).with_serial_neighbors().unwrap();
    assert_eq!(model.last_iteration(), 16);
    assert!(Simulation::restore(&model, &original).is_err());
    let serial = base.with_serial_neighbors().unwrap();
    let mut sim = Simulation::with_coordinates(&serial, 123, tmp.0.join("contact.txt")).unwrap();
    sim.step().unwrap();
    fs::write(&original, sim.snapshot()).unwrap();
    let mut changed = Simulation::restore(&model, original).unwrap();
    changed.step().unwrap();
    let saved = tmp.0.join("updated");
    fs::write(&saved, changed.snapshot()).unwrap();
    assert!(Simulation::restore(&update(&tmp), &saved).is_err());
    fs::write(add, rates).unwrap();
    let other = update(&tmp).with_serial_neighbors().unwrap();
    assert!(Simulation::restore(&other, &saved).is_err());
}

#[test]
fn refuse_unmatched_duplicate_partial_or_structural_rate_changes() {
    let tmp = case("pair", "release");
    let add = tmp.0.join("rates.inp");
    let src = fs::read_to_string(&add).unwrap();
    let block = src
        .split_once("start reactions\n")
        .unwrap()
        .1
        .split_once("end reactions")
        .unwrap()
        .0;
    for edit in [
        src.replace("A(a)", "B(a)"),
        src.replace("!1", "!2"),
        src.replace("offRatekb", "offRateMacro"),
        src.replace("1e9", "-1"),
        src.replace("1e7", "nan"),
        src.replace("end reactions", "sigma=2\nend reactions"),
        src.replace("end reactions", &format!("{block}end reactions")),
        format!("{src}start parameters\ntimeStep=2\nend parameters\n"),
    ] {
        assert_ne!(edit, src);
        fs::write(&add, &edit).unwrap();
        assert!(Model::load_with_add(tmp.input(), &add).is_err(), "{edit}");
    }
    let path = "../sample_inputs/gagLatticeRemodeling/4-runRemodelingSim/newRates.inp";
    let text = fs::read_to_string(path).unwrap();
    let doc = Document::parse_add(&text).unwrap();
    assert_eq!((doc.molecule_count(), doc.reaction_count()), (0, 9));
    assert!(Document::parse(&text).is_err());
    assert!(Model::load_with_add(tmp.input(), path).is_err());
}

#[test]
fn cli_imports_old_and_new_serial_files_and_detects_wrong_rates() {
    let tmp = case("pair", "history");
    let run = |args: &[&str]| {
        tmp.cmd()
            .args(["-f", "short.inp"])
            .args(args)
            .output()
            .unwrap()
    };
    for args in [
        &["--check", "-a", "rates.inp"][..],
        &[
            "-s",
            "123",
            "-c",
            "contact.txt",
            "--until",
            "1",
            "--out",
            "base",
            "--export-cpp",
        ],
        &[
            "-r",
            "base/restart.rsdat",
            "-a",
            "rates.inp",
            "--out",
            "native",
        ],
        &[
            "--import-cpp",
            "base/restart.dat",
            "--cpp-rng",
            "base/rng_state",
            "-a",
            "rates.inp",
            "--until",
            "1",
            "--export-cpp",
            "--out",
            "pending",
        ],
        &[
            "--import-cpp",
            "pending/restart.dat",
            "--cpp-rng",
            "pending/rng_state",
            "-a",
            "rates.inp",
            "--until",
            "2",
            "--export-cpp",
            "--out",
            "updated",
        ],
        &[
            "--import-cpp",
            "updated/restart.dat",
            "--cpp-rng",
            "updated/rng_state",
            "-a",
            "rates.inp",
            "--out",
            "full",
        ],
    ] {
        let out = run(args);
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    assert_eq!(
        fs::read(tmp.0.join("native/restart.rsdat")).unwrap(),
        fs::read(tmp.0.join("full/restart.rsdat")).unwrap()
    );
    tmp.replace("rates.inp", "onRate3Dka = 100", "onRate3Dka = 101");
    for args in [
        &[
            "--import-cpp",
            "updated/restart.dat",
            "--cpp-rng",
            "updated/rng_state",
            "-a",
            "rates.inp",
        ][..],
        &["-r", "full/restart.rsdat", "-a", "rates.inp"],
    ] {
        assert!(!run(args).status.success());
        assert!(!tmp.0.join("DATA").exists());
    }
}

#[test]
fn sphere_zero_rate_and_multiple_products_preserve_state_and_order() {
    let tmp = case("pair", "history");
    tmp.replace(
        "short.inp",
        "WaterBox = [939.993,939.993,939.993]",
        "isSphere=true\nsphereR=200",
    );
    tmp.replace(
        "short.inp",
        "end reactions",
        "A(a) + A(a) <-> A(a!1).A(a!1)\nonRate3Dka=4\noffRatekb=7\nsigma=2\nend reactions",
    );
    let base = parent(&tmp);
    tmp.replace("rates.inp", "onRate3Dka = 100", "onRate3Dka = 0");
    tmp.replace(
        "rates.inp",
        "start reactions",
        "start reactions\nA(a) + A(a) <-> A(a!1).A(a!1)\nonRate3Dka=8\noffRatekb=20",
    );
    let model = update(&tmp);
    assert_eq!(model.sphere_radius(), Some(200.));
    let path = tmp.0.join("parent");
    let mut sim = Simulation::restore(&model, &path).unwrap();
    let mut before = Simulation::restore(&base, &path).unwrap();
    let mut pending = sim.snapshot();
    assert!(pending.lines().nth(5).unwrap().ends_with(" 1"));
    fs::write(&path, &pending).unwrap();
    let mut split = Simulation::restore(&model, &path).unwrap();
    before.step().unwrap();
    assert!(before
        .snapshot()
        .lines()
        .last()
        .unwrap()
        .starts_with("0 1 "));
    split.step().unwrap();
    sim.step().unwrap();
    assert_eq!(sim.snapshot(), split.snapshot());
    assert_eq!(sim.links().count(), 0);
    assert_eq!(sim.snapshot().lines().last(), Some("0"));
    let out = tmp.0.join("out");
    sim.run_to_with_cpp(10, &out).unwrap();
    let counts = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
    assert!(counts
        .lines()
        .next()
        .unwrap()
        .ends_with("A(a!1).R(r!1),A(a!1).A(a!1)"));
    pending = sim.snapshot();
    let body = pending.split_once('\n').unwrap().1;
    for (field, value) in [(0, "0"), (1, "1"), (1, "2")] {
        let mut rows = body.lines().map(str::to_owned).collect::<Vec<_>>();
        let mut tokens = rows[4].split_whitespace().collect::<Vec<_>>();
        tokens[field] = value;
        rows[4] = tokens.join(" ");
        let altered = rows.join("\n") + "\n";
        let hash = altered.bytes().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        fs::write(&path, format!("NERDSS-RS 13 {hash:016x}\n{altered}")).unwrap();
        assert!(Simulation::restore(&model, &path).is_err());
    }
}

#[test]
fn labeled_rate_update_preserves_order_and_only_replaces_the_requested_product() {
    let fixture = Path::new("tests/fixtures/labeled_pair");
    for variant in ["bound", "history", "multiple"] {
        let tmp = Temp::new();
        let mut input = fs::read_to_string(fixture.join("short.inp")).unwrap();
        fs::copy(fixture.join("A.mol"), tmp.0.join("A.mol")).unwrap();
        fs::copy(
            "tests/fixtures/state_pair/cycle.txt",
            tmp.0.join("contact.txt"),
        )
        .unwrap();
        if variant == "history" {
            input = input.replace("100000000.0", "0.01");
        }
        let row = input
            .split_once("start reactions\n")
            .unwrap()
            .1
            .split_once("end reactions")
            .unwrap()
            .0
            .to_owned();
        if variant == "multiple" {
            input = input.replace(
                "end reactions",
                &format!("{}end reactions", row.replace("~U", "~P")),
            );
        }
        fs::write(tmp.input(), input).unwrap();
        let expr = row.lines().next().unwrap();
        let add = format!(
            "start reactions\n{expr}\n    onRate3Dka = 100\n    offRatekb = 5\nend reactions\n"
        );
        let rates = tmp.0.join("rates.inp");
        fs::write(&rates, &add).unwrap();
        let base = parent(&tmp);
        let updated = update(&tmp);
        let mut sim = Simulation::restore(&updated, tmp.0.join("parent")).unwrap();
        assert_eq!(sim.links().count(), usize::from(variant != "history"));
        let out = tmp.0.join("out");
        sim.run_to_with_cpp(10, &out).unwrap();
        if variant == "multiple" {
            let text = fs::read_to_string(out.join("restart.dat")).unwrap();
            for value in [100., 5., 1e8, 1e9] {
                assert!(text.contains(&format!("\n{value:.20e}\n")));
            }
        }
        let snap = out.join("restart.rsdat");
        assert!(Simulation::restore(&base, &snap).is_err());
        let mut native = Simulation::restore(&updated, tmp.0.join("parent")).unwrap();
        for step in 2..=10 {
            native.step().unwrap();
            let serial = Simulation::import_cpp_with_rng(
                &updated,
                out.join(format!("RESTARTS/restart{step}.dat")),
                out.join(format!("RESTARTS/rng_state{step}")),
            )
            .unwrap();
            assert_eq!(
                serial.snapshot(),
                native.snapshot(),
                "{variant} step {step}"
            );
        }
        assert_eq!(sim.snapshot(), native.snapshot());
        fs::write(&rates, add.replace("~P", "~U")).unwrap();
        assert!(Model::load_with_add(tmp.input(), rates).is_err());
    }
}
