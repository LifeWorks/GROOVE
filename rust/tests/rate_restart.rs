//! Native v4 to v13 rate changes compared against C++ restart suffixes.
mod common;
#[path = "rate_restart/partners.rs"]
mod partners;
#[path = "rate_restart/planar_actions.rs"]
mod planar_actions;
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

#[test]
fn axial_rate_change_preserves_previous_survival_across_immediate_writes() {
    let tmp = Temp::new();
    let input = Path::new("tests/fixtures/fiber/model.inp");
    let initial = Model::load(input).unwrap();
    let mut base =
        Simulation::with_coordinates(&initial, 123, "tests/fixtures/fiber/contact.txt").unwrap();
    base.step().unwrap();
    let state = tmp.0.join("state");
    fs::write(&state, base.snapshot()).unwrap();
    let update = Path::new(DIR).join("pair-history.add");
    let changed = Model::load_with_add(input, update).unwrap();
    let mut direct = Simulation::restore(&changed, &state).unwrap();
    let pending = direct.snapshot();
    fs::write(&state, &pending).unwrap();
    let mut split = Simulation::restore(&changed, &state).unwrap();
    assert_eq!(pending, split.snapshot());
    direct.step().unwrap();
    split.step().unwrap();
    let weight: f64 = direct
        .snapshot()
        .split_whitespace()
        .last()
        .unwrap()
        .parse()
        .unwrap();
    assert!((weight - 0.8136811778352725).abs() < 1e-12);
    assert_eq!(direct.snapshot(), split.snapshot());
}

#[test]
fn ordered_rate_files_preserve_prefix_identity_and_pending_history() {
    let tmp = case("pair", "history");
    let first = tmp.0.join("rates.inp");
    let second = tmp.0.join("second.inp");
    let third = tmp.0.join("third.inp");
    let text = fs::read_to_string(&first).unwrap();
    fs::write(&second, text.replace("= 100", "= 25")).unwrap();
    fs::write(&third, text.replace("= 100", "= 200")).unwrap();
    let input = tmp.input();
    let original = Model::load(&input)
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut base = Simulation::with_coordinates(&original, 123, tmp.0.join("contact.txt")).unwrap();
    base.step().unwrap();
    let saved = tmp.0.join("parent");
    fs::write(&saved, base.snapshot()).unwrap();
    let load = |files: &[&std::path::PathBuf]| {
        Model::load_with_additions(&input, files)
            .unwrap()
            .with_serial_neighbors()
            .unwrap()
    };
    let one = load(&[&first]);
    let two = load(&[&first, &second]);
    let three = load(&[&first, &second, &third]);
    let a = Simulation::restore(&one, &saved).unwrap();
    let mut direct = Simulation::restore(&three, &saved).unwrap();
    fs::write(&saved, a.snapshot()).unwrap();
    let mut b = Simulation::restore(&two, &saved).unwrap();
    let serial = tmp.0.join("serial");
    b.run_to_with_cpp(1, &serial).unwrap();
    fs::write(&saved, b.snapshot()).unwrap();
    assert!(Simulation::restore(&one, &saved).is_err());
    assert!(Simulation::restore(&load(&[&second, &first, &third]), &saved).is_err());
    let mut c = Simulation::restore(&three, &saved).unwrap();
    let mut cpp = Simulation::import_cpp_with_rng(
        &three,
        serial.join("restart.dat"),
        serial.join("rng_state"),
    )
    .unwrap();
    for step in 1..=10 {
        let now = c.snapshot();
        assert_eq!(now, direct.snapshot(), "direct {step}");
        assert_eq!(now, cpp.snapshot(), "serial {step}");
        fs::write(&saved, &now).unwrap();
        c = Simulation::restore(&three, &saved).unwrap();
        if step < 10 {
            c.step().unwrap();
            cpp.step().unwrap();
            direct.step().unwrap();
        }
    }
}

#[test]
fn cli_repeats_add_after_a_completed_step() {
    let tmp = case("pair", "history");
    parent(&tmp);
    let first = fs::read_to_string(tmp.0.join("rates.inp")).unwrap();
    fs::write(tmp.0.join("second.inp"), first.replace("= 100", "= 50")).unwrap();
    let run = |args: &[&str]| {
        let result = tmp
            .cmd()
            .args(["-f", "short.inp", "-a", "rates.inp"])
            .args(args)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    };
    run(&["-r", "parent", "--until", "3", "--out", "one"]);
    run(&[
        "-a",
        "second.inp",
        "-r",
        "one/restart.rsdat",
        "--out",
        "direct",
    ]);
    run(&[
        "--add",
        "second.inp",
        "-r",
        "one/restart.rsdat",
        "--until",
        "3",
        "--out",
        "split",
    ]);
    run(&[
        "-a",
        "second.inp",
        "-r",
        "split/restart.rsdat",
        "--out",
        "resume",
    ]);
    assert_eq!(
        fs::read(tmp.0.join("direct/restart.rsdat")).unwrap(),
        fs::read(tmp.0.join("resume/restart.rsdat")).unwrap()
    );
}

#[test]
fn partial_rate_updates_compose_across_partner_families() {
    let tmp = Temp::new();
    let dir = Path::new("tests/fixtures/fiber/competition");
    let input = dir.join("release.inp");
    let original = Model::load(&input).unwrap();
    let mut base = Simulation::with_coordinates(&original, 123, dir.join("contact.txt")).unwrap();
    base.step().unwrap();
    let parent = tmp.0.join("parent");
    fs::write(&parent, base.snapshot()).unwrap();
    let first = tmp.0.join("first");
    let second = tmp.0.join("second");
    let combined = tmp.0.join("combined");
    let raw = fs::read_to_string(Path::new(DIR).join("pair-history.add")).unwrap();
    let axial = raw
        .split_once("start reactions")
        .unwrap()
        .1
        .split_once("end reactions")
        .unwrap()
        .0;
    let bulk = axial.replace("R(r", "B(b").replace("= 100", "= 25");
    fs::write(&first, &raw).unwrap();
    fs::write(&second, format!("start reactions{bulk}end reactions\n")).unwrap();
    fs::write(
        &combined,
        format!("start reactions{axial}{bulk}end reactions\n"),
    )
    .unwrap();
    let staged = Model::load_with_additions(&input, &[&first, &second]).unwrap();
    let together = Model::load_with_add(&input, &combined).unwrap();
    for (model, out) in [(&staged, "staged"), (&together, "together")] {
        let mut sim = Simulation::restore(model, &parent).unwrap();
        sim.run_to_with_cpp(5, tmp.0.join(out)).unwrap();
    }
    for file in ["restart.dat", "rng_state", "event_counters_time.dat"] {
        assert_eq!(
            fs::read(tmp.0.join("staged").join(file)).unwrap(),
            fs::read(tmp.0.join("together").join(file)).unwrap(),
            "{file}"
        );
    }
}

fn point_add(tmp: &Temp, name: &str, count: usize) -> std::path::PathBuf {
    let dir = tmp.0.join(name);
    fs::create_dir(&dir).unwrap();
    let template = fs::read_to_string(tmp.0.join("R.mol"))
        .unwrap()
        .replace("Name    = R", &format!("Name    = {name}"));
    fs::write(dir.join(format!("{name}.mol")), template).unwrap();
    let src = fs::read_to_string(tmp.input()).unwrap();
    let rule = src
        .split_once("start reactions")
        .unwrap()
        .1
        .replace("R(", &format!("{name}("));
    let file = dir.join("extra.inp");
    fs::write(
        &file,
        format!("start molecules\n{name} : {count}\nend molecules\nstart reactions{rule}"),
    )
    .unwrap();
    file
}

#[test]
fn append_bulk_point_types_preserves_parent_and_resumes_each_prefix() {
    for mode in ["release", "history"] {
        let tmp = case("pair", mode);
        let base = parent(&tmp);
        let start = tmp.0.join("parent");
        let original = Simulation::restore(&base, &start).unwrap();
        let c = point_add(&tmp, "C", 3);
        let d = point_add(&tmp, "D", 2);
        let first = Model::load_with_add(tmp.input(), &c).unwrap();
        let all = Model::load_with_additions(tmp.input(), &[&c, &d]).unwrap();
        let prefix = tmp.0.join("prefix");
        let part = Simulation::restore(&first, &start).unwrap();
        assert_eq!(part.population(), 5);
        fs::write(&prefix, part.snapshot()).unwrap();
        let mut direct = Simulation::restore(&all, &start).unwrap();
        assert_eq!(direct.population(), 7);
        assert_eq!(
            direct.links().collect::<Vec<_>>(),
            original.links().collect::<Vec<_>>()
        );
        assert_eq!(direct.association_count(), original.association_count());
        assert_eq!(
            direct
                .snapshot()
                .lines()
                .skip(3)
                .take(2)
                .collect::<Vec<_>>(),
            original
                .snapshot()
                .lines()
                .skip(3)
                .take(2)
                .collect::<Vec<_>>()
        );
        let mut staged = Simulation::restore(&all, &prefix).unwrap();
        assert_eq!(staged.snapshot(), direct.snapshot());
        assert!(Simulation::new(&all, 123).is_err());
        for _ in 0..4 {
            staged.step().unwrap();
            direct.step().unwrap();
            assert_eq!(staged.snapshot(), direct.snapshot());
            fs::write(&prefix, staged.snapshot()).unwrap();
            staged = Simulation::restore(&all, &prefix).unwrap();
            assert_eq!(staged.population(), 7);
        }
        let changed =
            Model::load_with_additions(tmp.input(), &[&c, &d, &tmp.0.join("rates.inp")]).unwrap();
        let mut after = Simulation::restore(&changed, &start).unwrap();
        assert!(after.snapshot().starts_with("NERDSS-RS 13 "));
        assert_eq!(after.population(), 7);
        after.step().unwrap();
        fs::write(&prefix, after.snapshot()).unwrap();
        assert_eq!(
            Simulation::restore(&changed, &prefix).unwrap().snapshot(),
            after.snapshot()
        );
        assert!(Simulation::restore(&first, &prefix).is_err());
        assert!(Model::load_with_additions(tmp.input(), &[&c, &c]).is_err());
        fs::write(
            &c,
            fs::read_to_string(&c).unwrap().replace("C : 3", "C : 4"),
        )
        .unwrap();
        let different =
            Model::load_with_additions(tmp.input(), &[&c, &d, &tmp.0.join("rates.inp")]).unwrap();
        assert!(Simulation::restore(&different, &prefix).is_err());
    }
}

#[test]
fn append_after_rate_change_keeps_pending_history_and_imports_serial_parent() {
    let tmp = case("pair", "history");
    let base = parent(&tmp);
    let start = tmp.0.join("parent");
    let mut original = Simulation::restore(&base, &start).unwrap();
    let serial = tmp.0.join("serial");
    original.run_to_with_cpp(1, &serial).unwrap();
    let c = point_add(&tmp, "C", 3);
    let rate = tmp.0.join("rates.inp");
    let before = update(&tmp);
    let changed = Simulation::restore(&before, &start).unwrap();
    let prefix = tmp.0.join("prefix");
    fs::write(&prefix, changed.snapshot()).unwrap();
    let all = Model::load_with_additions(tmp.input(), &[&rate, &c]).unwrap();
    let mut direct = Simulation::restore(&all, &start).unwrap();
    let mut staged = Simulation::restore(&all, &prefix).unwrap();
    let mut imported =
        Simulation::import_cpp_with_rng(&all, serial.join("restart.dat"), serial.join("rng_state"))
            .unwrap();
    assert_eq!(staged.snapshot(), direct.snapshot());
    assert_eq!(imported.snapshot(), direct.snapshot());
    assert!(direct.snapshot().starts_with("NERDSS-RS 13 "));
    fs::write(&prefix, direct.snapshot()).unwrap();
    let mut reloaded = Simulation::restore(&all, &prefix).unwrap();
    let reordered = Model::load_with_additions(tmp.input(), &[&c, &rate]).unwrap();
    assert!(Simulation::restore(&reordered, &prefix).is_err());
    let added = tmp.0.join("added");
    direct.run_to_with_cpp(1, &added).unwrap();
    let mut converted =
        Simulation::import_cpp_with_rng(&all, added.join("restart.dat"), added.join("rng_state"))
            .unwrap();
    for _ in 0..5 {
        direct.step().unwrap();
        for other in [&mut staged, &mut imported, &mut reloaded, &mut converted] {
            other.step().unwrap();
            assert_eq!(direct.snapshot(), other.snapshot());
        }
    }
}

#[test]
fn switch_between_macroscopic_and_intrinsic_rate_files() {
    for (kind, factor) in [("pair", 1.), ("symmetric", 2.)] {
        for mode in ["release", "history"] {
            let tmp = case(kind, mode);
            parent(&tmp);
            let input = tmp.input();
            let add = tmp.0.join("rates.inp");
            let expr = fs::read_to_string(&add)
                .unwrap()
                .lines()
                .nth(1)
                .unwrap()
                .to_string();
            let macro_file = tmp.0.join("macro.add");
            let intrinsic = tmp.0.join("intrinsic.add");
            let pair = |key: &str, value: f64, off: &str, k: f64| {
                format!("start reactions\n{expr}\n{key} = {value}\n{off} = {k}\nend reactions\n")
            };
            fs::write(
                &macro_file,
                pair("onRate3DMacro", 300. / factor, "offRateMacro", 50.),
            )
            .unwrap();
            fs::write(
                &intrinsic,
                pair(
                    "onRate3Dka",
                    987.4964590634643 / factor,
                    "offRatekb",
                    99.11414829515753,
                ),
            )
            .unwrap();
            for second in [false, true] {
                let load = |first: &std::path::PathBuf| {
                    let mut files = vec![first];
                    if second {
                        files.push(&add);
                    }
                    Model::load_with_additions(&input, &files).unwrap()
                };
                let left = load(&macro_file);
                let right = load(&intrinsic);
                let mut a = Simulation::restore(&left, tmp.0.join("parent")).unwrap();
                let mut b = Simulation::restore(&right, tmp.0.join("parent")).unwrap();
                for step in 2..=10 {
                    let saved = tmp.0.join("prefix");
                    fs::write(&saved, a.snapshot()).unwrap();
                    a = Simulation::restore(&left, &saved).unwrap();
                    a.step().unwrap();
                    b.step().unwrap();
                    assert_eq!(
                        a.particle_centers().collect::<Vec<_>>(),
                        b.particle_centers().collect::<Vec<_>>(),
                        "{kind} {mode} {step}"
                    );
                    assert_eq!(a.complex_count(), b.complex_count());
                }
            }
            fs::write(
                &macro_file,
                pair("onRate3DMacro", 606. / factor, "offRateMacro", 50.),
            )
            .unwrap();
            assert!(Model::load_with_add(&input, &macro_file).is_err());
        }
    }
}

#[test]
fn spherical_point_batches_preserve_parent_and_every_rate_prefix() {
    for mode in ["history", "release"] {
        let tmp = case("pair", mode);
        tmp.replace(
            "short.inp",
            "WaterBox = [939.993,939.993,939.993]",
            "isSphere=true\nsphereR=6",
        );
        let base = parent(&tmp);
        let start = tmp.0.join("parent");
        let mut original = Simulation::restore(&base, &start).unwrap();
        assert_eq!(original.links().count(), usize::from(mode == "release"));
        let from = tmp.0.join("from");
        original.run_to_with_cpp(1, &from).unwrap();
        let c = point_add(&tmp, "C", 12);
        let d = point_add(&tmp, "D", 9);
        let rate = tmp.0.join("rates.inp");
        let middle = tmp.0.join("middle");
        fs::write(
            &middle,
            fs::read_to_string(&rate).unwrap().replace("R(", "C("),
        )
        .unwrap();
        let files = [&rate, &c, &middle, &d];
        let model = Model::load_with_additions(tmp.input(), &files).unwrap();
        assert_eq!(model.sphere_radius(), Some(6.));
        let mut all = Simulation::restore(&model, &start).unwrap();
        assert_eq!(all.population(), 23);
        assert_eq!(
            all.particle_centers().take(2).collect::<Vec<_>>(),
            original.particle_centers().collect::<Vec<_>>()
        );
        assert_eq!(
            all.links().collect::<Vec<_>>(),
            original.links().collect::<Vec<_>>()
        );
        let prefix = tmp.0.join("prefix");
        fs::copy(&start, &prefix).unwrap();
        for i in 1..=files.len() {
            let edited = Model::load_with_additions(tmp.input(), &files[..i]).unwrap();
            let part = Simulation::restore(&edited, &prefix).unwrap();
            fs::write(&prefix, part.snapshot()).unwrap();
            assert_eq!(
                part.snapshot(),
                Simulation::restore(&edited, &start).unwrap().snapshot()
            );
        }
        let mut staged = Simulation::restore(&model, &prefix).unwrap();
        let mut converted = Simulation::import_cpp_with_rng(
            &model,
            from.join("restart.dat"),
            from.join("rng_state"),
        )
        .unwrap();
        let output = tmp.0.join("after");
        all.run_to_with_cpp(1, &output).unwrap();
        let mut again = Simulation::import_cpp_with_rng(
            &model,
            output.join("restart.dat"),
            output.join("rng_state"),
        )
        .unwrap();
        for t in 1..=7 {
            assert_eq!(all.iteration(), t);
            for (_, [x, y, z]) in all.particle_centers() {
                assert!(x.hypot(y).hypot(z) <= 6. + 1e-12);
            }
            for other in [&mut staged, &mut converted, &mut again] {
                assert_eq!(other.snapshot(), all.snapshot());
                other.step().unwrap();
            }
            all.step().unwrap();
            fs::write(&prefix, staged.snapshot()).unwrap();
            staged = Simulation::restore(&model, &prefix).unwrap();
        }
        fs::write(
            &d,
            fs::read_to_string(&d)
                .unwrap()
                .replace("sigma = 2.0", "sigma = 12"),
        )
        .unwrap();
        let err = Model::load_with_additions(tmp.input(), &files)
            .err()
            .unwrap();
        assert!(err.contains("diameter"), "{err}");
    }
}

#[test]
fn mixed_added_partner_replays_serial_projected_retry() {
    // PBS 318017, history-2-rate-first. Point 16 binds point 6 before
    // point 3 sweeps its old candidates at step five (#212).
    let root = Path::new("tests/fixtures/mixed_add");
    let files = ["rates.inp", "c.inp", "d.inp", "cd.inp"].map(|name| root.join(name));
    let tmp = Temp::new();
    let base = Model::load(root.join("model.inp"))
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let edited = Model::load_with_additions(root.join("model.inp"), &files)
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut start = Simulation::with_coordinates(&base, 2, root.join("contact.txt")).unwrap();
    start.step().unwrap();
    let parent = tmp.0.join("parent");
    fs::write(&parent, start.snapshot()).unwrap();
    let mut state = Simulation::restore(&edited, &parent).unwrap();
    let out = tmp.0.join("out");
    state.run_to_with_cpp(10, &out).unwrap();
    assert_eq!(
        fs::read(out.join("final_coords.xyz")).unwrap(),
        fs::read(root.join("return.txt")).unwrap()
    );
    for (t, expected) in (4..=10).zip([396, 34, 280, 476, 48, 238, 424]) {
        let raw = fs::read(out.join(format!("RESTARTS/rng_state{t}"))).unwrap();
        assert_eq!(
            u32::from_le_bytes(raw[4992..4996].try_into().unwrap()),
            expected
        );
    }
}

#[test]
fn coupled_rates_separate_catalytic_and_free_changes_while_bound() {
    let tmp = Temp::case("michaelis_menten");
    let source = Path::new("tests/fixtures/coupled/convert.inp");
    fs::copy(source, tmp.input()).unwrap();
    let pair = "E(kin) + S(ser~U) <-> E(kin!1).S(ser~U!1)";
    let free = "S(ser~U) -> S(ser~P)";
    let edit = |name: &str, fields: &str| {
        let path = tmp.0.join(name);
        fs::write(&path, format!("start reactions\n{fields}\nend reactions\n")).unwrap();
        path
    };
    let base = Model::load(tmp.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&base, 123, source.with_extension("txt")).unwrap();
    let first = tmp.0.join("initial");
    sim.run_to_with_cpp(1, &first).unwrap();
    assert_eq!(sim.links().count(), 1);
    let pause = edit("pause", &format!("{pair}\nkcat = 1e-12"));
    let paused = Model::load_with_add(tmp.input(), &pause).unwrap();
    let mut hold = Simulation::restore(&paused, first.join("restart.rsdat")).unwrap();
    let second = tmp.0.join("second");
    hold.run_to_with_cpp(3, &second).unwrap();
    assert_eq!(hold.links().count(), 1);
    for (name, rates, expected) in [
        ("catalytic", format!("{pair}\nkcat = 1e9"), [1, 1]),
        (
            "uncoupled",
            format!("{pair}\nonRate3Dka = 0\noffRatekb = 1e9\nkcat = 0"),
            [0, 0],
        ),
        (
            "free",
            format!("{free}\nrate = 1e9\n{pair}\nkcat = 0\nonRate3Dka = 0\noffRatekb = 1e9"),
            [0, 1],
        ),
    ] {
        let path = edit(&format!("{name}.add"), &rates);
        let model = Model::load_with_additions(tmp.input(), &[&pause, &path]).unwrap();
        let mut direct = Simulation::restore(&model, second.join("restart.rsdat")).unwrap();
        let cut = tmp.0.join(format!("{name}-cut"));
        direct.run_to_with_cpp(3, &cut).unwrap();
        let mut staged = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
        let mut imports = [&second, &cut].map(|p| {
            Simulation::import_cpp_with_rng(&model, p.join("restart.dat"), p.join("rng_state"))
                .unwrap()
        });
        let out = tmp.0.join(name);
        direct.run_to(5, &out).unwrap();
        let counts = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
        let actual: Vec<usize> = counts
            .lines()
            .skip(2)
            .map(|r| r.split(',').nth(2).unwrap().parse().unwrap())
            .collect();
        assert_eq!(actual, expected, "{name}");
        for branch in imports.iter_mut().chain([&mut staged]) {
            branch.step().unwrap();
            branch.step().unwrap();
            assert_eq!(branch.snapshot(), direct.snapshot());
        }
    }
    for bad in [
        format!("{pair}\nkcat = 0"),
        format!("{pair}\nkcat = -1"),
        format!("{pair}\nkcat = 1\nonRate3Dka = 1"),
        format!("{pair}\nkcat = 1\ncoupledRxnLabel = bad"),
        format!("{free}\nkcat = 1"),
    ] {
        let path = edit("bad", &bad);
        assert!(Model::load_with_add(tmp.input(), path).is_err(), "{bad}");
    }
    let plain = case("pair", "release");
    let line = fs::read_to_string(plain.input())
        .unwrap()
        .lines()
        .find(|r| r.contains("<->"))
        .unwrap()
        .to_owned();
    let path = edit("no-catalysis", &format!("{line}\nkcat = 1"));
    assert!(Model::load_with_add(plain.input(), path).is_err());
}

#[test]
fn interleaved_coupled_actions_keep_native_order_across_rate_files() {
    let tmp = Temp::new();
    for k in ["A.mol", "B.mol"] {
        fs::copy(
            Path::new("tests/fixtures/point_types").join(k),
            tmp.0.join(k),
        )
        .unwrap();
    }
    let initial = include_str!("fixtures/point_types/states.inp")
        .split_once("start molecules")
        .unwrap()
        .0;
    let rule = |a: &str, b: &str| {
        format!(
        "A(x~{a}) + B(x) <-> A(x~{a}!1).B(x!1)\nonRate3Dka=0\noffRatekb=1\nkcat=1\nsigma=1\ncoupledRxnLabel=to{b}\nA(x~{a}) -> A(x~{b})\nrate=0\nrxnLabel=to{b}\nobserveLabel=changes\n"
    )
    };
    fs::write(tmp.input(), format!(
        "{initial}start molecules\nA:4(x~L)\nB:1\nend molecules\nstart reactions\n{}{}end reactions\n",
        rule("L","H"), rule("H","L")
    )).unwrap();
    let edits = ["H","L"].map(|target| {
        let name = tmp.0.join(format!("to{target}"));
        let rate = |b| if b == target { "1e11" } else { "0" };
        fs::write(&name, format!(
            "start reactions\nA(x~H) -> A(x~L)\nrate={}\nA(x~L) -> A(x~H)\nrate={}\nend reactions\n",
            rate("L"), rate("H")
        )).unwrap();
        name
    });
    let original = Model::load(tmp.input()).unwrap();
    let mut first = Simulation::new(&original, 123).unwrap();
    first.step().unwrap();
    let source = tmp.0.join("state");
    fs::write(&source, first.snapshot()).unwrap();
    for i in 0..2 {
        let model = Model::load_with_additions(tmp.input(), &edits[..=i]).unwrap();
        let mut run = Simulation::restore(&model, &source).unwrap();
        let out = tmp.0.join(format!("run-{i}"));
        run.run_to((i + 2) as u64, &out).unwrap();
        let counts = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
        let row: Vec<_> = counts.lines().last().unwrap().split(',').skip(1).collect();
        assert_eq!(&row[..2], if i == 0 { ["0", "4"] } else { ["4", "0"] });
        let labels = fs::read_to_string(out.join("observables_time.dat")).unwrap();
        assert!(labels
            .lines()
            .last()
            .unwrap()
            .ends_with(&format!(",{}", 4 * (i + 1))));
        fs::write(&source, run.snapshot()).unwrap();
        let cut = tmp.0.join(format!("serial-{i}"));
        run.run_to_with_cpp((i + 2) as u64, &cut).unwrap();
        let serial = fs::read_to_string(cut.join("restart.dat")).unwrap();
        for marker in ["\n2 1 toH\n", "\n3 2 nonspecified\n", "\n5 3 toL\n"] {
            assert!(serial.contains(marker), "{marker}");
        }
        let mut imported =
            Simulation::import_cpp_with_rng(&model, cut.join("restart.dat"), cut.join("rng_state"))
                .unwrap();
        imported.run_to((i + 3) as u64, cut.join("return")).unwrap();
        run.run_to((i + 3) as u64, cut.join("direct")).unwrap();
        for file in [
            "copy_numbers_time.dat",
            "observables_time.dat",
            "final_coords.xyz",
        ] {
            assert_eq!(
                fs::read(cut.join("return").join(file)).unwrap(),
                fs::read(cut.join("direct").join(file)).unwrap()
            );
        }
    }
}

#[test]
fn resident_products_gain_a_point_contact_without_moving_the_parent() {
    for sphere in [false, true] {
        let tmp = case("pair", "history");
        if sphere {
            tmp.replace(
                "short.inp",
                "WaterBox = [939.993,939.993,939.993]",
                "isSphere = true\nsphereR = 200",
            );
        }
        for kind in ["C", "D"] {
            let text = fs::read_to_string(tmp.0.join("R.mol"))
                .unwrap()
                .replace("Name    = R", &format!("Name    = {kind}"));
            fs::write(tmp.0.join(format!("{kind}.mol")), text).unwrap();
        }
        tmp.replace(
            "short.inp",
            "end molecules",
            "    C : 1\n    D : 1\nend molecules",
        );
        let coords = tmp.0.join("contact.txt");
        let extra = "ATOM      3 COM    C     3      -1.000  40.000   0.000
ATOM      4 COM    D     4       1.000  40.000   0.000\n";
        fs::write(
            &coords,
            format!(
                "{}\n{extra}",
                fs::read_to_string(&coords).unwrap().trim_end()
            ),
        )
        .unwrap();
        let source = "C(r) + D(r) <-> C(r!1).D(r!1)\nonRate3Dka = 1e10\noffRatekb = 0\nsigma = 2";
        let add = tmp.0.join("resident.inp");
        fs::write(&add, format!("start reactions\n{source}\nend reactions\n")).unwrap();
        let base = Model::load(tmp.input()).unwrap();
        let model = Model::load_with_add(tmp.input(), &add).unwrap();
        assert!(Model::load_with_additions(tmp.input(), &[&add, &add]).is_err());
        let mut untouched = Simulation::with_coordinates(&base, 123, &coords).unwrap();
        let parent = tmp.0.join("parent");
        untouched.run_to_with_cpp(0, &parent).unwrap();
        let mut changed = Simulation::restore(&model, parent.join("restart.rsdat")).unwrap();
        assert!(untouched.typed_centers().eq(changed.typed_centers()));
        let mut serial = Simulation::import_cpp_with_rng(
            &model,
            parent.join("restart.dat"),
            parent.join("rng_state"),
        )
        .unwrap();
        tmp.replace(
            "short.inp",
            "end reactions",
            &format!("{source}\nend reactions"),
        );
        let full = Model::load(tmp.input()).unwrap();
        let mut reference = Simulation::with_coordinates(&full, 123, &coords).unwrap();
        for _ in 0..8 {
            reference.step().unwrap();
            changed.step().unwrap();
            serial.step().unwrap();
            assert!(changed
                .links()
                .any(|(a, b)| (a.particle.0, b.particle.0) == (2, 3)));
            assert!(changed.snapshot() == serial.snapshot());
            assert!(changed.typed_centers().eq(reference.typed_centers()));
            assert!(changed.links().eq(reference.links()));
        }
    }
}

#[test]
fn point_resident_edits_preserve_preceding_rate_history() {
    for mode in ["history", "release"] {
        let tmp = case("pair", mode);
        let base = parent(&tmp);
        let path = tmp.0.join("parent");
        let mut old = Simulation::restore(&base, &path).unwrap();
        let serial = tmp.0.join("serial");
        old.run_to_with_cpp(1, &serial).unwrap();
        let rates = tmp.0.join("rates.inp");
        let add = tmp.0.join("resident.inp");
        fs::write(&add,"start reactions\nA(a) + A(a) <-> A(a!1).A(a!1)\nonRate3Dka=4\noffRatekb=7\nsigma=2\nend reactions\n").unwrap();
        let current = Model::load_with_additions(tmp.input(), &[&rates, &add, &rates]).unwrap();
        let mut direct = Simulation::restore(&current, &path).unwrap();
        let start = tmp.0.join("prefix");
        direct.run_to_with_cpp(1, &start).unwrap();
        let mut staged = Simulation::restore(&current, start.join("restart.rsdat")).unwrap();
        let mut imports = [&serial, &start].map(|p| {
            Simulation::import_cpp_with_rng(&current, p.join("restart.dat"), p.join("rng_state"))
                .unwrap()
        });
        for _ in 1..=6 {
            direct.step().unwrap();
            for other in imports.iter_mut().chain([&mut staged]) {
                other.step().unwrap();
                assert!(direct.snapshot() == other.snapshot());
            }
        }
    }
}

#[test]
fn zero_intrinsic_rate_suspends_axial_and_mixed_capture_but_keeps_release() {
    let input = include_str!("fixtures/fiber/model.inp");
    for mixed in [false, true] {
        let tmp = Temp::new();
        for kind in ["A", "R"] {
            let family = if mixed && kind == "R" {
                "pair"
            } else {
                "fiber"
            };
            let name = format!("{kind}.mol");
            fs::copy(
                Path::new("tests/fixtures").join(family).join(&name),
                tmp.0.join(name),
            )
            .unwrap();
        }
        let off = tmp.0.join("off.inp");
        let on = tmp.0.join("on.inp");
        for (path, rate, release) in [(&off, "0", "1e9"), (&on, "1e7", "0")] {
            fs::write(path,format!("start reactions\nA(a) + R(r) <-> A(a!1).R(r!1)\nonRate3Dka = {rate}\noffRatekb = {release}\nend reactions\n")).unwrap();
        }
        for initial in ["0", "1", "1e7"] {
            fs::write(
                tmp.input(),
                input.replace("onRate3Dka = 1\n", &format!("onRate3Dka = {initial}\n")),
            )
            .unwrap();
            let base = Model::load(tmp.input()).unwrap();
            let disabled = Model::load_with_add(tmp.input(), &off).unwrap();
            let enabled = Model::load_with_additions(tmp.input(), &[&off, &on]).unwrap();
            let mut original =
                Simulation::with_coordinates(&base, 123, "tests/fixtures/fiber/contact.txt")
                    .unwrap();
            let parent = tmp.0.join(format!("before{initial}"));
            original.run_to_with_cpp(1, &parent).unwrap();
            assert_eq!(original.links().count(), usize::from(initial == "1e7"));
            let mut stopped = Simulation::restore(&disabled, parent.join("restart.rsdat")).unwrap();
            assert!(stopped.links().eq(original.links()));
            let pause = tmp.0.join(format!("pause{initial}"));
            stopped.run_to_with_cpp(1, &pause).unwrap();
            let mut split = Simulation::restore(&disabled, pause.join("restart.rsdat")).unwrap();
            let mut text = Simulation::import_cpp_with_rng(
                &disabled,
                pause.join("restart.dat"),
                pause.join("rng_state"),
            )
            .unwrap();
            for _ in 1..=3 {
                stopped.step().unwrap();
                split.step().unwrap();
                text.step().unwrap();
                assert_eq!(stopped.links().count(), 0);
                assert!(stopped.snapshot() == split.snapshot());
                assert!(stopped.snapshot() == text.snapshot());
            }
            let last = tmp.0.join(format!("release{initial}"));
            stopped.run_to_with_cpp(4, &last).unwrap();
            let mut restarted = Simulation::restore(&enabled, last.join("restart.rsdat")).unwrap();
            let mut from_text = Simulation::import_cpp_with_rng(
                &enabled,
                last.join("restart.dat"),
                last.join("rng_state"),
            )
            .unwrap();
            for _ in 4..10 {
                restarted.step().unwrap();
                from_text.step().unwrap();
                assert!(restarted.snapshot() == from_text.snapshot());
            }
        }
    }
}
