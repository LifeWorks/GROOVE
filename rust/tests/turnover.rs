mod common;
use common::Temp;
use nerdss_rs::{Model, ParticleId, Simulation};
use std::{fs, path::Path};
const BASE: &str = "tests/fixtures/turnover";

fn case(name: &str) -> Temp {
    let tmp = Temp::case("clock_model");
    fs::copy(Path::new(BASE).join(format!("{name}.inp")), tmp.input()).unwrap();
    tmp
}

fn compare(name: &str) {
    let tmp = case(name);
    let path = Path::new(BASE).join(name);
    let model = Model::load(tmp.input()).unwrap();
    let start = || {
        if name == "clock" {
            Simulation::new(&model, 123).unwrap()
        } else {
            Simulation::with_coordinates(&model, 123, path.with_extension("txt")).unwrap()
        }
    };
    let mut sim = start();
    let out = tmp.0.join("output");
    sim.run_to(10, &out).unwrap();
    let counts = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
    let xyz = fs::read_to_string(out.join("trajectory.xyz")).unwrap();
    let trace = fs::read_to_string(path.with_extension("trace")).unwrap();
    let mut rows = xyz.split_inclusive('\n');
    let mut table = counts.lines();
    let mut expected = trace.lines();
    assert_eq!(table.next(), expected.next());
    let mut split = start();
    let checkpoint = tmp.0.join("checkpoint");
    for step in 0usize..=10 {
        if step != 0 {
            split.step().unwrap();
        }
        let expected_population = match name {
            "parent" => 2 + step,
            "bound_parent" => 2 + step.saturating_sub(1),
            _ => 2,
        };
        assert_eq!(split.population(), expected_population);
        let saved = split.snapshot();
        let cursor = if step == 0 {
            "-"
        } else {
            saved
                .lines()
                .nth(1)
                .unwrap()
                .split_whitespace()
                .nth(3)
                .unwrap()
        };
        let count = table.next().unwrap();
        let frame = rows
            .by_ref()
            .take(2 + 2 * split.population())
            .collect::<String>();
        let hash = frame.bytes().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        assert_eq!(
            format!("{step} {cursor} {count} {hash:016x}"),
            expected.next().unwrap(),
            "{name} step {step}"
        );
        fs::write(&checkpoint, &saved).unwrap();
        split = Simulation::restore(&model, &checkpoint).unwrap();
        assert_eq!(split.snapshot(), saved);
    }
    assert!(rows.next().is_none() && table.next().is_none() && expected.next().is_none());
    assert_eq!(sim.snapshot(), split.snapshot());
}

#[test]
fn original_clock_trace() {
    compare("clock");
}
#[test]
fn free_parent_trace() {
    compare("parent");
}
#[test]
fn bound_parent_trace() {
    compare("bound_parent");
}

#[test]
fn unmodified_model_cli_restart() {
    let tmp = Temp::case("clock_model");
    for (end, dir, options) in [
        ("5", "first", ["-s", "123"]),
        ("10", "last", ["-r", "first/restart.rsdat"]),
        ("10", "full", ["-s", "123"]),
    ] {
        let result = tmp
            .cmd()
            .args(["-f", "short.inp", "--until", end, "--out", dir])
            .args(options)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
    assert_eq!(
        fs::read(tmp.0.join("full/restart.rsdat")).unwrap(),
        fs::read(tmp.0.join("last/restart.rsdat")).unwrap()
    );
}

#[test]
fn remove_lower_slot_then_bind_and_restart() {
    let tmp = case("bound_parent");
    tmp.replace(
        "short.inp",
        "    A : 1\n    R : 1\n    RNA : 0",
        "    RNA : 1\n    A : 1\n    R : 1",
    );
    tmp.replace(
        "short.inp",
        "end reactions",
        "RNA(a) -> NULL\nrate=1e9\nend reactions",
    );
    let model = Model::load(tmp.input()).unwrap();
    let mut sim =
        Simulation::with_coordinates(&model, 123, Path::new(BASE).join("bound_parent.txt"))
            .unwrap();
    let path = tmp.0.join("saved");
    for step in 1..=10 {
        sim.step().unwrap();
        let (a, b) = sim.links().next().unwrap();
        assert_eq!((a.particle.0, b.particle.0), (1, 2));
        let mut ids = vec![ParticleId(1), ParticleId(2)];
        if step > 1 {
            ids.push(ParticleId(step + 1));
        }
        assert_eq!(sim.particle_ids().collect::<Vec<_>>(), ids);
        let saved = sim.snapshot();
        fs::write(&path, &saved).unwrap();
        sim = Simulation::restore(&model, &path).unwrap();
        assert_eq!(sim.snapshot(), saved);
    }
}

#[test]
fn coupled_removal_retires_exactly_one_id() {
    let tmp = case("bound_parent");
    let text = fs::read_to_string(tmp.input()).unwrap();
    let prefix = text.split_once("    A(a!*)").unwrap().0;
    fs::write(tmp.input(),format!("{prefix}    coupledRxnLabel = gone\n    kcat = 1e9\n    A(a) -> NULL\n    rate = 0\n    rxnLabel = gone\nend reactions\n")).unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let mut sim =
        Simulation::with_coordinates(&model, 123, Path::new(BASE).join("bound_parent.txt"))
            .unwrap();
    sim.step().unwrap();
    assert_eq!(sim.links().count(), 1);
    sim.step().unwrap();
    assert_eq!(sim.links().count(), 0);
    assert_eq!(sim.particle_ids().collect::<Vec<_>>(), [ParticleId(1)]);
    let saved = tmp.0.join("saved");
    fs::write(&saved, sim.snapshot()).unwrap();
    let mut split = Simulation::restore(&model, &saved).unwrap();
    split.step().unwrap();
    sim.step().unwrap();
    assert_eq!(sim.snapshot(), split.snapshot());
}

#[test]
fn impossible_child_placement_is_atomic() {
    let tmp = case("parent");
    tmp.replace("short.inp", "A(a) + RNA(a)", "A(a) + R(r)");
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    let before = sim.snapshot();
    assert!(sim.step().unwrap_err().contains("place a child"));
    assert_eq!(before, sim.snapshot());
}

#[test]
fn all_removed_and_empty_snapshot() {
    let tmp = case("parent");
    tmp.replace(
        "short.inp",
        "A(a) -> A(a) + RNA(a)",
        "A(a) -> NULL\n    rate = 1e9\n    R(r) -> NULL",
    );
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    sim.run_to(1, tmp.0.join("first")).unwrap();
    assert_eq!(sim.population(), 0);
    let mut restored = Simulation::restore(&model, tmp.0.join("first/restart.rsdat")).unwrap();
    sim.step().unwrap();
    restored.step().unwrap();
    assert_eq!(sim.snapshot(), restored.snapshot());
    assert_eq!(sim.population(), 0);
}

#[test]
fn surviving_encounter_uses_ids_after_removal() {
    let tmp = case("bound_parent");
    tmp.replace(
        "short.inp",
        "    A : 1\n    R : 1\n    RNA : 0",
        "    RNA : 1\n    A : 1\n    R : 1",
    );
    tmp.replace(
        "short.inp",
        "A(a!*).R(r!*) -> A(a!*).R(r!*) + RNA(a)",
        "RNA(a) -> NULL",
    );
    tmp.replace("short.inp", "onRate3Dka = 1e10", "onRate3Dka = 1");
    let serial = Model::load(tmp.input())
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut restricted =
        Simulation::with_coordinates(&serial, 123, Path::new(BASE).join("bound_parent.txt"))
            .unwrap();
    let cut = tmp.0.join("reordered");
    restricted.run_to_with_cpp(1, &cut).unwrap();
    let serial_saved = restricted.snapshot();
    assert!(serial_saved.starts_with("NERDSS-RS 47 "));
    // The encounter still names stable IDs 1 and 2. The two appended
    // slots put R ahead of A for the next serial visit.
    assert!(serial_saved.ends_with("1 2 2 1\n1\n0\n"));
    let native = Simulation::restore(&serial, cut.join("restart.rsdat")).unwrap();
    let import =
        |file| Simulation::import_cpp_with_rng(&serial, file, cut.join("rng_state")).unwrap();
    for mut resumed in [
        native,
        import(cut.join("restart.dat")),
        import(strip_rx1(&cut)),
    ] {
        assert_eq!(resumed.snapshot(), serial_saved);
        let mut control = restricted.clone();
        for _ in 0..3 {
            control.step().unwrap();
            resumed.step().unwrap();
            assert_eq!(resumed.snapshot(), control.snapshot());
        }
    }
    let model = Model::load(tmp.input()).unwrap();
    let mut sim =
        Simulation::with_coordinates(&model, 123, Path::new(BASE).join("bound_parent.txt"))
            .unwrap();
    sim.step().unwrap();
    let saved = sim.snapshot();
    assert!(saved.ends_with("1 2 2 1\n"));
    let file = tmp.0.join("snapshot");
    fs::write(&file, &saved).unwrap();
    let mut restored = Simulation::restore(&model, &file).unwrap();
    sim.step().unwrap();
    restored.step().unwrap();
    assert_eq!(sim.snapshot(), restored.snapshot());
    let body = saved
        .split_once('\n')
        .unwrap()
        .1
        .replace("\n1 2 2 1\n", "\n0 2 2 1\n");
    let checksum = body.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    fs::write(&file, format!("NERDSS-RS 4 {checksum:016x}\n{body}")).unwrap();
    assert!(Simulation::restore(&model, &file).is_err());
}

#[test]
fn invalid_population_rules() {
    for (old, new) in [
        ("A(a) -> A(a) + RNA(a)", "A(a) -> R(r) + RNA(a)"),
        (
            "A(a) -> A(a) + RNA(a)",
            "A(a!*).RNA(a!*) -> A(a!*).RNA(a!*) + R(r)",
        ),
        ("A(a) -> A(a) + RNA(a)", "A(a) -> A(a) + bogus(a)"),
        ("rate = 1e9", "rate = 1e9\n    creationRadius = -1"),
        (
            "end reactions",
            "R(r) -> NULL\nrate=1\nR(r) -> NULL\nrate=2\nend reactions",
        ),
        (
            "end reactions",
            "R(r) -> NULL\nrate=1\nrxnLabel=unused\nend reactions",
        ),
    ] {
        let tmp = case("parent");
        tmp.replace("short.inp", old, new);
        assert!(Model::load(tmp.input()).is_err(), "{new}");
    }
}

#[test]
#[ignore = "PBS only, ensemble for parent-dependent growth and removal"]
fn population_ensemble() {
    let tmp = case("parent");
    tmp.replace("short.inp", "rate = 1e9", "rate = 69314.71805599453");
    tmp.replace(
        "short.inp",
        "end reactions",
        "RNA(a) -> NULL\nrate = 69314.71805599453\nend reactions",
    );
    let model = Model::load(tmp.input()).unwrap();
    let mut total = 0;
    for seed in 1..=4096 {
        let mut sim = Simulation::new(&model, seed).unwrap();
        for _ in 0..10 {
            sim.step().unwrap();
        }
        total += sim.population() - 2;
    }
    let observed = total as f64 / 4096.;
    let (mean, var) = (1..=10).fold((0., 0.), |(m, v), i| {
        let p = 0.5f64.powi(i);
        (m + p, v + p * (1. - p))
    });
    eprintln!("turnover {observed:.8}, expected {mean:.8}");
    assert!((observed - mean).abs() < 6. * (var / 4096.).sqrt());
}

#[test]
#[ignore = "PBS only, four 2000-step references with native restart"]
fn longer_clock_samples() {
    for line in include_str!("fixtures/turnover/long.txt").lines() {
        let mut fields = line.split_whitespace();
        let seed = fields.next().unwrap().parse().unwrap();
        let tmp = case("long");
        let model = Model::load(tmp.input()).unwrap();
        let mut sim = Simulation::new(&model, seed).unwrap();
        let out = tmp.0.join("full");
        sim.run_to(2000, &out).unwrap();
        for file in ["copy_numbers_time.dat", "trajectory.xyz"] {
            let hash = fs::read(out.join(file))
                .unwrap()
                .into_iter()
                .fold(0xcbf29ce484222325u64, |h, b| {
                    (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
                });
            assert_eq!(
                format!("{hash:016x}"),
                fields.next().unwrap(),
                "{file} seed {seed}"
            );
        }
        let mut first = Simulation::new(&model, seed).unwrap();
        first.run_to(997, tmp.0.join("first")).unwrap();
        let mut rest = Simulation::restore(&model, tmp.0.join("first/restart.rsdat")).unwrap();
        rest.run_to(2000, tmp.0.join("rest")).unwrap();
        assert_eq!(sim.snapshot(), rest.snapshot());
    }
}

#[test]
fn spherical_child_rejection_and_transactional_failure() {
    let tmp = case("parent");
    tmp.replace(
        "short.inp",
        "waterBox = [1612,1612,1612]",
        "isSphere = true\nsphereR = 100",
    );
    let path = tmp.0.join("wall");
    fs::write(&path,"ATOM      1 COM    A     1      60.000  80.000   0.000\nATOM      2 COM    R     2     -60.000 -80.000   0.000\n").unwrap();
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&model, 123, &path).unwrap();
    let file = tmp.0.join("save");
    for i in 1..=10 {
        sim.step().unwrap();
        assert_eq!(sim.population(), 2 + i);
        fs::write(&file, sim.snapshot()).unwrap();
        sim = Simulation::restore(&model, &file).unwrap();
    }
    tmp.replace(
        "short.inp",
        "rate = 1e9",
        "rate = 1e9\n    creationRadius = 201",
    );
    let model = Model::load(tmp.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&model, 123, &path).unwrap();
    let before = sim.snapshot();
    assert!(sim.step().unwrap_err().contains("place a child"));
    assert_eq!(sim.snapshot(), before);
}

fn extra_type(tmp: &Temp, kind: &str) -> std::path::PathBuf {
    let template = fs::read_to_string(tmp.0.join("R.mol"))
        .unwrap()
        .replace("Name    = R", &format!("Name    = {kind}"));
    fs::write(tmp.0.join(format!("{kind}.mol")), template).unwrap();
    let path = tmp.0.join(format!("{kind}.inp"));
    fs::write(&path,format!("start molecules\n{kind} : 2\nend molecules\nstart reactions\nA(a) + {kind}(r) <-> A(a!1).{kind}(r!1)\nonRate3Dka = 1e7\noffRatekb = 0\nsigma = 2\nnorm1 = [0,0,1]\nnorm2 = [0,0,1]\nassocAngles = [nan,nan,nan,nan,nan]\nend reactions\n")).unwrap();
    path
}

#[test]
fn additions_between_births_preserve_live_ids_and_rate_history() {
    for remove in [false, true] {
        let tmp = case("bound_parent");
        if remove {
            tmp.replace(
                "short.inp",
                "end reactions",
                "RNA(a) -> NULL\nrate = 1e9\nend reactions",
            );
        }
        let base = Model::load(tmp.input()).unwrap();
        let mut parent =
            Simulation::with_coordinates(&base, 123, Path::new(BASE).join("bound_parent.txt"))
                .unwrap();
        for _ in 0..4 {
            parent.step().unwrap();
        }
        let path = tmp.0.join("saved");
        fs::write(&path, parent.snapshot()).unwrap();
        let c = extra_type(&tmp, "C");
        let d = extra_type(&tmp, "D");
        let rate = tmp.0.join("rate.inp");
        fs::write(&rate,"start reactions\nA(a) + R(r) <-> A(a!1).R(r!1)\nonRate3Dka = 1e8\noffRatekb = 0\nend reactions\n").unwrap();
        let first = Model::load_with_additions(tmp.input(), &[&rate, &c]).unwrap();
        let mut s = Simulation::restore(&first, &path).unwrap();
        let ids = |sim: &Simulation<'_>| sim.particle_ids().map(|p| p.0).collect::<Vec<_>>();
        assert_eq!(ids(&s), [ids(&parent), vec![5, 6]].concat());
        for _ in 0..2 {
            s.step().unwrap();
        }
        fs::write(&path, s.snapshot()).unwrap();
        let all = Model::load_with_additions(tmp.input(), &[&rate, &c, &d, &rate]).unwrap();
        let mut expanded = Simulation::restore(&all, &path).unwrap();
        assert_eq!(ids(&expanded), [ids(&s), vec![9, 10]].concat());
        assert_eq!(expanded.links().count(), 1);
        let out = tmp.0.join("export");
        expanded.run_to_with_cpp(8, &out).unwrap();
        fs::write(&path, expanded.snapshot()).unwrap();
        let mut native = Simulation::restore(&all, &path).unwrap();
        let mut serial =
            Simulation::import_cpp_with_rng(&all, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        for _ in 0..2 {
            expanded.step().unwrap();
            native.step().unwrap();
            serial.step().unwrap();
            assert_eq!(expanded.snapshot(), native.snapshot());
            assert_eq!(ids(&expanded), ids(&serial));
            assert_eq!(
                expanded.links().collect::<Vec<_>>(),
                serial.links().collect::<Vec<_>>()
            );
        }
    }
}

#[test]
fn observed_bound_parent_counts_new_type_and_tracks_separate_removals() {
    let dir = case("bound_parent");
    dir.replace(
        "short.inp",
        "end reactions",
        "observeLabel = made\nRNA(a) -> NULL\nrate = 1e9\nobserveLabel = lost\nend reactions",
    );
    let model = Model::load(dir.input()).unwrap();
    let mut sim =
        Simulation::with_coordinates(&model, 123, Path::new(BASE).join("bound_parent.txt"))
            .unwrap();
    let out = dir.0.join("export");
    sim.run_to_with_cpp(4, &out).unwrap();
    let first = fs::read_to_string(out.join("observables_time.dat")).unwrap();
    assert_eq!(
        first,
        "Time (s),lost,made\n1e-05,0,0\n2e-05,0,1\n3e-05,-1,2\n4e-05,-2,3\n"
    );
    let native = out.join("restart.rsdat");
    assert!(sim.snapshot().starts_with("NERDSS-RS 38 "));
    let mut resumed = Simulation::restore(&model, &native).unwrap();
    let mut imported =
        Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
            .unwrap();
    for (path, branch) in [
        ("direct", &mut sim),
        ("native", &mut resumed),
        ("cpp", &mut imported),
    ] {
        let folder = dir.0.join(path);
        branch.run_to(10, &folder).unwrap();
        let lines = fs::read_to_string(folder.join("observables_time.dat")).unwrap();
        assert_eq!(
            lines.lines().last().unwrap().split_once(',').unwrap().1,
            "-8,9"
        );
    }
    assert_eq!(sim.snapshot(), resumed.snapshot());
    dir.replace("export/restart.dat", "lost -2", "lost -3");
    assert!(Simulation::import_cpp_with_rng(
        &model,
        out.join("restart.dat"),
        out.join("rng_state")
    )
    .is_err());
    dir.replace(
        "short.inp",
        "observeLabel = made",
        "observeLabel = made,bad",
    );
    assert!(Model::load(dir.input()).is_err());
}

#[test]
fn observed_coupled_release_subtracts_one_bond_and_one_point() {
    let dir = case("bound_parent");
    let text = fs::read_to_string(dir.input()).unwrap();
    let prefix = text.split_once("    A(a!*)").unwrap().0;
    fs::write(dir.input(),format!("{prefix}    observeLabel = net\n    coupledRxnLabel = gone\n    kcat = 1e9\n    A(a) -> NULL\n    rate = 0\n    rxnLabel = gone\n    observeLabel = net\nend reactions\n")).unwrap();
    let model = Model::load(dir.input()).unwrap();
    let mut sim =
        Simulation::with_coordinates(&model, 123, Path::new(BASE).join("bound_parent.txt"))
            .unwrap();
    let out = dir.0.join("first");
    sim.run_to_with_cpp(1, &out).unwrap();
    assert_eq!(
        fs::read_to_string(out.join("observables_time.dat")).unwrap(),
        "Time (s),net\n0,0\n1e-05,1\n"
    );
    let mut incoming =
        Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
            .unwrap();
    for (path, branch) in [("last", &mut sim), ("cpp", &mut incoming)] {
        let folder = dir.0.join(path);
        branch.run_to_with_cpp(3, &folder).unwrap();
        let samples = fs::read_to_string(folder.join("observables_time.dat")).unwrap();
        assert_eq!(samples, "Time (s),net\n1e-05,1\n2e-05,-1\n3e-05,-1\n");
        let mut native = Simulation::restore(&model, folder.join("restart.rsdat")).unwrap();
        let mut peer = Simulation::import_cpp_with_rng(
            &model,
            folder.join("restart.dat"),
            folder.join("rng_state"),
        )
        .unwrap();
        native.step().unwrap();
        peer.step().unwrap();
        assert_eq!(native.snapshot(), peer.snapshot());
    }
}

fn strip_rx1(out: &Path) -> std::path::PathBuf {
    let text = fs::read_to_string(out.join("restart.dat")).unwrap();
    let (start, tail) = text.split_once(" RX1 ").unwrap();
    let file = out.join("stock.dat");
    fs::write(
        &file,
        format!("{start}\n{}", tail.split_once('\n').unwrap().1),
    )
    .unwrap();
    file
}

#[test]
fn stock_deletion_rebuilds_singletons_bonds_and_encounter_ids() {
    for rate in ["1", "1e10"] {
        let dir = case("bound_parent");
        dir.replace(
            "short.inp",
            "    A : 1\n    R : 1\n    RNA : 0",
            "    RNA : 1\n    A : 1\n    R : 1",
        );
        dir.replace(
            "short.inp",
            "A(a!*).R(r!*) -> A(a!*).R(r!*) + RNA(a)",
            "RNA(a) -> NULL\n    observeLabel = lost",
        );
        dir.replace(
            "short.inp",
            "onRate3Dka = 1e10",
            &format!("onRate3Dka = {rate}"),
        );
        let model = Model::load(dir.input()).unwrap();
        let mut direct =
            Simulation::with_coordinates(&model, 123, Path::new(BASE).join("bound_parent.txt"))
                .unwrap();
        let out = dir.0.join("export");
        direct.run_to_with_cpp(1, &out).unwrap();
        let mut imported =
            Simulation::import_cpp_with_rng(&model, strip_rx1(&out), out.join("rng_state"))
                .unwrap();
        assert_eq!(
            imported.particle_ids().collect::<Vec<_>>(),
            [ParticleId(1), ParticleId(2)]
        );
        assert_eq!(direct.snapshot(), imported.snapshot());
        direct.step().unwrap();
        imported.step().unwrap();
        assert_eq!(direct.snapshot(), imported.snapshot());
    }
}

#[test]
fn serial_pair_deletion_preserves_tail_visits_and_stable_ids_across_reloads() {
    let tmp = case("bound_parent");
    let source = fs::read_to_string(tmp.input())
        .unwrap()
        .replace("RNA : 0", "RNA : 1");
    let prefix = source.split_once("    A(a!*)").unwrap().0;
    fs::write(tmp.input(), format!("{prefix}    coupledRxnLabel = gone\n    kcat = 1e9\n    A(a) -> NULL\n    rate = 0\n    rxnLabel = gone\n    observeLabel = left\nend reactions\n")).unwrap();
    let coords = tmp.0.join("coords");
    fs::write(
        &coords,
        include_str!("fixtures/turnover/bound_parent.txt").to_owned()
            + "ATOM      3 COM  RNA     3      30.000  30.000  30.000\n",
    )
    .unwrap();
    let model = Model::load(tmp.input())
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut direct = Simulation::with_coordinates(&model, 123, coords).unwrap();
    let cut = tmp.0.join("cut");
    direct.run_to_with_cpp(2, &cut).unwrap();
    assert_eq!(
        direct.particle_ids().collect::<Vec<_>>(),
        [ParticleId(1), ParticleId(2)]
    );
    let names = |file| {
        fs::read_to_string(cut.join(file))
            .unwrap()
            .lines()
            .filter_map(|r| r.split_whitespace().next())
            .filter(|s| matches!(*s, "A" | "R" | "RNA"))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert!(names("trajectory.xyz").ends_with(&[
        "R".into(),
        "R".into(),
        "RNA".into(),
        "RNA".into()
    ]));
    assert_eq!(names("final_coords.xyz"), ["RNA", "RNA", "R", "R"]);
    let snap = direct.snapshot();
    assert!(snap.starts_with("NERDSS-RS 47 "));
    let native = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
    let import =
        |file| Simulation::import_cpp_with_rng(&model, file, cut.join("rng_state")).unwrap();
    let tagged = import(cut.join("restart.dat"));
    let plain = import(strip_rx1(&cut));
    for mut run in [native, tagged, plain] {
        assert_eq!(run.snapshot(), snap);
        let mut control = direct.clone();
        for _ in 0..6 {
            control.step().unwrap();
            run.step().unwrap();
            assert_eq!(run.snapshot(), control.snapshot());
        }
    }
}

#[test]
fn point_removal_and_free_switch_keep_their_absolute_serial_ids() {
    let tmp = Temp::new();
    let base = Path::new("tests/fixtures/point_types");
    for file in ["A.mol", "B.mol"] {
        fs::copy(base.join(file), tmp.0.join(file)).unwrap();
    }
    let input = fs::read_to_string(base.join("remove_change.inp")).unwrap();
    let (prefix, body) = input.split_once("start reactions\n").unwrap();
    let rows: Vec<_> = body
        .trim_end_matches("end reactions\n")
        .split("\n\n")
        .collect();
    let mut reference = Vec::new();
    for order in ["012", "021", "102", "120", "201", "210"] {
        let lines = order
            .bytes()
            .map(|n| rows[usize::from(n - b'0')].trim_end())
            .collect::<Vec<_>>()
            .join("\n\n");
        let text = format!(
            "{prefix}start reactions\n{lines}\n\n    A(x~H) -> NULL\n    rate = 0\nend reactions\n"
        );
        fs::write(tmp.input(), text).unwrap();
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut direct = Simulation::new(&model, 17).unwrap();
        let cut = tmp.0.join(order);
        direct.run_to_with_cpp(1, &cut).unwrap();
        assert_eq!(
            direct.particle_ids().collect::<Vec<_>>(),
            [ParticleId(1), ParticleId(2)]
        );
        let imported =
            Simulation::import_cpp_with_rng(&model, cut.join("restart.dat"), cut.join("rng_state"))
                .unwrap();
        let mut resumed = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
        let mut other = imported;
        let mut states = Vec::new();
        for step in 1..=model.last_iteration() {
            if step > 1 {
                direct.step().unwrap();
                resumed.step().unwrap();
                other.step().unwrap();
            }
            assert_eq!(direct.snapshot(), resumed.snapshot());
            assert_eq!(direct.snapshot(), other.snapshot(), "{order} step {step}");
            states.extend(direct.particle_states().map(|(id, s)| (id, s[0])));
        }
        if reference.is_empty() {
            reference = states;
        } else {
            assert_eq!(reference, states);
        }
    }
}

#[test]
fn stock_first_point_deletion_keeps_the_moved_partners_encounter() {
    let root = Path::new("tests/fixtures/point_types/removed");
    let model = Model::load(root.join("model.inp"))
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut direct = Simulation::with_coordinates(&model, 1, root.join("coords")).unwrap();
    let mut other =
        Simulation::import_cpp_with_rng(&model, root.join("first.stock"), root.join("first.rng"))
            .unwrap();
    direct.step().unwrap();
    for step in 1..=model.last_iteration() {
        if step > 1 {
            direct.step().unwrap();
            other.step().unwrap();
        }
        assert!(
            direct.particle_states().eq(other.particle_states()),
            "step {step}"
        );
        for ((i, a), (j, b)) in direct.particle_centers().zip(other.particle_centers()) {
            assert_eq!(i, j);
            // The fresh R displacement differs by one f64 spacing from
            // the stock step. Keep the saved value exactly on import.
            if step == 1 && i == ParticleId(2) {
                assert_eq!(b[0], 6.641364330475345);
            }
            for (x, y) in a.into_iter().zip(b) {
                assert!((x - y).abs() <= 1e-13, "step {step}, {i:?}: {x} vs {y}");
            }
        }
    }
    assert_eq!(direct.snapshot(), other.snapshot());
}

#[test]
fn stock_deletion_requires_metadata_for_ambiguous_survivors() {
    let dir = case("parent");
    dir.replace("short.inp", "A : 1", "A : 2");
    dir.replace("short.inp", "A(a) -> A(a) + RNA(a)", "R(r) -> NULL");
    let model = Model::load(dir.input()).unwrap();
    let mut direct = Simulation::new(&model, 123).unwrap();
    let out = dir.0.join("export");
    direct.run_to_with_cpp(1, &out).unwrap();
    assert!(
        Simulation::import_cpp_with_rng(&model, strip_rx1(&out), out.join("rng_state"))
            .err()
            .unwrap()
            .contains("require RX1")
    );
    let imported =
        Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
            .unwrap();
    assert_eq!(direct.snapshot(), imported.snapshot());
}

#[test]
fn observed_addition_preserves_the_first_declaration_across_serial_rule_order() {
    let dir = case("parent");
    dir.replace("short.inp", "RNA : 0", "RNA : 1");
    dir.replace(
        "short.inp",
        "end reactions",
        "observeLabel = net\nend reactions",
    );
    let base = Model::load(dir.input()).unwrap();
    let mut start = Simulation::new(&base, 123).unwrap();
    let out = dir.0.join("base");
    start.run_to_with_cpp(3, &out).unwrap();
    let added = extra_type(&dir, "C");
    dir.replace(
        "C.inp",
        "end reactions",
        "observeLabel = net\nend reactions",
    );
    let rate = dir.0.join("rate.inp");
    fs::write(&rate,"start reactions\nA(a) + R(r) <-> A(a!1).R(r!1)\nonRate3Dka = 1e8\noffRatekb = 0\nend reactions\n").unwrap();
    let all = Model::load_with_additions(dir.input(), &[&rate, &added, &rate]).unwrap();
    let mut native = Simulation::restore(&all, out.join("restart.rsdat")).unwrap();
    let mut serial =
        Simulation::import_cpp_with_rng(&all, out.join("restart.dat"), out.join("rng_state"))
            .unwrap();
    for (name, branch) in [("native", &mut native), ("cpp", &mut serial)] {
        let folder = dir.0.join(name);
        branch.run_to_with_cpp(6, &folder).unwrap();
        let data = fs::read_to_string(folder.join("observables_time.dat")).unwrap();
        assert_eq!(data.lines().last().unwrap().split_once(',').unwrap().1, "7");
        let mut next = Simulation::restore(&all, folder.join("restart.rsdat")).unwrap();
        let mut peer = Simulation::import_cpp_with_rng(
            &all,
            folder.join("restart.dat"),
            folder.join("rng_state"),
        )
        .unwrap();
        branch.step().unwrap();
        next.step().unwrap();
        peer.step().unwrap();
        assert_eq!(branch.snapshot(), next.snapshot());
        assert_eq!(branch.snapshot(), peer.snapshot());
    }
}

#[test]
fn stock_deletion_uses_separate_birth_records_for_a_replaced_product() {
    for product_first in [false, true] {
        let dir = case("parent");
        if product_first {
            dir.replace(
                "short.inp",
                "    A : 1\n    R : 1\n    RNA : 0",
                "    RNA : 1\n    A : 1\n    R : 1",
            );
        } else {
            dir.replace("short.inp", "RNA : 0", "RNA : 1");
        }
        dir.replace(
            "short.inp",
            "end reactions",
            "observeLabel = made\nRNA(a) -> NULL\nrate = 1e9\nobserveLabel = lost\nend reactions",
        );
        let model = Model::load(dir.input()).unwrap();
        let mut direct = Simulation::new(&model, 123).unwrap();
        let out = dir.0.join("export");
        direct.run_to_with_cpp(4, &out).unwrap();
        let mut imported =
            Simulation::import_cpp_with_rng(&model, strip_rx1(&out), out.join("rng_state"))
                .unwrap();
        assert_eq!(imported.particle_ids().last(), Some(ParticleId(6)));
        assert_eq!(imported.snapshot(), direct.snapshot());
        direct.step().unwrap();
        imported.step().unwrap();
        assert_eq!(imported.snapshot(), direct.snapshot());
    }
}

#[test]
fn successive_point_rates_clear_then_restore_free_and_bound_parent_births() {
    for (name, parent, born) in [
        ("parent", "A(a)", 3u64),
        ("bound_parent", "A(a!*).R(r!*)", 2),
    ] {
        let dir = case(name);
        dir.replace(
            "short.inp",
            "end reactions",
            "creationRadius = 2.5\nobserveLabel = made\nRNA(a) -> NULL\nrate = 0\nobserveLabel = lost\nend reactions",
        );
        let input = dir.input();
        let source = format!("{parent} -> {parent} + RNA(a)");
        let stop = dir.0.join("stop.inp");
        let resume = dir.0.join("resume.inp");
        fs::write(
            &stop,
            format!(
                "start reactions\n{source}\nrate = 0\nRNA(a) -> NULL\nrate = 1e9\nend reactions\n"
            ),
        )
        .unwrap();
        fs::write(
            &resume,
            format!(
                "start reactions\nRNA(a) -> NULL\nrate = 0\n{source}\nrate = 1e9\nend reactions\n"
            ),
        )
        .unwrap();
        let base = Model::load(&input).unwrap();
        let paused = Model::load_with_add(&input, &stop).unwrap();
        let active = Model::load_with_additions(&input, &[&stop, &resume]).unwrap();
        let mut start =
            Simulation::with_coordinates(&base, 123, Path::new(BASE).join(format!("{name}.txt")))
                .unwrap();
        let initial = dir.0.join("initial");
        start.run_to_with_cpp(3, &initial).unwrap();
        assert_eq!(start.population() as u64, 2 + born);
        let mut next = Simulation::restore(&paused, initial.join("restart.rsdat")).unwrap();
        let mut imported = Simulation::import_cpp_with_rng(
            &paused,
            initial.join("restart.dat"),
            initial.join("rng_state"),
        )
        .unwrap();
        let middle = dir.0.join("middle");
        next.run_to_with_cpp(5, &middle).unwrap();
        imported.run_to(5, dir.0.join("imported")).unwrap();
        assert_eq!(next.snapshot(), imported.snapshot());
        assert_eq!(next.population(), 2);
        assert!(next.snapshot().starts_with("NERDSS-RS 38 "));
        let text = fs::read_to_string(middle.join("observables_time.dat")).unwrap();
        assert!(text
            .lines()
            .last()
            .unwrap()
            .ends_with(&format!(",-{born},{born}")));
        let mut final_run = Simulation::restore(&active, middle.join("restart.rsdat")).unwrap();
        let mut read = Simulation::import_cpp_with_rng(
            &active,
            middle.join("restart.dat"),
            middle.join("rng_state"),
        )
        .unwrap();
        let error =
            Simulation::import_cpp_with_rng(&active, strip_rx1(&middle), middle.join("rng_state"))
                .err()
                .unwrap();
        assert!(error.contains("RX1"), "{error}");
        for i in 1..=3 {
            final_run.step().unwrap();
            read.step().unwrap();
            assert_eq!(final_run.population(), 2 + i);
            assert_eq!(final_run.snapshot(), read.snapshot());
        }
        assert_eq!(
            final_run.particle_ids().collect::<Vec<_>>(),
            [0, 1, born + 2, born + 3, born + 4].map(ParticleId)
        );
        // A replacement is effective only when the solver steps.
        let mut both = Simulation::restore(&active, initial.join("restart.rsdat")).unwrap();
        let cut = dir.0.join("no_steps");
        let mut one = Simulation::restore(&paused, initial.join("restart.rsdat")).unwrap();
        one.run_to_with_cpp(3, &cut).unwrap();
        let mut via = Simulation::restore(&active, cut.join("restart.rsdat")).unwrap();
        for _ in 0..3 {
            both.step().unwrap();
            via.step().unwrap();
            start.step().unwrap();
            assert_eq!(both.snapshot(), via.snapshot());
            assert_eq!(
                both.particle_centers().collect::<Vec<_>>(),
                start.particle_centers().collect::<Vec<_>>()
            );
        }
    }
}

#[test]
fn point_population_replacements_require_one_original_rate() {
    let dir = case("parent");
    let change = dir.0.join("edit.inp");
    let source = "A(a) -> A(a) + RNA(a)";
    for invalid in [
        format!("{source}\nrate = -1"),
        format!("{source}\nrate = 1\ncreationRadius = 3"),
        format!("{source}\nonRate3Dka = 1"),
        format!("{source}\nrate = 1\n{source}\nrate = 2"),
        "A(a) -> A(a) + R(r)\nrate = 1".to_string(),
        "RNA(a) -> NULL\nrate = 0".to_string(),
    ] {
        fs::write(
            &change,
            format!("start reactions\n{invalid}\nend reactions\n"),
        )
        .unwrap();
        assert!(
            Model::load_with_add(dir.input(), &change).is_err(),
            "{invalid}"
        );
    }
    dir.replace(
        "short.inp",
        "end reactions",
        &format!("{source}\nrate = 0\ncreationRadius = 2\nend reactions"),
    );
    fs::write(
        &change,
        format!("start reactions\n{source}\nrate = 1\nend reactions\n"),
    )
    .unwrap();
    assert!(Model::load_with_add(dir.input(), &change).is_err());
}

#[test]
fn point_coupled_removal_edits_keep_release_and_free_sink_separate() {
    let dir = case("bound_parent");
    let text = fs::read_to_string(dir.input()).unwrap();
    let prefix = text.split_once("    A(a!*)").unwrap().0;
    fs::write(dir.input(), format!("{prefix}    observeLabel = net\n    coupledRxnLabel = gone\n    kcat = 1e9\n    A(a) -> NULL\n    rate = 0\n    rxnLabel = gone\n    observeLabel = net\nend reactions\n")).unwrap();
    let base = Model::load(dir.input()).unwrap();
    let mut initial =
        Simulation::with_coordinates(&base, 123, Path::new(BASE).join("bound_parent.txt")).unwrap();
    let bound = dir.0.join("bound");
    initial.run_to_with_cpp(1, &bound).unwrap();
    assert_eq!(initial.links().count(), 1);
    for (name, kcat, off, free, count) in [
        ("released", "1e9", "0", "0", 1),
        ("retained", "0", "1e9", "0", 2),
        ("removed", "0", "1e9", "1e9", 1),
    ] {
        let change = dir.0.join("change.inp");
        fs::write(&change, format!("start reactions\nA(a) + R(r) <-> A(a!1).R(r!1)\nonRate3Dka=0\noffRatekb={off}\nkcat={kcat}\nA(a) -> NULL\nrate={free}\nend reactions\n")).unwrap();
        let model = Model::load_with_add(dir.input(), &change).unwrap();
        let mut direct = Simulation::restore(&model, bound.join("restart.rsdat")).unwrap();
        let mut other = Simulation::import_cpp_with_rng(
            &model,
            bound.join("restart.dat"),
            bound.join("rng_state"),
        )
        .unwrap();
        for step in 2..=3 {
            direct.step().unwrap();
            other.step().unwrap();
            let n = if step == 2 && name == "removed" {
                2
            } else {
                count
            };
            assert_eq!(direct.population(), n, "{name} at {step}");
            assert_eq!(direct.snapshot(), other.snapshot());
        }
    }
}

#[test]
fn resident_point_products_do_not_reserve_ids_between_template_batches() {
    let tmp = case("bound_parent");
    tmp.replace(
        "short.inp",
        "end reactions",
        "RNA(a) -> NULL\nrate = 1e9\nend reactions",
    );
    let base = Model::load(tmp.input()).unwrap();
    let mut parent =
        Simulation::with_coordinates(&base, 123, Path::new(BASE).join("bound_parent.txt")).unwrap();
    let initial = tmp.0.join("initial");
    parent.run_to_with_cpp(4, &initial).unwrap();
    let c = extra_type(&tmp, "C");
    let d = extra_type(&tmp, "D");
    let product = |a: &str, b: &str| {
        let path = tmp.0.join(format!("{a}{b}.inp"));
        fs::write(&path,format!("start reactions\n{a}(r) + {b}(r) <-> {a}(r!1).{b}(r!1)\nonRate3Dka=10\noffRatekb=1\nsigma=2\nend reactions\n")).unwrap();
        path
    };
    let rc = product("R", "C");
    let cd = product("C", "D");
    let first = Model::load_with_additions(tmp.input(), &[&c, &rc]).unwrap();
    let mut middle = Simulation::restore(&first, initial.join("restart.rsdat")).unwrap();
    assert!(middle
        .particle_ids()
        .map(|p| p.0)
        .eq(parent.particle_ids().map(|p| p.0).chain([5, 6])));
    let cut = tmp.0.join("cut");
    middle.run_to_with_cpp(6, &cut).unwrap();
    let all = Model::load_with_additions(tmp.input(), &[&c, &rc, &d, &cd]).unwrap();
    let mut end = Simulation::restore(&all, cut.join("restart.rsdat")).unwrap();
    assert!(end
        .particle_ids()
        .map(|p| p.0)
        .eq(middle.particle_ids().map(|p| p.0).chain([9, 10])));
    let mut serial =
        Simulation::import_cpp_with_rng(&all, cut.join("restart.dat"), cut.join("rng_state"))
            .unwrap();
    let final_cut = tmp.0.join("expanded");
    end.run_to_with_cpp(6, &final_cut).unwrap();
    let mut resume = Simulation::restore(&all, final_cut.join("restart.rsdat")).unwrap();
    for _ in 6..10 {
        end.step().unwrap();
        resume.step().unwrap();
        serial.step().unwrap();
        assert!(end.snapshot() == resume.snapshot());
        assert!(end.particle_ids().eq(serial.particle_ids()));
        assert!(end.links().eq(serial.links()));
    }
}

fn box_population(rows: &str, binding: bool) -> Temp {
    let tmp = case("parent");
    let original = fs::read_to_string(tmp.input()).unwrap();
    let (head, reactions) = original.split_once("start reactions").unwrap();
    let head = head
        .replace("1612,1612,1612", "96,96,96")
        .replace("10 #us", "0.1 #us")
        .replace("    RNA : 0\n", "")
        .replace(
            "end parameters",
            "    checkPoint = 1\n    RNGwrite = 1\nend parameters",
        );
    let pair = if binding {
        reactions.split_once("    A(a) ->").unwrap().0
    } else {
        "\n"
    };
    fs::write(
        tmp.input(),
        format!("{head}start reactions{pair}{rows}\nend reactions\n"),
    )
    .unwrap();
    tmp
}

#[test]
fn free_targets_without_a_wall_count_actual_survivors_before_each_source() {
    let rows = "A(a) -> NULL\n rate = 1e9\nR(r) -> NULL\n rate = -1\nNULL -> A(a)\n rate = -1\nNULL -> R(r)\n rate = 20";
    let tmp = box_population(rows, false);
    let m = Model::load(tmp.input()).unwrap();
    let mut s =
        Simulation::with_coordinates(&m, 123, Path::new(BASE).join("bound_parent.txt")).unwrap();
    let mut surplus = false;
    for step in 1..=10 {
        let prior = s.particle_ids().collect::<Vec<_>>();
        s.step().unwrap();
        let snap = s.snapshot();
        let kinds = snap
            .lines()
            .skip(3)
            .take(s.population())
            .map(|r| r.split_whitespace().nth(1).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(kinds.iter().filter(|&&k| k == "0").count(), 1);
        assert!(kinds.contains(&"1"));
        assert_eq!(s.particle_ids().filter(|id| prior.contains(id)).count(), 1);
        surplus |= s.population() > 2;
        let dir = tmp.0.join(format!("cut-{step}"));
        s.run_to_with_cpp(step, &dir).unwrap();
        let mut native = Simulation::restore(&m, dir.join("restart.rsdat")).unwrap();
        let mut paired =
            Simulation::import_cpp_with_rng(&m, dir.join("restart.dat"), dir.join("rng_state"))
                .unwrap();
        if step < 10 {
            let mut direct = s.clone();
            direct.step().unwrap();
            native.step().unwrap();
            paired.step().unwrap();
            assert_eq!(direct.snapshot(), native.snapshot());
            assert_eq!(direct.snapshot(), paired.snapshot());
        }
    }
    assert!(surplus);
    let original = fs::read_to_string(tmp.input()).unwrap();
    fs::write(tmp.input(), original.replace("rate = -1", "rate = -2")).unwrap();
    assert!(Model::load(tmp.input()).is_err());
}

#[test]
fn binding_accepts_a_free_source_and_replenishes_only_unbound_copies() {
    for (name, rows) in [
        ("ordinary", "    NULL -> A(a)\n    rate = 20"),
        (
            "bound",
            "    A(a) -> NULL\n    rate = 0\n    NULL -> A(a)\n    rate = -1",
        ),
    ] {
        let d = box_population(rows, true);
        let model = Model::load(d.input()).unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 123, Path::new(BASE).join("bound_parent.txt"))
                .unwrap();
        for step in 1..=10 {
            sim.step().unwrap();
            assert_eq!(sim.links().count(), 1);
            if name == "bound" {
                assert_eq!(sim.population(), if step == 1 { 2 } else { 3 });
            } else {
                assert!(sim.population() > 2);
            }
            let cut = d.0.join(format!("{name}-{step}"));
            sim.run_to_with_cpp(step, &cut).unwrap();
            let mut native = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
            let mut serial = Simulation::import_cpp_with_rng(
                &model,
                cut.join("restart.dat"),
                cut.join("rng_state"),
            )
            .unwrap();
            if step < 10 {
                let mut direct = sim.clone();
                direct.step().unwrap();
                native.step().unwrap();
                serial.step().unwrap();
                assert_eq!(native.snapshot(), direct.snapshot());
                assert_eq!(serial.snapshot(), direct.snapshot());
            }
        }
    }
}

#[test]
fn released_monomer_counts_towards_the_free_source_target() {
    let d = box_population("    NULL -> A(a)\n    rate = -1", true);
    let text = fs::read_to_string(d.input()).unwrap();
    fs::write(d.input(), text.replace("offRatekb = 0", "offRatekb = 1e9")).unwrap();
    let m = Model::load(d.input()).unwrap();
    let mut s =
        Simulation::with_coordinates(&m, 123, Path::new(BASE).join("bound_parent.txt")).unwrap();
    s.step().unwrap();
    assert_eq!(s.links().count(), 1);
    let out = d.0.join("bound");
    s.run_to_with_cpp(1, &out).unwrap();
    let mut back =
        Simulation::import_cpp_with_rng(&m, out.join("restart.dat"), out.join("rng_state"))
            .unwrap();
    s.step().unwrap();
    back.step().unwrap();
    assert_eq!(s.links().count(), 0);
    assert_eq!(s.population(), 2);
    assert_eq!(s.snapshot(), back.snapshot());
}

#[test]
fn recorded_pair_history_outlives_the_last_released_partner() {
    let dir = case("bound_parent");
    let text = fs::read_to_string(dir.input()).unwrap();
    let prefix = text.split_once("    A(a!*)").unwrap().0;
    fs::write(dir.input(), format!("{prefix}    coupledRxnLabel = gone\n    kcat = 1e9\n    R(r) -> NULL\n    rate = 0\n    rxnLabel = gone\nend reactions\n")).unwrap();
    let file = dir.0.join("R.mol");
    let mut template = fs::read_to_string(&file).unwrap();
    template.push_str("\ncountTransition=true\ntransitionMatrixSize=4\n");
    fs::write(file, template).unwrap();
    let model = Model::load(dir.input()).unwrap();
    let mut direct =
        Simulation::with_coordinates(&model, 123, Path::new(BASE).join("bound_parent.txt"))
            .unwrap();
    for step in 0..=2 {
        let out = dir.0.join(format!("cut{step}"));
        direct.run_to_with_cpp(step, &out).unwrap();
        assert_eq!(direct.links().count(), usize::from(step == 1));
        assert_eq!(direct.population(), if step == 2 { 1 } else { 2 });
        let expected = direct.snapshot();
        for path in [out.join("restart.dat"), strip_rx1(&out)] {
            let mut recovered =
                Simulation::import_cpp_with_rng(&model, path, out.join("rng_state")).unwrap();
            assert_eq!(recovered.snapshot(), expected);
            let mut tail = direct.clone();
            recovered.step().unwrap();
            tail.step().unwrap();
            assert_eq!(tail.snapshot(), recovered.snapshot());
        }
    }
    let cut = dir.0.join("cut2");
    let text = fs::read_to_string(cut.join("restart.dat")).unwrap();
    let r = text
        .split_once("\n1 R\n")
        .unwrap()
        .1
        .split_once("\n2 RNA\n")
        .unwrap()
        .0;
    let (times, matrix) = r.rsplit_once("\n\n ").unwrap();
    assert!(!times.ends_with("\n0\n0\n0\n0"));
    assert_ne!(matrix.split_whitespace().next(), Some("0"));
    for cell in ["99999 0 0 0", "0 1 0 0"] {
        let (_, rest) = matrix.split_once('\n').unwrap();
        let bad = text.replace(r, &format!("{times}\n\n {cell}\n{rest}"));
        fs::write(cut.join("bad.dat"), bad).unwrap();
        let error =
            Simulation::import_cpp_with_rng(&model, cut.join("bad.dat"), cut.join("rng_state"))
                .err()
                .unwrap();
        assert!(
            error.contains("unreachable assembly transition count"),
            "{error}"
        );
    }
}

#[test]
fn depleted_pair_cuts_can_be_exported_again() {
    let d = box_population(
        "    A(a) -> NULL\n    rate = 1e12\n    R(r) -> NULL\n    rate = 1e12",
        true,
    );
    let model = Model::load(d.input()).unwrap();
    let mut direct = Simulation::new(&model, 1).unwrap();
    let cut = d.0.join("cut");
    direct.run_to_with_cpp(1, &cut).unwrap();
    assert_eq!(direct.population(), 0);
    let native = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
    let tagged =
        Simulation::import_cpp_with_rng(&model, cut.join("restart.dat"), cut.join("rng_state"))
            .unwrap();
    let reference = d.0.join("reference");
    let start = direct.snapshot();
    direct.run_to(3, &reference).unwrap();
    for (name, mut sim) in [("native", native), ("tagged", tagged)] {
        assert_eq!(sim.snapshot(), start);
        let path = d.0.join(name);
        sim.run_to_with_cpp(3, &path).unwrap();
        assert_eq!(direct.snapshot(), sim.snapshot());
        for file in [
            "copy_numbers_time.dat",
            "rng_state",
            "final_coords.xyz",
            "restart.rsdat",
        ] {
            assert_eq!(
                fs::read(reference.join(file)).unwrap(),
                fs::read(path.join(file)).unwrap(),
                "{name} {file}"
            );
        }
        let again = Simulation::import_cpp_with_rng(
            &model,
            path.join("restart.dat"),
            path.join("rng_state"),
        )
        .unwrap();
        assert_eq!(again.snapshot(), direct.snapshot());
    }
}
