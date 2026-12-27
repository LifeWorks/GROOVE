//! Reaction controls exported by gui.py. Use the original templates and defaults.
mod common;
use common::Temp;
use nerdss_rs::{Model, Simulation};
use std::{fs, path::Path};

const GUI: &str = "tests/fixtures/gui";

fn points(case: &str) -> Temp {
    let dir = Temp::new();
    let file = Path::new(GUI).join(format!("{case}.inp"));
    for name in ["A.mol", "B.mol"] {
        fs::copy(file.parent().unwrap().join(name), dir.0.join(name)).unwrap();
    }
    fs::copy(file, dir.input()).unwrap();
    dir
}

#[test]
fn crowded_contact_origins_are_valid_at_every_serial_restart() {
    let root = Path::new("tests/fixtures/point_types/crowded");
    let model = Model::load(root.join("model.inp")).unwrap();
    let dir = Temp::new();
    let path = dir.0.join("step.rsdat");
    for seed in [1, 17, 123] {
        let mut direct = Simulation::with_coordinates(&model, seed, root.join("coords")).unwrap();
        let mut resumed = direct.clone();
        for step in 1..=model.last_iteration() {
            direct.step().unwrap();
            resumed.step().unwrap();
            let snapshot = direct.snapshot();
            assert_eq!(resumed.snapshot(), snapshot, "{seed} at {step}");
            fs::write(&path, &snapshot).unwrap();
            resumed = Simulation::restore(&model, &path).unwrap();
            assert_eq!(resumed.snapshot(), snapshot, "{seed} at {step}");
        }
    }
}

#[test]
fn exported_point_models_recover_their_exact_state() {
    for case in ["bind", "macro", "state/coupled", "child"] {
        let dir = points(case);
        let model = Model::load(dir.input()).unwrap();
        assert!(model.uses_dynamic_pairs() && !model.uses_assembly());
        let mut sim = Simulation::new(&model, 207).unwrap();
        assert!(sim.snapshot().starts_with("NERDSS-RS 26 "));
        let cpp = dir.0.join("cpp");
        let mut outgoing = sim.clone();
        outgoing.run_to_with_cpp(4, &cpp).unwrap();
        let imported =
            Simulation::import_cpp_with_rng(&model, cpp.join("restart.dat"), cpp.join("rng_state"))
                .unwrap();
        assert_eq!(outgoing.snapshot(), imported.snapshot(), "{case}");
        let mut full = sim.clone();
        full.run_to(10, dir.0.join("full")).unwrap();
        sim.run_to(4, dir.0.join("first")).unwrap();
        let mut last = Simulation::restore(&model, dir.0.join("first/restart.rsdat")).unwrap();
        last.run_to(10, dir.0.join("last")).unwrap();
        assert_eq!(full.snapshot(), last.snapshot(), "{case}");
        let read = |part: &str| {
            fs::read_to_string(dir.0.join(part).join("transition_matrix_time.dat")).unwrap()
        };
        for block in read("last").split("time: ").skip(2) {
            assert!(read("full").contains(block), "{case}");
        }
    }
}

fn contact_pair() -> Temp {
    let dir = points("bind");
    dir.replace("short.inp", "A : 12", "A : 1");
    dir.replace("short.inp", "B : 4", "B : 1");
    let rows = fs::read_to_string("tests/fixtures/pair/contact.txt")
        .unwrap()
        .replace("COM    R", "COM    B");
    fs::write(dir.0.join("contact.txt"), rows).unwrap();
    dir
}

#[test]
fn a_rotating_pair_keeps_clocks_through_a_rate_change_and_release() {
    let dir = contact_pair();
    let model = Model::load(dir.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&model, 1, dir.0.join("contact.txt")).unwrap();
    sim.step().unwrap();
    assert_eq!(sim.links().count(), 1);
    let p = dir.0.join("bound");
    fs::write(&p, sim.snapshot()).unwrap();
    let mut recovered = Simulation::restore(&model, &p).unwrap();
    sim.step().unwrap();
    recovered.step().unwrap();
    assert_eq!(sim.snapshot(), recovered.snapshot());
    assert_eq!(sim.links().count(), 1);
    let positions: Vec<_> = sim.particle_centers().map(|(_, p)| p).collect();
    let length = (0..3)
        .map(|d| (positions[1][d] - positions[0][d]).powi(2))
        .sum::<f64>()
        .sqrt();
    assert!((length - 2.).abs() < 1e-12);
    assert!((positions[0][1] - positions[1][1]).abs() > 1e-6);
    let rates = dir.0.join("rates.inp");
    fs::write(
        &rates,
        "start reactions\nA(s)+B(s)<->A(s!1).B(s!1)\nonRate3Dka = 988.19\noffRatekb = 1e9\nend reactions\n",
    ).unwrap();
    let updated = Model::load_with_add(dir.input(), rates).unwrap();
    let mut split = Simulation::restore(&updated, &p).unwrap();
    assert!(split.snapshot().starts_with("NERDSS-RS 27 "));
    split.run_to(2, dir.0.join("release")).unwrap();
    assert_eq!(split.links().count(), 0);
    let mut resume = Simulation::restore(&updated, dir.0.join("release/restart.rsdat")).unwrap();
    split.run_to(10, dir.0.join("after")).unwrap();
    resume.run_to(10, dir.0.join("restart")).unwrap();
    assert_eq!(split.snapshot(), resume.snapshot());
    let read = |part: &str| {
        fs::read_to_string(dir.0.join(part).join("transition_matrix_time.dat")).unwrap()
    };
    assert_eq!(read("after"), read("restart"));
    assert!(read("release").contains("size of the cluster:1\n 1e-07 2e-07"));
}

#[test]
fn point_defaults_do_not_enable_unsupported_geometry() {
    for (key, old, new) in [
        (
            "short.inp",
            "excludeVolumeBound = False",
            "excludeVolumeBound = True",
        ),
        ("short.inp", "loopCoopFactor = 1", "loopCoopFactor = 2"),
        ("short.inp", "length3Dto2D = 10", "length3Dto2D = 0"),
        ("short.inp", "assocAngles = [nan", "assocAngles = [1"),
        ("A.mol", "Dr = [0.1,0.1,0.1]", "Dr = [0.1,0.1,0.2]"),
        ("A.mol", "s\t0\t0\t0", "s\t1\t0\t0"),
    ] {
        let dir = points("bind");
        dir.replace(key, old, new);
        assert!(Model::load(dir.input()).is_err(), "{new}");
    }
}

#[test]
fn ordinary_and_recorded_point_versions_are_distinct() {
    let plain = Temp::case("pair");
    let model = Model::load(plain.input()).unwrap();
    let initial = Simulation::new(&model, 1).unwrap().snapshot();
    assert!(initial.starts_with("NERDSS-RS 4 "));
    let dir = contact_pair();
    let recorded = Model::load(dir.input()).unwrap();
    let initial_recorded = Simulation::new(&recorded, 1).unwrap().snapshot();
    for (version, wrong, data, target) in [
        ("4", "26", initial, &model),
        ("26", "4", initial_recorded, &recorded),
    ] {
        let path = dir.0.join("different");
        fs::write(
            &path,
            data.replacen(
                &format!("NERDSS-RS {version} "),
                &format!("NERDSS-RS {wrong} "),
                1,
            ),
        )
        .unwrap();
        assert!(Simulation::restore(target, path)
            .err()
            .unwrap()
            .contains("point transition"));
    }
    for name in ["A.mol", "B.mol"] {
        dir.replace(name, "countTransition = True", "countTransition = False");
    }
    assert!(dir
        .cmd()
        .args(["-f", "short.inp", "--check"])
        .output()
        .unwrap()
        .status
        .success());
    let off = Model::load(dir.input()).unwrap();
    let mut a = Simulation::with_coordinates(&recorded, 1, dir.0.join("contact.txt")).unwrap();
    let mut b = Simulation::with_coordinates(&off, 1, dir.0.join("contact.txt")).unwrap();
    for _ in 0..10 {
        a.step().unwrap();
        b.step().unwrap();
        assert_eq!(
            a.particle_centers().collect::<Vec<_>>(),
            b.particle_centers().collect::<Vec<_>>()
        );
        assert_eq!(a.links().collect::<Vec<_>>(), b.links().collect::<Vec<_>>());
        assert_eq!(a.snapshot().lines().nth(2), b.snapshot().lines().nth(2));
    }
}

#[test]
fn declaration_labels_survive_serial_exchange_without_an_observable() {
    for case in ["bind", "state/switch"] {
        let dir = points(case);
        for file in ["A.mol", "B.mol"] {
            dir.replace(file, "countTransition = True", "countTransition = False");
        }
        let plain = Model::load(dir.input()).unwrap();
        dir.replace(
            "short.inp",
            "end reactions",
            "    rxnLabel = custom\nend reactions",
        );
        let labeled = Model::load(dir.input()).unwrap();
        let mut reference = Simulation::new(&plain, 207).unwrap();
        let mut trial = Simulation::new(&labeled, 207).unwrap();
        let out = dir.0.join("exchange");
        trial.run_to_with_cpp(4, &out).unwrap();
        let record = out.join("restart.dat");
        let text = fs::read_to_string(&record).unwrap();
        assert!(text.contains("\n0 0 custom\n"));
        let mut imported =
            Simulation::import_cpp_with_rng(&labeled, &record, out.join("rng_state")).unwrap();
        fs::write(&record, text.replace("0 0 custom", "0 0 other")).unwrap();
        assert!(Simulation::import_cpp(&labeled, &record, 207).is_err());
        for _ in 0..4 {
            reference.step().unwrap();
        }
        for _ in 4..10 {
            reference.step().unwrap();
            trial.step().unwrap();
            imported.step().unwrap();
            assert_eq!(trial.snapshot(), imported.snapshot(), "{case}");
            assert_eq!(
                trial.particle_centers().collect::<Vec<_>>(),
                reference.particle_centers().collect::<Vec<_>>()
            );
            assert_eq!(
                trial.snapshot().lines().nth(2),
                reference.snapshot().lines().nth(2)
            );
        }
    }
}

#[test]
fn duplicate_and_unresolved_labels_remain_errors() {
    let dir = points("state/coupled");
    dir.replace("short.inp", "    kcat", "    rxnLabel = change\n    kcat");
    assert!(Model::load(dir.input())
        .err()
        .unwrap()
        .contains("duplicate reaction label"));
    dir.replace(
        "short.inp",
        "    rxnLabel = change\n    kcat",
        "    rxnLabel = bind\n    kcat",
    );
    Model::load(dir.input()).unwrap();
    dir.replace(
        "short.inp",
        "coupledRxnLabel = change",
        "coupledRxnLabel = bind",
    );
    assert!(Model::load(dir.input()).is_err());
}

#[test]
fn standalone_parent_creation_follows_the_observed_birth_sequence() {
    let dir = points("parent");
    let model = Model::load(dir.input()).unwrap();
    assert!(!model.uses_dynamic_pairs());
    let mut trial = Simulation::new(&model, 207).unwrap();
    let initial = trial.particle_centers().collect::<Vec<_>>();
    let saved = dir.0.join("saved");
    let mut resumed = None::<Simulation>;
    // Unmodified serial GUI reference. The first birth uses the fourth A.
    for (step, count) in [17, 17, 18, 20, 20, 20, 23, 24, 26, 29]
        .into_iter()
        .enumerate()
    {
        trial.step().unwrap();
        assert_eq!(trial.population(), count, "step {}", step + 1);
        if step == 0 {
            let after = trial.particle_centers().collect::<Vec<_>>();
            assert_eq!(initial[3], after[3]);
            assert_eq!(after[16].0 .0, 16);
            let r2 = (0..3)
                .map(|i| (after[3].1[i] - after[16].1[i]).powi(2))
                .sum::<f64>();
            assert!((r2 - 1.).abs() < 1e-12);
        }
        if let Some(recovery) = &mut resumed {
            recovery.step().unwrap();
            assert_eq!(trial.snapshot(), recovery.snapshot());
        }
        if step == 3 {
            fs::write(&saved, trial.snapshot()).unwrap();
            resumed = Some(Simulation::restore(&model, &saved).unwrap());
        }
    }
}

#[test]
fn standalone_creation_skips_used_parents_and_rejects_impossible_placement() {
    let dir = points("parent");
    dir.replace("short.inp","rate = 1000000","rate = 1e9\n    creationRadius = 0\n    rxnLabel = first\n    A(s) -> A(s) + B(s)\n    rate = 1e9");
    let model = Model::load(dir.input()).unwrap();
    let mut trial = Simulation::new(&model, 7).unwrap();
    trial.step().unwrap();
    assert_eq!(trial.population(), 28);
    let centers: Vec<_> = trial.particle_centers().map(|(_, p)| p).collect();
    for p in &centers[..12] {
        assert!(centers[16..].contains(p));
    }
    dir.replace("short.inp", "creationRadius = 0", "creationRadius = 200");
    let model = Model::load(dir.input()).unwrap();
    let mut trial = Simulation::new(&model, 7).unwrap();
    let before = trial.snapshot();
    assert!(trial
        .step()
        .unwrap_err()
        .contains("failed to place a child"));
    assert_eq!(trial.snapshot(), before);
    dir.replace("short.inp", "A(s) -> A(s) + B(s)", "A(s) -> B(s) + A(s)");
    assert!(Model::load(dir.input()).is_err());
}

#[test]
fn contact_changes_state_without_adding_bonds_and_recovers_between_directions() {
    // The explicit forward and reverse controls both react with seed 3.
    for (case, seed, second) in [("convert", 1, "2e-07,1,0,1"), ("reverse", 3, "2e-07,1,1,0")] {
        let dir = points(&format!("state/{case}"));
        let model = Model::load(dir.input()).unwrap();
        let mut full =
            Simulation::with_coordinates(&model, seed, Path::new(GUI).join("state/contact.txt"))
                .unwrap();
        let mut first = full.clone();
        let initial = full.particle_centers().collect::<Vec<_>>();
        first.run_to(1, dir.0.join("first")).unwrap();
        assert!(first.snapshot().starts_with("NERDSS-RS 29 "));
        assert_eq!(first.particle_centers().collect::<Vec<_>>(), initial);
        assert_eq!(
            first
                .particle_states()
                .map(|(id, s)| (id.0, s[0]))
                .collect::<Vec<_>>(),
            [(0, 0), (1, 1)]
        );
        assert_eq!(first.links().count(), 0);
        assert_eq!(first.association_count(), 0);
        let mut split = Simulation::restore(&model, dir.0.join("first/restart.rsdat")).unwrap();
        split.run_to(10, dir.0.join("last")).unwrap();
        full.run_to(10, dir.0.join("full")).unwrap();
        assert_eq!(full.snapshot(), split.snapshot());
        assert_eq!(full.links().count(), 0);
        assert_eq!(full.association_count(), 0);
        let data = fs::read_to_string(dir.0.join("full/copy_numbers_time.dat")).unwrap();
        let rows: Vec<_> = data.lines().collect();
        assert_eq!(
            &rows[..4],
            &[
                "Time (s),A(s),B(s~U),B(s~P)",
                "0,1,1,0",
                "1e-07,1,0,1",
                second
            ]
        );
        if case == "reverse" {
            // Both sites are free at step two. Their prior survival
            // distinguishes this from a fresh third capture (#132).
            assert!(rows[3..].iter().all(|r| r.ends_with(",1,1,0")));
        }
        for line in &rows[1..] {
            assert!(
                line.ends_with(",1,1,0") || line.ends_with(",1,0,1"),
                "{line}"
            );
        }
    }
}

#[test]
fn contact_changes_preserve_the_participants_and_select_a_single_site() {
    for (old, new) in [
        ("B(s~P)", "B(s~U)"),
        ("B(s~P)", "B(s)"),
        ("B(s~P)", "A(s)"),
        ("A(s) + B(s~P)", "B(s~P) + B(s~P)"),
        (
            "onRate3Dka = 988.19",
            "onRate3Dka = 988.19\n    offRatekb = 10",
        ),
        (
            "onRate3Dka = 988.19",
            "onRate3Dka = 988.19\n    coupledRxnLabel = missing",
        ),
    ] {
        let dir = points("state/convert");
        dir.replace("short.inp", old, new);
        assert!(Model::load(dir.input()).is_err(), "{new}");
    }
    let dir = points("state/reverse");
    dir.replace("short.inp", "    offRatekb = 99.15", "    offRatekb = 0");
    dir.replace("short.inp", "B : 1 (s~U)", "B : 1 (s~P)");
    let model = Model::load(dir.input()).unwrap();
    let mut full =
        Simulation::with_coordinates(&model, 1, Path::new(GUI).join("state/contact.txt")).unwrap();
    full.run_to(10, dir.0.join("off")).unwrap();
    let counts = fs::read_to_string(dir.0.join("off/copy_numbers_time.dat")).unwrap();
    assert!(counts.lines().skip(1).all(|line| line.ends_with(",1,0,1")));
}

#[test]
fn distant_planar_survivor_does_not_come_from_a_committed_conversion() {
    let dir = points("state/reverse");
    for name in ["A.mol", "B.mol"] {
        dir.replace(name, "D = [10,10,10]", "isLipid = true\nD = [2,2,0]");
        dir.replace(name, "Dr = [0.1,0.1,0.1]", "Dr = [0,0,0]");
    }
    let model = Model::load(dir.input()).unwrap();
    let coords = dir.0.join("in.txt");
    fs::write(
        &coords,
        concat!(
            "ATOM      1 COM    A     1      -2.620   0.000 -50.000\n",
            "ATOM      2 COM    B     2       2.620   0.000 -50.000\n"
        ),
    )
    .unwrap();
    let mut sim = Simulation::with_coordinates(&model, 3, coords).unwrap();
    let path = dir.0.join("first");
    sim.run_to_with_cpp(1, &path).unwrap();
    let positions = sim.particle_centers().map(|(_, p)| p).collect::<Vec<_>>();
    assert!((positions[0][0] - positions[1][0]).abs() > 2.);
    let file = path.join("restart.dat");
    let text = fs::read_to_string(&file).unwrap();
    let (head, tail) = text.split_once(" PC1 ").unwrap();
    let (marker, rest) = tail.split_once('\n').unwrap();
    assert_eq!(marker.split_whitespace().nth(2), Some("1"));
    fs::write(&file, format!("{head}\n{rest}")).unwrap();
    let mut saved = Simulation::import_cpp_with_rng(&model, &file, path.join("rng_state")).unwrap();
    assert_eq!(saved.snapshot(), sim.snapshot());
    saved.step().unwrap();
    sim.step().unwrap();
    assert_eq!(saved.snapshot(), sim.snapshot());
}

#[test]
fn planar_and_mixed_changes_move_only_mobile_axes_and_retain_the_input_channel() {
    for planar in ["AB", "A", "B"] {
        let dir = points("state/reverse");
        dir.replace(
            "short.inp",
            "end reactions",
            "observeLabel=net\nend reactions",
        );
        let mut coords = String::new();
        for (i, key) in ['A', 'B'].into_iter().enumerate() {
            let name = format!("{key}.mol");
            let mass = 1 + i * 2;
            dir.replace(
                &name,
                "checkOverlap = True",
                &format!("mass = {mass}\ncheckOverlap = True"),
            );
            let z = if planar.contains(key) {
                dir.replace(&name, "D = [10,10,10]", "isLipid = true\nD = [2,2,0]");
                dir.replace(&name, "Dr = [0.1,0.1,0.1]", "Dr = [0,0,0]");
                -50.
            } else {
                -48.8
            };
            let x = if i == 0 { -1.1 } else { 1.1 };
            let serial = i + 1;
            coords += &format!(
                "ATOM  {serial:5} COM    {key} {serial:5}    {x:8.3}{:8.3}{z:8.3}\n",
                0.
            );
        }
        let file = dir.0.join("separated.txt");
        fs::write(&file, coords).unwrap();
        let model = Model::load(dir.input()).unwrap();
        let mut sim = (1..=64)
            .find_map(|seed| {
                let mut trial = Simulation::with_coordinates(&model, seed, &file).unwrap();
                trial.step().unwrap();
                let switched = trial.particle_states().nth(1).unwrap().1[0] == 1;
                switched.then_some(trial)
            })
            .expect("first-step conversion");
        let pos = sim.particle_centers().map(|(_, p)| p).collect::<Vec<_>>();
        let separation = (0..3)
            .map(|k| (pos[0][k] - pos[1][k]).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!((separation - 2.).abs() < 1e-12);
        assert!((pos[0][0] + 3. * pos[1][0] - 2.2).abs() < 1e-12);
        for (i, key) in ['A', 'B'].into_iter().enumerate() {
            if planar.contains(key) {
                assert_eq!(pos[i][2], -50.);
            } else {
                assert!((-50. ..-48.8).contains(&pos[i][2]));
            }
        }
        let out = dir.0.join("first");
        sim.run_to_with_cpp(1, &out).unwrap();
        let mut native = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
        let mut text =
            Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        for _ in 1..=6 {
            assert_eq!(native.snapshot(), sim.snapshot());
            assert_eq!(text.snapshot(), sim.snapshot());
            sim.step().unwrap();
            native.step().unwrap();
            text.step().unwrap();
        }
    }
}

#[test]
fn contact_switches_conserve_mass_center_with_unequal_mobilities() {
    let dir = points("state/convert");
    for (name, mass) in [("A.mol", 1), ("B.mol", 3)] {
        dir.replace(
            name,
            "countTransition = True",
            &format!("mass = {mass}\ncountTransition = False"),
        );
    }
    dir.replace("B.mol", "D = [10,10,10]", "D = [5,5,5]");
    let model = Model::load(dir.input()).unwrap();
    let path = dir.0.join("separated.txt");
    fs::write(
        &path,
        fs::read_to_string(Path::new(GUI).join("state/contact.txt"))
            .unwrap()
            .replace("1.000", "1.250"),
    )
    .unwrap();
    let mut sim = Simulation::with_coordinates(&model, 3, &path).unwrap();
    sim.step().unwrap();
    let pos = sim
        .particle_centers()
        .map(|(_, p)| p[0])
        .collect::<Vec<_>>();
    assert!((pos[1] - pos[0] - 2.).abs() < 1e-12);
    assert!((pos[0] + 3. * pos[1] - 2.5).abs() < 1e-12);
    assert!(sim.snapshot().starts_with("NERDSS-RS 28 "));
    let state = dir.0.join("saved");
    fs::write(&state, sim.snapshot()).unwrap();
    let mut recovered = Simulation::restore(&model, &state).unwrap();
    recovered.step().unwrap();
    sim.step().unwrap();
    assert_eq!(sim.snapshot(), recovered.snapshot());
}

#[test]
fn parent_creation_exchanges_the_rule_and_empty_transition_tables() {
    for recorded in [true, false] {
        let dir = points("parent");
        if !recorded {
            for name in ["A.mol", "B.mol"] {
                dir.replace(name, "countTransition = True", "countTransition = False");
            }
        }
        let model = Model::load(dir.input()).unwrap();
        let mut direct = Simulation::new(&model, 207).unwrap();
        let folder = dir.0.join("cpp");
        direct.run_to_with_cpp(4, &folder).unwrap();
        let record = folder.join("restart.dat");
        let load = || Simulation::import_cpp_with_rng(&model, &record, folder.join("rng_state"));
        let mut split = load().unwrap();
        assert_eq!(direct.snapshot(), split.snapshot());
        direct.run_to(10, dir.0.join("direct")).unwrap();
        split.run_to(10, dir.0.join("continued")).unwrap();
        assert_eq!(direct.snapshot(), split.snapshot());
        assert_eq!(split.population(), 29);
        let data = fs::read_to_string(&record).unwrap();
        assert!(data.contains("#Reactions\n1 0 0 1 0 2\n0 0\n5 0\n"));
        let changed = data.replacen("5 0\n0\n1.", "5 0\n0\n2.", 1);
        assert_ne!(data, changed);
        fs::write(&record, changed).unwrap();
        assert!(load().err().unwrap().contains("binary reaction mismatch"));
        if recorded {
            for (original, wrong, expected) in [
                ("1 1 1 16 0 0 0 -1", "1 1 1 17 0 0 0 -1", "template options"),
                (
                    "2 0 0\n#MolTemplates",
                    "2 0 1\n#MolTemplates",
                    "transition times",
                ),
                (
                    "2 0 0\n0\n#Observables",
                    "2 1 0\n0\n#Observables",
                    "component clock",
                ),
                ("\n\n 0 0 0 0", "\n\n 1 0 0 0", "transition count"),
            ] {
                let changed = data.replacen(original, wrong, 1);
                assert_ne!(data, changed, "{original:?}");
                fs::write(&record, changed).unwrap();
                assert!(load().err().unwrap().contains(expected), "{original:?}");
            }
        }
    }
}

#[test]
fn serial_clocks_survive_a_bound_pair_rate_change_and_the_next_release() {
    let dir = contact_pair();
    let model = Model::load(dir.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&model, 1, dir.0.join("contact.txt")).unwrap();
    let first = dir.0.join("first");
    sim.run_to_with_cpp(1, &first).unwrap();
    assert_eq!(sim.links().count(), 1);
    let from = |m, f: &Path| {
        Simulation::import_cpp_with_rng(m, f.join("restart.dat"), f.join("rng_state")).unwrap()
    };
    assert_eq!(from(&model, &first).snapshot(), sim.snapshot());
    let rates = dir.0.join("rates.inp");
    fs::write(
        &rates,
        "start reactions\nA(s)+B(s)<->A(s!1).B(s!1)\nonRate3Dka = 988.19\noffRatekb = 1e9\nend reactions\n",
    ).unwrap();
    let changed = Model::load_with_add(dir.input(), rates).unwrap();
    let mut direct = Simulation::restore(&changed, first.join("restart.rsdat")).unwrap();
    let mut imported = from(&changed, &first);
    assert_eq!(direct.snapshot(), imported.snapshot());
    let free = dir.0.join("free");
    imported.run_to_with_cpp(2, &free).unwrap();
    assert_eq!(imported.links().count(), 0);
    let mut resumed = from(&changed, &free);
    assert_eq!(imported.snapshot(), resumed.snapshot());
    direct.run_to(10, dir.0.join("direct")).unwrap();
    resumed.run_to(10, dir.0.join("resumed")).unwrap();
    assert_eq!(direct.snapshot(), resumed.snapshot());
    let record = free.join("restart.dat");
    let text = fs::read_to_string(&record).unwrap();
    let (prefix, groups) = text.split_once("#All Complexes").unwrap();
    let (records, rest) = groups.split_once("#Observables").unwrap();
    let mut lines: Vec<_> = records.lines().collect();
    assert_eq!(lines[10], "2 0 2");
    assert_eq!(lines[19], "2 2 2");
    lines[10] = "2 0 3";
    fs::write(
        &record,
        format!(
            "{prefix}#All Complexes{}\n#Observables{rest}",
            lines.join("\n")
        ),
    )
    .unwrap();
    assert!(Simulation::import_cpp(&changed, record, 1)
        .err()
        .unwrap()
        .contains("component clock"));
}

#[test]
fn observed_contact_switches_resume_before_and_after_the_first_reverse() {
    for (recorded, initial_p, seed, expected) in [
        (true, false, 3, [0, 1, 0]),
        (false, false, 3, [0, 1, 0]),
        (true, true, 4, [0, -1, -1]),
        (false, true, 4, [0, -1, -1]),
    ] {
        let dir = points("state/reverse");
        dir.replace(
            "short.inp",
            "end reactions",
            "    observeLabel = net\nend reactions",
        );
        if initial_p {
            dir.replace("short.inp", "B : 1 (s~U)", "B : 1 (s~P)");
        }
        if !recorded {
            for name in ["A.mol", "B.mol"] {
                dir.replace(name, "countTransition = True", "countTransition = False");
            }
        }
        let model = Model::load(dir.input()).unwrap();
        let mut full =
            Simulation::with_coordinates(&model, seed, Path::new(GUI).join("state/contact.txt"))
                .unwrap();
        let mut first = full.clone();
        first.run_to(1, dir.0.join("first")).unwrap();
        let version = if recorded { 31 } else { 30 };
        let saved = first.snapshot();
        assert!(saved.starts_with(&format!("NERDSS-RS {version} ")));
        let path = dir.0.join("first/restart.rsdat");
        let mut split = Simulation::restore(&model, &path).unwrap();
        split.run_to(10, dir.0.join("last")).unwrap();
        full.run_to(10, dir.0.join("full")).unwrap();
        assert_eq!(split.snapshot(), full.snapshot());
        assert_eq!(full.association_count(), 0);
        assert_eq!(full.links().count(), 0);
        let read = |segment: &str| {
            fs::read_to_string(dir.0.join(segment).join("observables_time.dat")).unwrap()
        };
        let data = read("full");
        let rows: Vec<_> = data.lines().collect();
        assert_eq!(rows[0], "Time (s),net");
        assert_eq!(rows.len(), 12);
        assert_eq!(
            &rows[1..4],
            &[
                format!("0,{}", expected[0]),
                format!("1e-07,{}", expected[1]),
                format!("2e-07,{}", expected[2])
            ]
        );
        assert_eq!(read("last").lines().skip(1).collect::<Vec<_>>(), &rows[2..]);
        fs::write(
            &path,
            saved.replacen(
                &format!("NERDSS-RS {version} "),
                &format!("NERDSS-RS {} ", version - 2),
                1,
            ),
        )
        .unwrap();
        assert!(Simulation::restore(&model, &path)
            .err()
            .unwrap()
            .contains("contact observable checkpoint"));
    }
}

#[test]
fn explicit_contact_arrows_increment_independently_and_can_share_a_label() {
    for shared in [false, true] {
        let dir = points("state/convert");
        let input = fs::read_to_string(dir.input()).unwrap();
        let (start, rule) = input.split_once("start reactions\n").unwrap();
        let forward = rule.split_once("end reactions").unwrap().0;
        let reverse = forward
            .replace("B(s~U) -> A(s) + B(s~P)", "B(s~P) -> A(s) + B(s~U)")
            .replace("988.19", "99.15");
        let second = if shared { "forward" } else { "back" };
        fs::write(dir.input(), format!("{start}start reactions\n{forward}    observeLabel = forward\n{reverse}    observeLabel = {second}\nend reactions\n")).unwrap();
        let model = Model::load(dir.input()).unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 3, Path::new(GUI).join("state/contact.txt"))
                .unwrap();
        sim.run_to(2, dir.0.join("out")).unwrap();
        let output = fs::read_to_string(dir.0.join("out/observables_time.dat")).unwrap();
        assert_eq!(
            output,
            if shared {
                "Time (s),forward\n0,0\n1e-07,1\n2e-07,2\n"
            } else {
                "Time (s),back,forward\n1e-07,0,1\n2e-07,1,1\n"
            }
        );
        dir.replace("short.inp", "observeLabel = forward", "observeLabel = x,y");
        assert!(Model::load(dir.input()).is_err());
    }
}

fn extra_point(dir: &Temp, recorded: bool) {
    let mut template = include_str!("fixtures/gui/state/B.mol").replace("Name = B", "Name = C");
    if !recorded {
        template = template.replace("countTransition = True", "countTransition = False");
    }
    fs::write(dir.0.join("C.mol"), template).unwrap();
}

fn contact_edit(kind: &str, on: &str, off: &str) -> String {
    format!("start reactions\nA(s)+{kind}(s~U)<->A(s)+{kind}(s~P)\nonRate3Dka={on}\noffRatekb={off}\nend reactions\n")
}

fn add_contact(dir: &Temp, name: &str) -> std::path::PathBuf {
    extra_point(dir, true);
    let rule = contact_edit("C", "988.19", "99.15").replace(
        "end reactions",
        &format!("sigma=2\nobserveLabel={name}\nend reactions"),
    );
    let path = dir.0.join("add.inp");
    fs::write(
        &path,
        format!("start molecules\nC : 1 (s~U)\nend molecules\n{rule}"),
    )
    .unwrap();
    path
}

#[test]
fn additional_points_inherit_or_replace_the_transition_interval() {
    for (schedule, expected) in [
        ("", vec!["4e-07", "5e-07", "1e-06"]),
        (
            "start parameters\ntransitionWrite=2\nend parameters\n",
            vec!["4e-07", "6e-07", "8e-07", "1e-06"],
        ),
    ] {
        let dir = points("bind");
        extra_point(&dir, false);
        let base = Model::load(dir.input()).unwrap();
        let mut sim = Simulation::new(&base, 207).unwrap();
        sim.run_to(4, dir.0.join("first")).unwrap();
        let add = dir.0.join("add.inp");
        fs::write(
            &add,
            format!("{schedule}start molecules\nC : 1 (s~U)\nend molecules\n"),
        )
        .unwrap();
        let expanded = Model::load_with_add(dir.input(), add).unwrap();
        let mut next = Simulation::restore(&expanded, dir.0.join("first/restart.rsdat")).unwrap();
        assert_eq!(next.population(), 17);
        next.run_to(10, dir.0.join("last")).unwrap();
        let data = fs::read_to_string(dir.0.join("last/transition_matrix_time.dat")).unwrap();
        assert_eq!(
            data.lines()
                .filter_map(|row| row.strip_prefix("time: "))
                .collect::<Vec<_>>(),
            expected
        );
        assert!(data.contains("\nA\n") && data.contains("\nB\n") && !data.contains("\nC\n"));
    }
}

#[test]
fn contact_addition_decodes_the_parent_before_adding_labels_and_clocks() {
    for recorded in [true, false] {
        let dir = points("bind");
        if !recorded {
            for name in ["A.mol", "B.mol"] {
                dir.replace(name, "countTransition = True", "countTransition = False");
            }
        }
        let base = Model::load(dir.input()).unwrap();
        let mut initial = Simulation::new(&base, 207).unwrap();
        initial.run_to_with_cpp(4, dir.0.join("first")).unwrap();
        let add = add_contact(&dir, "switch");
        let model = Model::load_with_add(dir.input(), &add).unwrap();
        let mut next = Simulation::restore(&model, dir.0.join("first/restart.rsdat")).unwrap();
        let mut imported = Simulation::import_cpp_with_rng(
            &model,
            dir.0.join("first/restart.dat"),
            dir.0.join("first/rng_state"),
        )
        .unwrap();
        assert_eq!(imported.snapshot(), next.snapshot());
        let expanded = dir.0.join("expanded");
        imported.run_to_with_cpp(4, &expanded).unwrap();
        let reread = Simulation::import_cpp_with_rng(
            &model,
            expanded.join("restart.dat"),
            expanded.join("rng_state"),
        )
        .unwrap();
        assert_eq!(reread.snapshot(), next.snapshot());
        assert_eq!(imported.snapshot(), next.snapshot());
        assert!(next
            .particle_centers()
            .take(16)
            .eq(initial.particle_centers()));
        assert_eq!(next.population(), 17);
        assert!(next.snapshot().starts_with("NERDSS-RS 31 "));
        let mut full = next.clone();
        next.run_to(6, dir.0.join("next")).unwrap();
        let data = fs::read_to_string(dir.0.join("next/transition_matrix_time.dat")).unwrap();
        assert!(data.contains("\nC\n"));
        assert_eq!(data.contains("\nA\n"), recorded);
        assert_eq!(
            fs::read_to_string(dir.0.join("next/observables_time.dat"))
                .unwrap()
                .lines()
                .nth(1),
            Some("4e-07,0")
        );
        let mut split = Simulation::restore(&model, dir.0.join("next/restart.rsdat")).unwrap();
        split.run_to(10, dir.0.join("last")).unwrap();
        full.run_to(10, dir.0.join("full")).unwrap();
        assert_eq!(split.snapshot(), full.snapshot());
        assert!(Simulation::restore(&base, dir.0.join("last/restart.rsdat")).is_err());
    }
}

#[test]
fn a_planar_contact_and_a_mixed_rule_choose_the_dimension_of_the_actual_bond() {
    for planar in [false, true] {
        let dir = points("state/reverse");
        extra_point(&dir, true);
        let lipids: &[&str] = if planar {
            &["A.mol", "C.mol"]
        } else {
            &["B.mol"]
        };
        for name in lipids {
            dir.replace(name, "D = [10,10,10]", "isLipid = true\nD = [2,2,0]");
            dir.replace(name, "Dr = [0.1,0.1,0.1]", "Dr = [0,0,0]");
        }
        dir.replace("short.inp", "end molecules", "C : 1 (s~U)\nend molecules");
        dir.replace("short.inp", "end reactions",
            "A(s)+C(s~U)<->A(s)+C(s~P)\nonRate3Dka=988.19\noffRatekb=99.15\nsigma=2\nobserveLabel=second\nend reactions");
        let model = Model::load(dir.input()).unwrap();
        let coords = dir.0.join("centers.txt");
        fs::write(
            &coords,
            concat!(
                "ATOM      1 COM    A     1      -1.000   0.000 -50.000\n",
                "ATOM      2 COM    B     2      30.000   0.000 -50.000\n",
                "ATOM      3 COM    C     3       1.000   0.000 -50.000\n"
            ),
        )
        .unwrap();
        let mut sim = (1..=64)
            .find_map(|seed| {
                let mut sim = Simulation::with_coordinates(&model, seed, &coords).unwrap();
                sim.step().unwrap();
                let changed = sim.particle_states().nth(2).unwrap().1[0] == 1;
                changed.then_some(sim)
            })
            .expect("second partner converts");
        let root = dir.0.join("cut");
        sim.run_to_with_cpp(1, &root).unwrap();
        assert_eq!(sim.association_count(), 0);
        let mut restored = Simulation::import_cpp_with_rng(
            &model,
            root.join("restart.dat"),
            root.join("rng_state"),
        )
        .unwrap();
        for _ in 1..=6 {
            assert_eq!(sim.snapshot(), restored.snapshot());
            sim.step().unwrap();
            restored.step().unwrap();
        }
        dir.replace(
            "short.inp",
            "A(s)+C(s~U)<->A(s)+C(s~P)",
            "A(s)+C(s~U)<->A(s!1).C(s~U!1)",
        );
        // This replacement leaves a single kind of bond next to the
        // mixed free conversion. Its count still fits the old layout.
        let single = Model::load(dir.input()).unwrap();
        let mut bound = (1..=128)
            .find_map(|seed| {
                let mut s = Simulation::with_coordinates(&single, seed, &coords).unwrap();
                s.step().unwrap();
                (s.association_count() == 1).then_some(s)
            })
            .expect("second partner binds");
        let bins = if planar { [0, 0, 1] } else { [1, 0, 0] };
        assert_eq!(bound.point_association_counts(), Some(bins));
        assert!(!bound.snapshot().starts_with("NERDSS-RS 52 "));
        let saved = dir.0.join("single");
        bound.run_to_with_cpp(1, &saved).unwrap();
        for restored in [
            Simulation::restore(&single, saved.join("restart.rsdat")).unwrap(),
            Simulation::import_cpp_with_rng(
                &single,
                saved.join("restart.dat"),
                saved.join("rng_state"),
            )
            .unwrap(),
        ] {
            assert_eq!(restored.point_association_counts(), Some(bins));
            assert_eq!(restored.snapshot(), bound.snapshot());
        }
    }
}

fn three_dimer_classes() -> Temp {
    let dir = points("bind");
    let template = include_str!("fixtures/gui/A.mol");
    let mut molecules = String::new();
    for name in ['A', 'B', 'C', 'D', 'E', 'F'] {
        let mut text = template.replace("Name = A", &format!("Name = {name}"));
        if name >= 'D' {
            text = text
                .replace("D = [10,10,10]", "isLipid = true\nD = [2,2,0]")
                .replace("Dr = [0.1,0.1,0.1]", "Dr = [0,0,0]");
        }
        fs::write(dir.0.join(format!("{name}.mol")), text).unwrap();
        molecules.push_str(&format!("{name} : 1\n"));
    }
    let input = fs::read_to_string(dir.input()).unwrap();
    let (header, _) = input.split_once("start molecules").unwrap();
    let mut text = format!("{header}start molecules\n{molecules}end molecules\nstart reactions\n");
    for (left, right) in [('C', 'D'), ('E', 'F'), ('A', 'B')] {
        text.push_str(&format!(
            "{left}(s)+{right}(s)<->{left}(s!1).{right}(s!1)\nonRate3Dka=100000\noffRatekb=1e9\nsigma=2\n"
        ));
    }
    text.push_str("end reactions\n");
    fs::write(dir.input(), text).unwrap();
    fs::write(
        dir.0.join("centers.txt"),
        concat!(
            "ATOM      1 COM    A     1     -31.000   0.000   0.000\n",
            "ATOM      2 COM    B     2     -29.000   0.000   0.000\n",
            "ATOM      3 COM    C     3       0.000   0.000 -48.000\n",
            "ATOM      4 COM    D     4       0.000   0.000 -50.000\n",
            "ATOM      5 COM    E     5      29.000   0.000 -50.000\n",
            "ATOM      6 COM    F     6      31.000   0.000 -50.000\n"
        ),
    )
    .unwrap();
    dir
}

#[test]
fn all_dimer_classes_keep_cumulative_counts_after_release_and_across_both_writers() {
    let dir = three_dimer_classes();
    let model = Model::load(dir.input()).unwrap();
    let mut sim = (1..=128)
        .find_map(|seed| {
            let mut s =
                Simulation::with_coordinates(&model, seed, dir.0.join("centers.txt")).unwrap();
            s.step().unwrap();
            (s.association_count() == 3).then_some(s)
        })
        .expect("one bond in each class");
    assert_eq!(sim.point_association_counts(), Some([1, 1, 1]));
    assert_eq!(sim.links().count(), 3);
    for step in 1..=6 {
        let out = dir.0.join(format!("at-{step}"));
        sim.run_to_with_cpp(step, &out).unwrap();
        let bins = sim.point_association_counts().unwrap();
        assert_eq!(bins.iter().sum::<u64>(), sim.association_count());
        assert!(bins.into_iter().all(|v| v > 0));
        if step == 2 {
            assert_eq!(sim.links().count(), 0);
            assert_eq!(bins, [1, 1, 1]);
        }
        let events = fs::read_to_string(out.join("event_counters_time.dat")).unwrap();
        for (class, n) in ["3D", "3Dto2D", "2D"].into_iter().zip(bins) {
            assert!(
                events.lines().any(|s| s == format!("{class} dimers: {n}")),
                "{events}"
            );
        }
        assert!(sim.snapshot().starts_with("NERDSS-RS 52 "));
        let mut native = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
        let mut serial =
            Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        assert_eq!(native.snapshot(), sim.snapshot());
        assert_eq!(serial.snapshot(), sim.snapshot());
        sim.step().unwrap();
        native.step().unwrap();
        serial.step().unwrap();
        assert_eq!(native.snapshot(), sim.snapshot());
        assert_eq!(serial.snapshot(), sim.snapshot());
    }
}

#[test]
fn point_additions_keep_free_change_baselines_and_clocks_through_a_rate_edit() {
    for planar in [false, true] {
        for free_first in [false, true] {
            let dir = points("state/reverse");
            extra_point(&dir, true);
            if planar {
                for name in ["A.mol", "C.mol"] {
                    dir.replace(name, "D = [10,10,10]", "isLipid = true\nD = [2,2,0]");
                    dir.replace(name, "Dr = [0.1,0.1,0.1]", "Dr = [0,0,0]");
                }
            }
            let add = dir.0.join("add.inp");
            let free = "C(s~P)->C(s~U)\nrate=1e10\nobserveLabel=total\n";
            let pair = "A(s)+C(s~U)<->A(s)+C(s~P)\nonRate3Dka=988.19\noffRatekb=99.15\nsigma=2\nobserveLabel=total\n";
            let body = if free_first {
                format!("{free}{pair}")
            } else {
                format!("{pair}{free}")
            };
            fs::write(&add, format!("start molecules\nC : 1 (s~P)\nend molecules\nstart reactions\n{body}end reactions\n")).unwrap();
            let edit = dir.0.join("rate.inp");
            fs::write(
                &edit,
                "start reactions\nC(s~P)->C(s~U)\nrate=5e6\nend reactions\n",
            )
            .unwrap();
            let base = Model::load(dir.input()).unwrap();
            let added = Model::load_with_add(dir.input(), &add).unwrap();
            let final_model = Model::load_with_additions(dir.input(), &[&add, &edit]).unwrap();
            let mut source = Simulation::new(&base, 207).unwrap();
            let start = dir.0.join("parent");
            source.run_to_with_cpp(2, &start).unwrap();
            let mut child = Simulation::restore(&added, start.join("restart.rsdat")).unwrap();
            let import = Simulation::import_cpp_with_rng(
                &added,
                start.join("restart.dat"),
                start.join("rng_state"),
            )
            .unwrap();
            assert_eq!(child.snapshot(), import.snapshot());
            assert!(child
                .particle_centers()
                .take(2)
                .eq(source.particle_centers()));
            if planar {
                assert_eq!(child.particle_centers().last().unwrap().1[2], -50.);
            }
            let expanded = dir.0.join("expanded");
            child.run_to_with_cpp(4, &expanded).unwrap();
            let table = fs::read_to_string(expanded.join("observables_time.dat")).unwrap();
            let values: Vec<u64> = table
                .lines()
                .skip(1)
                .map(|s| s.split_once(',').unwrap().1.parse().unwrap())
                .collect();
            let initial = u64::from(free_first);
            assert_eq!(values, [initial, initial + 1, initial + 1]);
            let stats = fs::read_to_string(expanded.join("transition_matrix_time.dat")).unwrap();
            assert!(stats.contains("\nC\n"));
            let mut native =
                Simulation::restore(&final_model, expanded.join("restart.rsdat")).unwrap();
            let mut text = Simulation::import_cpp_with_rng(
                &final_model,
                expanded.join("restart.dat"),
                expanded.join("rng_state"),
            )
            .unwrap();
            assert_eq!(native.snapshot(), text.snapshot());
            native.run_to_with_cpp(10, dir.0.join("native")).unwrap();
            text.run_to_with_cpp(10, dir.0.join("text")).unwrap();
            assert_eq!(native.snapshot(), text.snapshot());
            assert_eq!(
                fs::read(dir.0.join("native/observables_time.dat")).unwrap(),
                fs::read(dir.0.join("text/observables_time.dat")).unwrap()
            );
        }
    }
}

#[test]
fn resident_changes_start_at_the_cut_and_keep_their_own_observable() {
    for planar in [false, true] {
        for new_type in [false, true] {
            let dir = points("state/reverse");
            extra_point(&dir, true);
            dir.replace("short.inp", "B : 1 (s~U)", "B : 1 (s~P)");
            if planar {
                for name in ["B.mol", "C.mol"] {
                    dir.replace(name, "D = [10,10,10]", "isLipid = true\nD = [2,2,0]");
                    dir.replace(name, "Dr = [0.1,0.1,0.1]", "Dr = [0,0,0]");
                }
            }
            let mut extra = "start molecules\nC : 1 (s~P)\nend molecules\n";
            if !new_type {
                dir.replace("short.inp", "end molecules", "C : 1 (s~P)\nend molecules");
                extra = "";
            }
            let add = dir.0.join("add.inp");
            let activate = "A(s)+C(s~U)<->A(s)+C(s~P)\nonRate3Dka=988.19\noffRatekb=0\nsigma=2\n";
            let change = "B(s~P)->B(s~U)\nrate=1e10\nobserveLabel=changed\n";
            fs::write(
                &add,
                format!("{extra}start reactions\n{change}{activate}end reactions\n"),
            )
            .unwrap();
            let on = dir.0.join("on.inp");
            fs::write(&on, contact_edit("C", "988.19", "99.15")).unwrap();
            let off = dir.0.join("off.inp");
            fs::write(&off, contact_edit("C", "988.19", "0")).unwrap();
            let base = Model::load(dir.input()).unwrap();
            let mut source = Simulation::new(&base, 207).unwrap();
            let start = dir.0.join("parent");
            source.run_to_with_cpp(2, &start).unwrap();
            let mut prior = start.clone();
            let edits = [&add, &on, &off, &on];
            for n in 1..=edits.len() {
                let model = Model::load_with_additions(dir.input(), &edits[..n]).unwrap();
                let mut sim = Simulation::restore(&model, prior.join("restart.rsdat")).unwrap();
                let imported = Simulation::import_cpp_with_rng(
                    &model,
                    prior.join("restart.dat"),
                    prior.join("rng_state"),
                )
                .unwrap();
                assert!(sim.snapshot() == imported.snapshot());
                let next = dir.0.join(format!("cut-{n}"));
                sim.run_to_with_cpp(2 + n as u64, &next).unwrap();
                let data = fs::read_to_string(next.join("observables_time.dat")).unwrap();
                let values: Vec<_> = data
                    .lines()
                    .skip(1)
                    .map(|s| s.split_once(',').unwrap().1)
                    .collect();
                assert_eq!(values, if n == 1 { ["1", "2"] } else { ["2", "2"] });
                let current = Simulation::import_cpp_with_rng(
                    &model,
                    next.join("restart.dat"),
                    next.join("rng_state"),
                )
                .unwrap();
                assert!(sim.snapshot() == current.snapshot());
                prior = next;
            }
            let duplicate = dir.0.join("duplicate.inp");
            fs::write(
                &duplicate,
                format!("{extra}start reactions\n{change}{activate}{change}end reactions\n"),
            )
            .unwrap();
            assert!(Model::load_with_add(dir.input(), &duplicate)
                .unwrap_err()
                .contains("ambiguous free state change"));
        }
    }
}

#[test]
fn contact_only_edits_distinguish_multiple_writers_with_the_same_species_count() {
    let dir = points("state/reverse");
    extra_point(&dir, true);
    dir.replace("short.inp", "end molecules", "C : 1 (s~U)\nend molecules");
    let forward = dir.0.join("first.inp");
    let reverse = dir.0.join("second.inp");
    for (path, from, to) in [(&forward, "U", "P"), (&reverse, "P", "U")] {
        fs::write(path,format!("start reactions\nA(s)+C(s~{from})->A(s)+C(s~{to})\nonRate3Dka=988.19\nsigma=2\nobserveLabel=shared\nend reactions\n")).unwrap();
    }
    let base = Model::load(dir.input()).unwrap();
    let middle = Model::load_with_add(dir.input(), &forward).unwrap();
    let final_model = Model::load_with_additions(dir.input(), &[&forward, &reverse]).unwrap();
    let mut sim = Simulation::new(&base, 123).unwrap();
    let first = dir.0.join("parent");
    sim.run_to_with_cpp(1, &first).unwrap();
    let mut partial = Simulation::restore(&middle, first.join("restart.rsdat")).unwrap();
    let second = dir.0.join("middle");
    partial.run_to_with_cpp(1, &second).unwrap();
    let mut direct = Simulation::restore(&final_model, first.join("restart.rsdat")).unwrap();
    let last = dir.0.join("complete");
    direct.run_to_with_cpp(1, &last).unwrap();
    for cut in [&first, &second, &last] {
        let mut serial = Simulation::import_cpp_with_rng(
            &final_model,
            cut.join("restart.dat"),
            cut.join("rng_state"),
        )
        .unwrap();
        let mut native = Simulation::restore(&final_model, cut.join("restart.rsdat")).unwrap();
        assert!(serial.snapshot() == direct.snapshot());
        for _ in 0..5 {
            serial.step().unwrap();
            native.step().unwrap();
            assert!(serial.snapshot() == native.snapshot());
        }
    }
    assert!(Model::load_with_additions(dir.input(), &[&forward, &forward]).is_err());
}

#[test]
fn add_free_recovery_by_itself_then_edit_the_rate_on_resident_points() {
    for shared in [false, true] {
        let dir = points("state/convert");
        dir.replace("short.inp", "B : 1 (s~U)", "B : 1 (s~P)");
        dir.replace(
            "short.inp",
            "end reactions",
            "observeLabel=touch\nend reactions",
        );
        let files = ["start-rate", "recover", "enable"].map(|name| dir.0.join(name));
        let label = if shared { "touch" } else { "back" };
        let free = "B(s~P)->B(s~U)";
        let contact = "A(s)+B(s~U)->A(s)+B(s~P)";
        fs::write(
            &files[0],
            format!("start reactions\n{contact}\nonRate3Dka=250\nend reactions\n"),
        )
        .unwrap();
        fs::write(
            &files[1],
            format!("start reactions\n{free}\nrate=0\nobserveLabel={label}\nend reactions\n"),
        )
        .unwrap();
        fs::write(
            &files[2],
            format!("start reactions\n{free}\nrate=1e11\nend reactions\n"),
        )
        .unwrap();
        let coords = dir.0.join("coords");
        fs::write(&coords,"ATOM      1 COM    A     1     -30.000   0.000   0.000\nATOM      2 COM    B     2      30.000   0.000   0.000\n").unwrap();
        let base = Model::load(dir.input()).unwrap();
        let mut source = Simulation::with_coordinates(&base, 3, &coords).unwrap();
        let first = dir.0.join("origin");
        source.run_to_with_cpp(2, &first).unwrap();
        let final_model = Model::load_with_additions(dir.input(), &files).unwrap();
        let direct = Simulation::restore(&final_model, first.join("restart.rsdat")).unwrap();
        let mut cut = first;
        for n in 1..=3 {
            let model = Model::load_with_additions(dir.input(), &files[..n]).unwrap();
            let mut next = Simulation::restore(&model, cut.join("restart.rsdat")).unwrap();
            let text = Simulation::import_cpp_with_rng(
                &model,
                cut.join("restart.dat"),
                cut.join("rng_state"),
            )
            .unwrap();
            assert_eq!(next.snapshot(), text.snapshot());
            assert!(next.particle_centers().eq(source.particle_centers()));
            cut = dir.0.join(format!("cut-{n}"));
            next.run_to_with_cpp(2, &cut).unwrap();
            let restored = Simulation::import_cpp_with_rng(
                &final_model,
                cut.join("restart.dat"),
                cut.join("rng_state"),
            )
            .unwrap();
            assert_eq!(restored.snapshot(), direct.snapshot());
        }
        let mut resumed = Simulation::restore(&final_model, cut.join("restart.rsdat")).unwrap();
        let out = dir.0.join("result");
        resumed.run_to_with_cpp(3, &out).unwrap();
        let labels = fs::read_to_string(out.join("observables_time.dat")).unwrap();
        // The first declaration sets the baseline. The contact starts at
        // zero. Only a separate return counter starts at the B copy count.
        let expected = if shared {
            "Time (s),touch\n2e-07,0\n3e-07,1\n"
        } else {
            "Time (s),back,touch\n2e-07,1,0\n3e-07,2,0\n"
        };
        assert_eq!(labels, expected);

        // Mixing a replacement with a declaration must not replace the
        // parent's expression silently. A duplicate free source also fails.
        let bad = dir.0.join("bad");
        for invalid in [
            format!("{contact}\nonRate3Dka=12\n{free}\nrate=1"),
            format!("{free}\nrate=1\n{free}\nrate=2"),
        ] {
            fs::write(&bad, format!("start reactions\n{invalid}\nend reactions\n")).unwrap();
            assert!(Model::load_with_add(dir.input(), &bad).is_err());
        }
    }
}

#[test]
fn point_additions_still_reject_new_population_rules() {
    let dir = points("state/reverse");
    extra_point(&dir, true);
    let add = dir.0.join("add.inp");
    for conversion in ["C(s~P)->NULL", "C(s~P)->C(s~P)+A(s)"] {
        fs::write(&add, format!("start molecules\nC : 1 (s~P)\nend molecules\nstart reactions\n{conversion}\nrate=1e6\nend reactions\n")).unwrap();
        assert!(
            Model::load_with_add(dir.input(), &add).is_err(),
            "{conversion}"
        );
    }
}

#[test]
fn one_way_contact_rates_restore_each_explicit_channel_across_text_and_native_cuts() {
    let up = "A(s)+B(s~U)->A(s)+B(s~P)";
    let down = "A(s)+B(s~P)->A(s)+B(s~U)";
    for both in [false, true] {
        let dir = points("state/convert");
        let input = fs::read_to_string(dir.input()).unwrap();
        let (head, tail) = input.split_once("start reactions\n").unwrap();
        let first = tail.split_once("end reactions").unwrap().0;
        let mut rules = format!("{first}observeLabel=up\n");
        if both {
            let second = first
                .replace("B(s~U) -> A(s) + B(s~P)", "B(s~P) -> A(s) + B(s~U)")
                .replace("988.19", "99.15");
            rules += &format!("{second}observeLabel=down\n");
        }
        fs::write(
            dir.input(),
            format!("{head}start reactions\n{rules}end reactions\n"),
        )
        .unwrap();
        let edit = dir.0.join("edit.inp");
        let reset = dir.0.join("reset.inp");
        let (target, rate) = if both {
            (down, "99.15")
        } else {
            (up, "988.19")
        };
        fs::write(
            &edit,
            format!("start reactions\n{target}\nonRate3Dmacro=1\nend reactions\n"),
        )
        .unwrap();
        fs::write(
            &reset,
            format!("start reactions\n{target}\nonRate3Dka={rate}\nend reactions\n"),
        )
        .unwrap();
        let original = Model::load(dir.input()).unwrap();
        let changed = Model::load_with_add(dir.input(), &edit).unwrap();
        let restored = Model::load_with_additions(dir.input(), &[&edit, &reset]).unwrap();
        let mut source =
            Simulation::with_coordinates(&original, 3, Path::new(GUI).join("state/contact.txt"))
                .unwrap();
        let start = dir.0.join("start");
        source.run_to_with_cpp(1, &start).unwrap();
        let mut cut = start;
        for (name, stage, step) in [("changed", &changed, 4), ("reset", &restored, 10)] {
            let mut a = Simulation::restore(stage, cut.join("restart.rsdat")).unwrap();
            let mut b = Simulation::import_cpp_with_rng(
                stage,
                cut.join("restart.dat"),
                cut.join("rng_state"),
            )
            .unwrap();
            assert_eq!(a.snapshot(), b.snapshot());
            cut = dir.0.join(name);
            a.run_to_with_cpp(step, &cut).unwrap();
            b.run_to(step, dir.0.join(format!("text-{name}"))).unwrap();
            assert_eq!(a.snapshot(), b.snapshot());
            let labels = fs::read_to_string(cut.join("observables_time.dat")).unwrap();
            let header = labels.lines().next().unwrap();
            assert!(header.contains("up"));
            assert_eq!(header.contains("down"), both);
        }
    }
}

#[test]
fn one_way_contact_edits_only_replace_an_on_rate() {
    let dir = points("state/convert");
    let edit = dir.0.join("edit.inp");
    for fields in [
        "onRate3Dka=205\noffRatekb=302",
        "onRate3Dka=205\nonRate3Dmacro=1",
        "onRate3Dka=205\nsigma=3",
        "rate=205",
        "kcat=3",
        "observeLabel=new",
        "offRatekb=302",
        "onRate3Dka=-1",
    ] {
        fs::write(
            &edit,
            format!("start reactions\nA(s)+B(s~U)->A(s)+B(s~P)\n{fields}\nend reactions\n"),
        )
        .unwrap();
        assert!(
            Model::load_with_add(dir.input(), &edit).is_err(),
            "{fields}"
        );
    }
    dir.replace("A.mol", "D = [10,10,10]", "isLipid = true\nD = [2,2,0]");
    dir.replace("A.mol", "Dr = [0.1,0.1,0.1]", "Dr = [0,0,0]");
    fs::write(
        &edit,
        "start reactions\nA(s)+B(s~U)->A(s)+B(s~P)\nonRate3Dmacro=1\nend reactions\n",
    )
    .unwrap();
    let error = Model::load_with_add(dir.input(), &edit).err().unwrap();
    assert!(error.contains("intrinsic rates"), "{error}");
}

#[test]
fn repeated_contact_rate_edits_preserve_the_pending_direction_and_signed_count() {
    for (recorded, named, version) in [
        (false, false, 32),
        (true, false, 33),
        (false, true, 34),
        (true, true, 35),
    ] {
        let dir = points("state/reverse");
        if !recorded {
            for name in ["A.mol", "B.mol"] {
                dir.replace(name, "countTransition = True", "countTransition = False");
            }
        }
        if named {
            dir.replace(
                "short.inp",
                "end reactions",
                "observeLabel = net\nend reactions",
            );
        }
        let first = dir.0.join("rates.inp");
        let second = dir.0.join("next.inp");
        fs::write(&first, contact_edit("B", "100", "199")).unwrap();
        fs::write(&second, contact_edit("B", "988.19", "99.15")).unwrap();
        let base = Model::load(dir.input()).unwrap();
        let changed = Model::load_with_add(dir.input(), &first).unwrap();
        let restored = Model::load_with_additions(dir.input(), &[&first, &second]).unwrap();
        let mut original =
            Simulation::with_coordinates(&base, 3, Path::new(GUI).join("state/contact.txt"))
                .unwrap();
        original.run_to(1, dir.0.join("start")).unwrap();
        let start = dir.0.join("start/restart.rsdat");
        let mut once = Simulation::restore(&changed, &start).unwrap();
        assert!(once
            .snapshot()
            .starts_with(&format!("NERDSS-RS {version} ")));
        let pending = dir.0.join("pending");
        fs::write(&pending, once.snapshot()).unwrap();
        let mut separate = Simulation::restore(&restored, &pending).unwrap();
        let mut combined = Simulation::restore(&restored, &start).unwrap();
        assert_eq!(combined.snapshot(), separate.snapshot());
        for _ in 1..10 {
            original.step().unwrap();
            combined.step().unwrap();
            separate.step().unwrap();
            assert_eq!(combined.snapshot(), separate.snapshot());
            // The original rates were reinstated without advancing time.
            assert!(original.particle_centers().eq(combined.particle_centers()));
        }
        let mut again = Simulation::restore(&changed, &pending).unwrap();
        once.run_to(10, dir.0.join("once")).unwrap();
        again.run_to(10, dir.0.join("again")).unwrap();
        assert_eq!(once.snapshot(), again.snapshot());
        if named {
            let values = fs::read_to_string(dir.0.join("again/observables_time.dat")).unwrap();
            assert!(values.starts_with("Time (s),net\n1e-07,1\n"));
        }
    }
}

#[test]
fn disabling_the_reverse_channel_retires_its_history() {
    let dir = points("state/reverse");
    dir.replace(
        "short.inp",
        "end reactions",
        "observeLabel = net\nend reactions",
    );
    let base = Model::load(dir.input()).unwrap();
    let change = dir.0.join("zero.inp");
    fs::write(&change, contact_edit("B", "988.19", "0")).unwrap();
    let model = Model::load_with_add(dir.input(), change).unwrap();
    let mut original =
        Simulation::with_coordinates(&base, 3, Path::new(GUI).join("state/contact.txt")).unwrap();
    original.run_to(1, dir.0.join("first")).unwrap();
    let mut next = Simulation::restore(&model, dir.0.join("first/restart.rsdat")).unwrap();
    let saved = dir.0.join("saved");
    fs::write(&saved, next.snapshot()).unwrap();
    let mut split = Simulation::restore(&model, saved).unwrap();
    next.run_to(10, dir.0.join("full")).unwrap();
    split.run_to(10, dir.0.join("last")).unwrap();
    assert_eq!(next.snapshot(), split.snapshot());
    let data = fs::read_to_string(dir.0.join("last/observables_time.dat")).unwrap();
    assert!(data.lines().skip(1).all(|r| r.ends_with(",1")));
}

#[test]
fn population_labels_start_with_the_created_or_removed_type() {
    for (kind, expected) in [("parent", 17), ("source", 14), ("sink", 10)] {
        let dir = points(kind);
        dir.replace(
            "short.inp",
            "end reactions",
            "observeLabel = copies\nend reactions",
        );
        let model = Model::load(dir.input()).unwrap();
        let mut sim = Simulation::new(&model, 207).unwrap();
        let first = dir.0.join("first");
        sim.run_to_with_cpp(4, &first).unwrap();
        let mut split = Simulation::import_cpp_with_rng(
            &model,
            first.join("restart.dat"),
            first.join("rng_state"),
        )
        .unwrap();
        assert_eq!(sim.snapshot(), split.snapshot());
        sim.run_to(10, dir.0.join("last")).unwrap();
        split.run_to(10, dir.0.join("import")).unwrap();
        assert_eq!(sim.snapshot(), split.snapshot());
        let read =
            |part: &str| fs::read_to_string(dir.0.join(part).join("observables_time.dat")).unwrap();
        assert!(read("first").starts_with("Time (s),copies\n0,0\n"));
        assert!(read("last").ends_with(&format!("1e-06,{expected}\n")));
        assert_eq!(read("last"), read("import"));
    }
}

fn observed_coupling(free: bool, shared: bool) -> Temp {
    let dir = points("state/coupled");
    for (before, after) in [
        ("A : 12", "A : 1"),
        ("B : 4", "B : 1"),
        ("s~U", "s~Q"),
        ("s~P", "s~U"),
        ("s~Q", "s~P"),
        ("onRate3Dka = 988.19", "onRate3Dka = 1e10"),
        ("offRatekb = 99.15", "offRatekb = 0"),
        ("kcat = 1000", "kcat = 1e10"),
        (
            "rate = 1000000",
            if free { "rate = 1e10" } else { "rate = 0" },
        ),
        (
            "rxnLabel = change",
            "rxnLabel = change\n    observeLabel = events",
        ),
        (
            "coupledRxnLabel",
            if shared {
                "observeLabel = events\n    coupledRxnLabel"
            } else {
                "observeLabel = bound\n    coupledRxnLabel"
            },
        ),
    ] {
        dir.replace("short.inp", before, after);
    }
    let coords = fs::read_to_string("tests/fixtures/pair/contact.txt")
        .unwrap()
        .replace("COM    R", "COM    B");
    fs::write(dir.0.join("initial.txt"), coords).unwrap();
    dir
}

#[test]
fn observed_coupled_states_separate_release_free_and_bond_terms() {
    for free in [false, true] {
        for shared in [false, true] {
            let dir = observed_coupling(free, shared);
            let model = Model::load(dir.input()).unwrap();
            let mut direct =
                Simulation::with_coordinates(&model, 123, dir.0.join("initial.txt")).unwrap();
            let path = dir.0.join("first");
            direct.run_to_with_cpp(1, &path).unwrap();
            let rows = fs::read_to_string(path.join("observables_time.dat")).unwrap();
            let suffix = match (shared, free) {
                (true, _) => ",1",
                (false, true) => ",0,2",
                (false, false) => ",1,1",
            };
            assert!(rows.lines().last().unwrap().ends_with(suffix), "{rows}");
            assert!(direct.snapshot().starts_with("NERDSS-RS 38 "));
            let mut native = Simulation::restore(&model, path.join("restart.rsdat")).unwrap();
            let mut cpp = Simulation::import_cpp_with_rng(
                &model,
                path.join("restart.dat"),
                path.join("rng_state"),
            )
            .unwrap();
            for (name, sim) in [
                ("direct", &mut direct),
                ("native", &mut native),
                ("cpp", &mut cpp),
            ] {
                let out = dir.0.join(name);
                sim.run_to_with_cpp(4, &out).unwrap();
                let rows = fs::read_to_string(out.join("observables_time.dat")).unwrap();
                for row in rows.lines().skip(2) {
                    assert!(row.ends_with(if shared { ",1" } else { ",0,2" }), "{rows}");
                }
                let state = Simulation::import_cpp_with_rng(
                    &model,
                    out.join("restart.dat"),
                    out.join("rng_state"),
                )
                .unwrap();
                assert_eq!(sim.snapshot(), state.snapshot());
            }
            assert_eq!(direct.snapshot(), native.snapshot());
            assert_eq!(direct.snapshot(), cpp.snapshot());
        }
    }
}

#[test]
fn observed_coupled_state_declared_before_its_pair_keeps_initial_copies() {
    let dir = observed_coupling(false, true);
    let text = fs::read_to_string(dir.input()).unwrap();
    let (head, rules) = text.split_once("start reactions\n").unwrap();
    let (pair, state) = rules.split_once("    B(s~P) ->").unwrap();
    fs::write(
        dir.input(),
        format!(
            "{head}start reactions\n    B(s~P) ->{}{pair}end reactions\n",
            state.split_once("end reactions").unwrap().0
        ),
    )
    .unwrap();
    let model = Model::load(dir.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&model, 123, dir.0.join("initial.txt")).unwrap();
    let out = dir.0.join("run");
    sim.run_to(3, &out).unwrap();
    let rows = fs::read_to_string(out.join("observables_time.dat")).unwrap();
    assert!(rows.lines().skip(2).all(|r| r.ends_with(",2")), "{rows}");
    let state = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
    assert_eq!(sim.snapshot(), state.snapshot());
    dir.replace(
        "short.inp",
        "observeLabel = events",
        "observeLabel = one,two",
    );
    assert!(Model::load(dir.input()).is_err());
}

#[test]
fn independent_switches_keep_counts_when_their_particles_are_removed() {
    for style in ["events", "separate", "shared", "first"] {
        let dir = points("state/switch");
        let text = fs::read_to_string(dir.input()).unwrap();
        let (head, _) = text.split_once("start reactions").unwrap();
        dir.replace("B.mol", "countTransition = True", "countTransition = False");
        let names = if style == "separate" {
            ["changes", "lost"]
        } else {
            ["net", "net"]
        };
        let change = format!("B(s~U) -> B(s~P)\nrate=1e10\nobserveLabel={}\n", names[0]);
        let mut loss = "B(s~P) -> NULL\nrate=1e10\n".to_owned();
        if style != "events" {
            loss.push_str(&format!("observeLabel={}\n", names[1]));
        }
        let rules = if style == "first" {
            loss + &change
        } else {
            change + &loss
        };
        fs::write(
            dir.input(),
            format!("{head}start reactions\n{rules}end reactions\n"),
        )
        .unwrap();
        let model = Model::load(dir.input()).unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        let out = dir.0.join("first");
        sim.run_to_with_cpp(2, &out).unwrap();
        let restored =
            Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
                .unwrap();
        assert_eq!(restored.snapshot(), sim.snapshot());
        assert_eq!(sim.population(), 0);
        // An original C++ file omits the next ID when no particles survive.
        let raw = fs::read_to_string(out.join("restart.dat")).unwrap();
        let (base, ids) = raw.split_once(" RX1 ").unwrap();
        let without_ids = format!("{base}\n{}", ids.split_once('\n').unwrap().1);
        let legacy = out.join("legacy.dat");
        fs::write(&legacy, without_ids).unwrap();
        let imported =
            Simulation::import_cpp_with_rng(&model, &legacy, out.join("rng_state")).unwrap();
        assert_eq!(imported.population(), 0);
        if style == "events" {
            let raw = fs::read_to_string(&legacy).unwrap();
            let excessive = raw.replacen("\nnet 12\n", "\nnet 25\n", 1);
            assert_ne!(raw, excessive);
            fs::write(&legacy, excessive).unwrap();
            assert!(
                Simulation::import_cpp_with_rng(&model, &legacy, out.join("rng_state")).is_err()
            );
        }
        let native = out.join("imported.rsdat");
        fs::write(&native, imported.snapshot()).unwrap();
        assert_eq!(
            Simulation::restore(&model, native).unwrap().snapshot(),
            imported.snapshot()
        );
        let rows = fs::read_to_string(out.join("observables_time.dat")).unwrap();
        let cells: Vec<_> = rows
            .lines()
            .rev()
            .take(2)
            .map(|r| r.split_once(',').unwrap().1)
            .collect();
        let expected = match style {
            "events" => ["12", "12"],
            "separate" => ["12,0", "12,12"],
            "shared" => ["0", "12"],
            "first" => ["12", "24"],
            _ => unreachable!(),
        };
        assert_eq!(cells, expected, "{style}");
        assert!(sim.snapshot().starts_with("NERDSS-RS 36 "));
        let mut next = Simulation::restore(&model, out.join("restart.rsdat")).unwrap();
        sim.step().unwrap();
        next.step().unwrap();
        assert_eq!(sim.snapshot(), next.snapshot());
    }
}

#[test]
fn mixed_independent_rules_keep_absolute_ids_and_state_labels() {
    let dir = points("state/switch");
    for name in ["A.mol", "B.mol"] {
        dir.replace(name, "countTransition = True", "countTransition = False");
    }
    let text = fs::read_to_string(dir.input()).unwrap();
    let (head, _) = text.split_once("start reactions").unwrap();
    let head = head.replace("B : 12", "A : 5\n    B : 12");
    let rules = "\
B(s~U) -> B(s~U) + A(s)
rate = 1e6
observeLabel = made
B(s~U) -> B(s~P)
rate = 1.5e6
rxnLabel = turn
observeLabel = changes
NULL -> B(s~P)
rate = 15
observeLabel = made
A(s) -> NULL
rate = 2e6
observeLabel = lost
B(s~P) -> B(s~U)
rate = 1e6
observeLabel = changes";
    fs::write(
        dir.input(),
        format!("{head}start reactions\n{rules}\nend reactions\n"),
    )
    .unwrap();
    let model = Model::load(dir.input()).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    let out = dir.0.join("exchange");
    sim.run_to_with_cpp(4, &out).unwrap();
    let file = out.join("restart.dat");
    let rng = out.join("rng_state");
    let raw = fs::read_to_string(&file).unwrap();
    let records = raw.split_once("#Reactions\n").unwrap().1;
    assert!(records.starts_with("5 2 0 3 0 3\n1 0 turn\n"));
    assert!(records.contains("\n4 1 nonspecified\n"));
    assert!(records.contains("\n0 0\n5 0\n1 made\n"));
    assert!(records.contains("\n2 1\n3 0\n1 made\n"));
    assert!(records.contains("\n3 2\n4 0\n1 lost\n"));
    assert!(records.contains("1 B 1\n1\ns 1 0\nP 0\n"));
    let mut resumed = Simulation::import_cpp_with_rng(&model, &file, &rng).unwrap();
    assert_eq!(resumed.snapshot(), sim.snapshot());
    for _ in 4..10 {
        resumed.step().unwrap();
        sim.step().unwrap();
        assert_eq!(resumed.snapshot(), sim.snapshot());
    }
    for (before, after) in [
        ("1 0 turn", "0 0 turn"),
        ("1 B 1\n1\ns 1 0\nP 0\n", "1 B 1\n1\ns 1 0\nU 0\n"),
    ] {
        fs::write(&file, raw.replacen(before, after, 1)).unwrap();
        assert!(Simulation::import_cpp_with_rng(&model, &file, &rng).is_err());
    }
}

#[test]
fn added_templates_and_disabled_contact_directions_compose_in_native_restarts() {
    let dir = points("state/reverse");
    dir.replace(
        "short.inp",
        "end reactions",
        "observeLabel = net\nend reactions",
    );
    let model = Model::load(dir.input()).unwrap();
    let mut base =
        Simulation::with_coordinates(&model, 3, Path::new(GUI).join("state/contact.txt")).unwrap();
    base.run_to(1, dir.0.join("start")).unwrap();
    let path = dir.0.join("start/restart.rsdat");
    let add = add_contact(&dir, "extra");
    let disable = dir.0.join("disable.inp");
    fs::write(&disable, contact_edit("B", "988.19", "0")).unwrap();
    let first = Model::load_with_add(dir.input(), &add).unwrap();
    let both = Model::load_with_additions(dir.input(), &[&add, &disable]).unwrap();
    let parent = Simulation::restore(&first, &path).unwrap();
    let pause = dir.0.join("pause");
    fs::write(&pause, parent.snapshot()).unwrap();
    let mut staged = Simulation::restore(&both, &pause).unwrap();
    let mut direct = Simulation::restore(&both, &path).unwrap();
    assert_eq!(direct.snapshot(), staged.snapshot());
    staged.run_to(10, dir.0.join("staged")).unwrap();
    direct.run_to(10, dir.0.join("direct")).unwrap();
    assert_eq!(direct.snapshot(), staged.snapshot());
    for name in [
        "observables_time.dat",
        "transition_matrix_time.dat",
        "copy_numbers_time.dat",
    ] {
        assert_eq!(
            fs::read(dir.0.join("direct").join(name)).unwrap(),
            fs::read(dir.0.join("staged").join(name)).unwrap()
        );
    }
}

#[test]
fn disabling_then_reenabling_does_not_revive_a_retired_contact() {
    let dir = points("state/reverse");
    let model = Model::load(dir.input()).unwrap();
    let mut base =
        Simulation::with_coordinates(&model, 3, Path::new(GUI).join("state/contact.txt")).unwrap();
    base.run_to(1, dir.0.join("start")).unwrap();
    let path = dir.0.join("start/restart.rsdat");
    let off = dir.0.join("off.inp");
    let on = dir.0.join("on.inp");
    fs::write(&off, contact_edit("B", "988.19", "0")).unwrap();
    fs::write(&on, contact_edit("B", "988.19", "99.15")).unwrap();
    let first = Model::load_with_add(dir.input(), &off).unwrap();
    let both = Model::load_with_additions(dir.input(), &[&off, &on]).unwrap();
    let pause = dir.0.join("pause");
    fs::write(
        &pause,
        Simulation::restore(&first, &path).unwrap().snapshot(),
    )
    .unwrap();
    let mut staged = Simulation::restore(&both, &pause).unwrap();
    let mut direct = Simulation::restore(&both, &path).unwrap();
    assert!(
        direct.snapshot() == staged.snapshot(),
        "a zero-step save changed the retained history"
    );
    let same = Model::load_with_additions(dir.input(), &[&off, &on, &on]).unwrap();
    for _ in 1..10 {
        staged.step().unwrap();
        direct.step().unwrap();
        assert!(direct.snapshot() == staged.snapshot());
        fs::write(&pause, staged.snapshot()).unwrap();
        let restarted = Simulation::restore(&same, &pause).unwrap();
        // Repeating the active rates may change the file identity. All
        // new observations and the next update still have to agree.
        let mut next = restarted;
        let mut control = direct.clone();
        if control.iteration() < 10 {
            next.step().unwrap();
            control.step().unwrap();
            assert!(next.particle_centers().eq(control.particle_centers()));
            assert!(next.particle_states().eq(control.particle_states()));
        }
    }
}

#[test]
fn serial_conversion_recovers_the_source_channel_counter_and_stream() {
    for (case, off, initial_p, seed) in [
        ("convert", None, false, 1),
        ("reverse", Some("99.15"), false, 3),
        ("reverse", Some("99.15"), true, 4),
        ("reverse", Some("988.19"), false, 1),
        ("reverse", Some("0"), false, 1),
    ] {
        let dir = points(&format!("state/{case}"));
        dir.replace(
            "short.inp",
            "end reactions",
            "    observeLabel = net\nend reactions",
        );
        if initial_p {
            dir.replace("short.inp", "B : 1 (s~U)", "B : 1 (s~P)");
        }
        if let Some(rate) = off.filter(|&r| r != "99.15") {
            dir.replace(
                "short.inp",
                "offRatekb = 99.15",
                &format!("offRatekb = {rate}"),
            );
        }
        let model = Model::load(dir.input()).unwrap();
        let start =
            Simulation::with_coordinates(&model, seed, Path::new(GUI).join("state/contact.txt"))
                .unwrap();
        let mut full = start.clone();
        full.run_to(10, dir.0.join("full")).unwrap();
        for step in [1, 2, 5, 9] {
            let out = dir.0.join(format!("first-{step}"));
            let mut first = start.clone();
            first.run_to_with_cpp(step, &out).unwrap();
            let record = out.join("restart.dat");
            let rng = out.join("rng_state");
            let mut loaded = Simulation::import_cpp_with_rng(&model, &record, &rng).unwrap();
            assert_eq!(first.snapshot(), loaded.snapshot());
            loaded
                .run_to(10, dir.0.join(format!("last-{step}")))
                .unwrap();
            assert_eq!(full.snapshot(), loaded.snapshot());
            assert_eq!(loaded.association_count(), 0);
            let text = fs::read_to_string(&record).unwrap();
            let header = if off.is_some() {
                "2 1 1 0 0 3"
            } else {
                "1 1 0 0 0 3"
            };
            assert!(text.contains(&format!("#Reactions\n{header}\n")));
            if step == 1 && off == Some("99.15") {
                for (from, to) in [
                    ("2 0 0 1\n1 net twoStates", "2 0 0 1\n1 wrong twoStates"),
                    ("2 0 1\n2 0 2", "2 0 1\n2 0 1"),
                    ("1 0\n2 0 0 1\n1 net", "1 1\n2 0 0 1\n1 net"),
                    ("#Observables\n1\nnet ", "#Observables\n1\nnet 90"),
                ] {
                    let edit = text.replacen(from, to, 1);
                    assert_ne!(edit, text);
                    fs::write(&record, edit).unwrap();
                    assert!(Simulation::import_cpp_with_rng(&model, &record, &rng).is_err());
                }
            }
        }
    }
}

#[test]
fn contact_text_carries_the_writer_previous_rates_and_exact_source_channel() {
    for off_rate in ["0", "199", "988.190000001"] {
        let dir = points("state/reverse");
        dir.replace(
            "short.inp",
            "end reactions",
            "observeLabel = net\nend reactions",
        );
        let first = dir.0.join("first.inp");
        let second = dir.0.join("second.inp");
        fs::write(&first, contact_edit("B", "988.19", off_rate)).unwrap();
        fs::write(&second, contact_edit("B", "988.19", "99.15")).unwrap();
        let base = Model::load(dir.input()).unwrap();
        let changed = Model::load_with_add(dir.input(), &first).unwrap();
        let restored = Model::load_with_additions(dir.input(), &[&first, &second]).unwrap();
        let mut source =
            Simulation::with_coordinates(&base, 3, Path::new(GUI).join("state/contact.txt"))
                .unwrap();
        let root = dir.0.join("base");
        source.run_to_with_cpp(1, &root).unwrap();
        let mut next = Simulation::restore(&changed, root.join("restart.rsdat")).unwrap();
        let immediate = dir.0.join("immediate");
        next.run_to_with_cpp(1, &immediate).unwrap();
        for path in [&root, &immediate] {
            let native = Simulation::restore(&restored, path.join("restart.rsdat")).unwrap();
            let imported = Simulation::import_cpp_with_rng(
                &restored,
                path.join("restart.dat"),
                path.join("rng_state"),
            )
            .unwrap();
            assert_eq!(native.snapshot(), imported.snapshot());
        }
        let mut again = Simulation::import_cpp_with_rng(
            &changed,
            immediate.join("restart.dat"),
            immediate.join("rng_state"),
        )
        .unwrap();
        assert_eq!(next.snapshot(), again.snapshot());
        for _ in 1..10 {
            next.step().unwrap();
            again.step().unwrap();
            assert_eq!(again.snapshot(), next.snapshot());
        }
        let raw = fs::read_to_string(root.join("restart.dat")).unwrap();
        let marker = raw
            .lines()
            .find_map(|line| line.split_once(" PC1 ").map(|(_, value)| value))
            .unwrap();
        let original = marker.split_whitespace().collect::<Vec<_>>();
        assert_eq!(&original[2..], &["1", "0"]);
        let file = dir.0.join("plain.dat");
        for replacement in [
            "0 0 1 0".to_string(),
            format!("{} {} 1 1", original[0], original[1]),
            format!("{} {} 0", original[0], original[1]),
        ] {
            fs::write(&file, raw.replace(marker, &replacement)).unwrap();
            assert!(
                Simulation::import_cpp_with_rng(&restored, &file, root.join("rng_state")).is_err()
            );
        }
        // Identical raw reaction lists occur both before and after
        // the inactive interval. Only a marked or selected cut is unique.
        fs::write(&file, raw.replace(&format!(" PC1 {marker}"), "")).unwrap();
        assert!(matches!(
            Simulation::import_cpp_with_rng(&restored, &file, root.join("rng_state")),
            Err(message) if message.contains("--cpp-stage")
        ));
        let status = dir
            .cmd()
            .args([
                "-f",
                "short.inp",
                "--import-cpp",
                "plain.dat",
                "--cpp-stage",
                "0",
                "--cpp-rng",
                "base/rng_state",
                "-a",
                "first.inp",
                "-a",
                "second.inp",
                "--until",
                "1",
                "--out",
                "selected",
            ])
            .status()
            .unwrap();
        assert!(status.success());
        assert_eq!(
            Simulation::restore(&restored, root.join("restart.rsdat"))
                .unwrap()
                .snapshot(),
            fs::read_to_string(dir.0.join("selected/restart.rsdat")).unwrap()
        );
    }
}

#[test]
fn binding_after_a_conversion_uses_separate_product_and_reverse_ids() {
    for (case, off) in [
        ("convert", None),
        ("reverse", Some("0")),
        ("reverse", Some("99.15")),
    ] {
        let dir = points(&format!("state/{case}"));
        let template = fs::read_to_string(dir.0.join("A.mol")).unwrap();
        for name in ["C", "D"] {
            fs::write(
                dir.0.join(format!("{name}.mol")),
                template.replace("Name = A", &format!("Name = {name}")),
            )
            .unwrap();
        }
        dir.replace("short.inp", "end molecules", "C : 1\nD : 1\nend molecules");
        if off == Some("0") {
            dir.replace("short.inp", "offRatekb = 99.15", "offRatekb = 0");
        }
        dir.replace("short.inp","end reactions",
            "observeLabel=net\nC(s)+D(s)<->C(s!1).D(s!1)\nobserveLabel=net\nonRate3Dka=988.19\noffRatekb=99.15\nsigma=2\nend reactions");
        let coords = dir.0.join("coords");
        fs::write(
            &coords,
            "ATOM      1 COM    A     1      -1.000   0.000   0.000\n\
            ATOM      2 COM    B     2       1.000   0.000   0.000\n\
            ATOM      3 COM    C     3       9.000   0.000   0.000\n\
            ATOM      4 COM    D     4      11.000   0.000   0.000\n",
        )
        .unwrap();
        let model = Model::load(dir.input()).unwrap();
        let mut checked = false;
        for seed in 1..=16 {
            let mut direct = Simulation::with_coordinates(&model, seed, &coords).unwrap();
            direct.step().unwrap();
            if direct.links().count() == 0 {
                continue;
            }
            let path = dir.0.join("saved");
            direct.run_to_with_cpp(1, &path).unwrap();
            let record = path.join("restart.dat");
            let rng = path.join("rng_state");
            let mut resumed = Simulation::import_cpp_with_rng(&model, &record, &rng).unwrap();
            assert_eq!(resumed.snapshot(), direct.snapshot());
            let raw = fs::read_to_string(&record).unwrap();
            let back = usize::from(off.is_some());
            assert!(raw.contains(&format!("#Reactions\n{} 2 {} 0 0 6\n", 3 + back, 1 + back)));
            assert!(raw.contains("\n5 0 2 0 \0 1\n"));
            let (head, tail) = raw.split_once("#All Molecules and coordinates\n").unwrap();
            for (old, wrong) in [
                (format!("\n3 0 {back}\n"), format!("\n3 0 {}\n", 1 - back)),
                ("\n5 0 2 0 \0 1\n".to_owned(), "\n6 0 2 0 \0 1\n".to_owned()),
            ] {
                assert!(tail.contains(&old));
                fs::write(
                    &record,
                    format!(
                        "{head}#All Molecules and coordinates\n{}",
                        tail.replacen(&old, &wrong, 1)
                    ),
                )
                .unwrap();
                assert!(Simulation::import_cpp_with_rng(&model, &record, &rng).is_err());
            }
            for _ in 1..10 {
                direct.step().unwrap();
                resumed.step().unwrap();
                assert_eq!(resumed.snapshot(), direct.snapshot());
            }
            checked = true;
            break;
        }
        assert!(checked, "missing bound case {case} {off:?}");
    }
}

#[test]
fn interleaved_dimer_pools_retain_the_original_point_bond_sequence() {
    let dir = points("state/reverse");
    let template = fs::read_to_string(dir.0.join("A.mol")).unwrap();
    for kind in ["C", "D", "E", "F"] {
        fs::write(
            dir.0.join(format!("{kind}.mol")),
            template.replace("Name = A", &format!("Name = {kind}")),
        )
        .unwrap();
    }
    dir.replace(
        "short.inp",
        "end molecules",
        "C : 1\nD : 1\nE : 1\nF : 1\nend molecules",
    );
    dir.replace("short.inp","start reactions",
        "start reactions\nC(s)+D(s)<->C(s!1).D(s!1)\nobserveLabel=bonds\nonRate3Dka=988.19\noffRatekb=1000000\nsigma=2");
    dir.replace("short.inp","end reactions",
        "observeLabel=net\nE(s)+F(s)<->E(s!1).F(s!1)\nobserveLabel=pairs\nonRate3Dka=988.19\noffRatekb=1000000\nsigma=2\nend reactions");
    let coords = dir.0.join("coords");
    fs::write(
        &coords,
        "ATOM      1 COM    A     1      -1.000   0.000   0.000\n\
        ATOM      2 COM    B     2       1.000   0.000   0.000\n\
        ATOM      3 COM    C     3       9.000   0.000   0.000\n\
        ATOM      4 COM    D     4      11.000   0.000   0.000\n\
        ATOM      5 COM    E     5     -11.000   0.000   0.000\n\
        ATOM      6 COM    F     6      -9.000   0.000   0.000\n",
    )
    .unwrap();
    let model = Model::load(dir.input())
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut sim = Simulation::with_coordinates(&model, 3, &coords).unwrap();
    let folder = dir.0.join("both");
    sim.run_to_with_cpp(4, &folder).unwrap();
    let path = folder.join("restart.dat");
    let rng = folder.join("rng_state");
    let mut loaded = Simulation::import_cpp_with_rng(&model, &path, &rng).unwrap();
    assert_eq!(sim.snapshot(), loaded.snapshot());
    let original = fs::read_to_string(&path).unwrap();
    assert!(original.contains(" PB1 2 1 0\n"));
    for bad in [" PB1 3 1 0", " PB1 2 2 0", " PB1 2 1 1", " PB1 2 0 0"] {
        fs::write(&path, original.replace(" PB1 2 1 0", bad)).unwrap();
        assert!(Simulation::import_cpp_with_rng(&model, &path, &rng).is_err());
    }
    fs::write(&path, original.replace(" PB1 2 1 0", "")).unwrap();
    let plain = Simulation::import_cpp_with_rng(&model, &path, &rng).unwrap();
    assert_ne!(sim.snapshot(), plain.snapshot());
    assert!(sim.links().eq(plain.links()));
    for _ in 4..10 {
        loaded.step().unwrap();
        sim.step().unwrap();
        assert_eq!(sim.snapshot(), loaded.snapshot());
    }
}

#[test]
fn stock_binding_history_requires_a_proven_conversion_on_the_other_pair() {
    let dir = points("state/reverse");
    let a = fs::read_to_string(dir.0.join("A.mol")).unwrap();
    fs::write(dir.0.join("C.mol"), a.replace("Name = A", "Name = C")).unwrap();
    dir.replace("short.inp", "end molecules", "C : 1\nend molecules");
    dir.replace("short.inp","end reactions",
        "observeLabel=net\nB(s~U)+C(s)<->B(s~U!1).C(s!1)\nobserveLabel=bonds\nonRate3Dka=988.19\noffRatekb=1000000\nsigma=2\nend reactions");
    let coords = dir.0.join("coords");
    fs::write(
        &coords,
        "ATOM      1 COM    A     1      -1.000   0.000   0.000\n\
        ATOM      2 COM    B     2       1.000   0.000   0.000\n\
        ATOM      3 COM    C     3       3.000   0.000   0.000\n",
    )
    .unwrap();
    let model = Model::load(dir.input())
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    for seed in 1..=16 {
        let mut sim = Simulation::with_coordinates(&model, seed, &coords).unwrap();
        let folder = dir.0.join(format!("step-{seed}"));
        sim.run_to_with_cpp(1, &folder).unwrap();
        let path = folder.join("restart.dat");
        let stream = folder.join("rng_state");
        let saved = fs::read_to_string(&path).unwrap();
        if !saved.contains("\n2 0 1 1 P 0\n") {
            continue;
        }
        let (head, tail) = saved
            .split_once("#All Molecules and coordinates\n")
            .unwrap();
        let plain = head
            .lines()
            .map(|line| line.split_once(" PC1 ").map_or(line, |(s, _)| s))
            .collect::<Vec<_>>()
            .join("\n");
        let mut rows = tail.lines().map(str::to_string).collect::<Vec<_>>();
        assert_eq!(rows[10], "1 1");
        assert!(rows[25..31].iter().all(|row| row == "0"));
        // The two channels have the same on rate and separation.
        // Recreate the six pre-resolution rows of B's contact with C.
        let earlier = rows[10..16].to_vec();
        rows[25..31].clone_from_slice(&earlier);
        rows[25] = "1 2".into();
        let import = |rows: &[String]| {
            fs::write(
                &path,
                format!(
                    "{plain}\n#All Molecules and coordinates\n{}\n",
                    rows.join("\n")
                ),
            )
            .unwrap();
            Simulation::import_cpp_with_rng(&model, &path, &stream)
        };
        let mut imported = import(&rows).unwrap();
        assert_eq!(sim.snapshot(), imported.snapshot());
        let mut wrong = rows.clone();
        wrong[29] = "1 0.25".into();
        assert!(import(&wrong).is_err());
        rows[10..16].fill("0".into());
        assert!(import(&rows).is_err());
        for _ in 1..10 {
            sim.step().unwrap();
            imported.step().unwrap();
            assert_eq!(sim.snapshot(), imported.snapshot());
        }
        return;
    }
    panic!("missing conversion")
}

#[test]
fn free_and_contact_changes_share_forward_numbers_but_reverse_the_product_list() {
    for first in [true, false] {
        let dir = points("state/reverse");
        let free = "B(s~P) -> B(s~U)\nrate=1000000\nobserveLabel=down";
        dir.replace(
            "short.inp",
            "offRatekb = 99.15",
            "offRatekb = 99.15\nobserveLabel=net",
        );
        if first {
            dir.replace(
                "short.inp",
                "start reactions",
                &format!("start reactions\n{free}"),
            );
        } else {
            dir.replace(
                "short.inp",
                "end reactions",
                &format!("{free}\nend reactions"),
            );
        }
        let model = Model::load(dir.input()).unwrap();
        let mut direct =
            Simulation::with_coordinates(&model, 1, Path::new(GUI).join("state/contact.txt"))
                .unwrap();
        let (input, output, free_id) = if first {
            ("1 1 0", "2 0 -1 0 1", "0 0")
        } else {
            ("1 0 0", "2 0 0 1 -1", "2 1")
        };
        for step in 1..=6 {
            let folder = dir.0.join(format!("step-{step}"));
            direct.run_to_with_cpp(step, &folder).unwrap();
            let record = folder.join("restart.dat");
            let rng = folder.join("rng_state");
            let text = fs::read_to_string(&record).unwrap();
            assert!(text.contains("#Reactions\n3 2 1 0 0 3\n"));
            assert!(text.contains(&format!(
                "\n{free_id} nonspecified\n0 0 0 1\n1 down oneStates\n"
            )));
            let site = text.split_once("\n1 U\n").unwrap().1;
            assert_eq!(site.lines().nth(3), Some(input));
            assert_eq!(
                site.split_once("\n2 P\n").unwrap().1.lines().nth(3),
                Some(output)
            );
            let resumed = Simulation::import_cpp_with_rng(&model, &record, &rng).unwrap();
            let native = Simulation::restore(&model, folder.join("restart.rsdat")).unwrap();
            assert_eq!(resumed.snapshot(), direct.snapshot());
            assert_eq!(native.snapshot(), direct.snapshot());
            if first && step == 1 {
                // The stock program uses fixed decimals for free reaction
                // geometry. Its identifiers remain integers.
                let fixed = text.replacen(
                    "\n-1.0\n-1.0\n1.0 nan nan nan nan nan\n0.0 0.0 1.0\n",
                    "\n-1.00000000000000000000\n-1.00000000000000000000\n1.00000000000000000000 nan nan nan nan nan\n0.00000000000000000000 0.00000000000000000000 1.00000000000000000000\n", 1);
                assert_ne!(text, fixed);
                fs::write(&record, &fixed).unwrap();
                let from_fixed = Simulation::import_cpp_with_rng(&model, &record, &rng).unwrap();
                assert_eq!(from_fixed.snapshot(), direct.snapshot());
                for bad in [
                    fixed.replacen("\n0 0 nonspecified\n", "\n0 0.0 nonspecified\n", 1),
                    fixed.replacen("\n-1.00000000000000000000\n", "\n-0.5\n", 1),
                ] {
                    assert_ne!(fixed, bad);
                    fs::write(&record, bad).unwrap();
                    assert!(Simulation::import_cpp_with_rng(&model, &record, &rng).is_err());
                }
                let wrong = text.replacen("\n2 0 -1 0 1\n", "\n2 0 -1 1 0\n", 1);
                assert_ne!(text, wrong);
                fs::write(&record, wrong).unwrap();
                assert!(Simulation::import_cpp_with_rng(&model, &record, &rng).is_err());
            }
        }
    }
}

#[test]
fn shared_free_and_contact_labels_keep_the_total_and_both_counters() {
    for first in [false, true] {
        let dir = points("state/reverse");
        let free = "B(s~P) -> B(s~U)\nrate=1e7\nobserveLabel=net";
        dir.replace(
            "short.inp",
            "offRatekb = 99.15",
            "offRatekb = 99.15\nobserveLabel=net",
        );
        if first {
            dir.replace(
                "short.inp",
                "start reactions",
                &format!("start reactions\n{free}"),
            );
        } else {
            dir.replace(
                "short.inp",
                "end reactions",
                &format!("{free}\nend reactions"),
            );
        }
        let model = Model::load(dir.input()).unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 1, Path::new(GUI).join("state/contact.txt"))
                .unwrap();
        for t in 1..=8 {
            let path = dir.0.join(t.to_string());
            sim.run_to_with_cpp(t, &path).unwrap();
            let file = path.join("restart.dat");
            let rng = path.join("rng_state");
            let data = fs::read_to_string(&file).unwrap();
            let free_part = data
                .split_once(" PS1 1 ")
                .unwrap()
                .1
                .split_whitespace()
                .next()
                .unwrap()
                .parse::<i64>()
                .unwrap();
            let observed = fs::read_to_string(path.join("observables_time.dat")).unwrap();
            let expected = observed
                .lines()
                .last()
                .unwrap()
                .split(',')
                .nth(1)
                .unwrap()
                .parse::<i64>()
                .unwrap();
            assert!(data.contains(&format!("\nnet {expected}\n")));
            if t == 1 {
                assert_eq!(free_part, i64::from(first));
                assert_eq!(expected, free_part + 1);
            }
            let mut loaded = Simulation::import_cpp_with_rng(&model, &file, &rng).unwrap();
            assert_eq!(sim.snapshot(), loaded.snapshot());
            let mut direct = sim.clone();
            direct.step().unwrap();
            loaded.step().unwrap();
            assert_eq!(direct.snapshot(), loaded.snapshot());
            if t == 1 {
                for record in [" PS1 1 -10", " PS1 1 9999", " PS1 2 0 0", " PS1 2 1", ""] {
                    fs::write(&file, data.replace(&format!(" PS1 1 {free_part}"), record)).unwrap();
                    assert!(Simulation::import_cpp_with_rng(&model, &file, &rng).is_err());
                }
            }
        }
    }
}

#[test]
fn shared_free_subtotal_cannot_use_another_kinds_visits() {
    for reverse in ["", "B(s~P) -> B(s~U)\nrate=1e6\nobserveLabel=net\n"] {
        let dir = points("state/reverse");
        dir.replace(
            "short.inp",
            "end reactions",
            &format!("observeLabel=net\nB(s~U) -> B(s~P)\nrate=1e7\nobserveLabel=net\n{reverse}end reactions"),
        );
        let model = Model::load(dir.input()).unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 1, Path::new(GUI).join("state/contact.txt"))
                .unwrap();
        let path = dir.0.join("out");
        sim.run_to_with_cpp(1, &path).unwrap();
        let file = path.join("restart.dat");
        let rng = path.join("rng_state");
        let saved = fs::read_to_string(&file).unwrap();
        let good = Simulation::import_cpp_with_rng(&model, &file, &rng).unwrap();
        assert_eq!(good.snapshot(), sim.snapshot());
        let (head, rest) = saved.split_once(" PS1 1 ").unwrap();
        let (free, body) = rest.split_once('\n').unwrap();
        assert!(matches!(free, "0" | "1"));
        fs::write(&file, format!("{head} PS1 1 2\n{body}")).unwrap();
        assert!(Simulation::import_cpp_with_rng(&model, &file, &rng).is_err());
    }
}

#[test]
fn independent_free_subtotals_resolve_only_matching_unmarked_cuts() {
    let dir = points("state/reverse");
    dir.replace(
        "short.inp",
        "end reactions",
        "observeLabel=net\nB(s~U) -> B(s~P)\nrate=1e7\nobserveLabel=net\nend reactions",
    );
    let model = Model::load(dir.input()).unwrap();
    let mut sim =
        Simulation::with_coordinates(&model, 1, Path::new(GUI).join("state/contact.txt")).unwrap();
    let path = dir.0.join("one");
    sim.run_to_with_cpp(1, &path).unwrap();
    let file = path.join("restart.dat");
    let original = fs::read_to_string(&file).unwrap();
    let (head, meta) = original.split_once(" PC1 ").unwrap();
    let (tail, rest) = meta.split_once('\n').unwrap();
    let free = tail.split_once(" PS1 1 ").unwrap().1;
    let total = rest
        .lines()
        .find_map(|row| row.strip_prefix("net "))
        .unwrap();
    fs::write(dir.0.join("unmarked.dat"), format!("{head}\n{rest}")).unwrap();
    let counts = dir.0.join("counts.tsv");
    let import = |source: &str| {
        dir.cmd()
            .args([
                "-f",
                "short.inp",
                "--until",
                "1",
                "--import-cpp",
                source,
                "--cpp-rng",
                "one/rng_state",
                "--cpp-free-counts",
                "counts.tsv",
                "--export-cpp",
                "--out",
                "result",
            ])
            .output()
            .unwrap()
    };
    let valid = format!("1 net {total} {free}");
    for row in [
        String::new(),
        format!("2 net {total} {free}"),
        format!("1 other {total} {free}"),
        format!("1 net 99 {free}"),
        format!("1 net {total} 2"),
        format!("{valid}\n{valid}"),
        format!("{valid}\n1 other 0 0"),
        format!("{valid} extra"),
    ] {
        fs::write(&counts, format!("step label total free\n{row}\n")).unwrap();
        let result = import("unmarked.dat");
        assert!(!result.status.success(), "accepted {row}");
    }
    fs::write(&counts, format!("step\tlabel\ttotal\tfree\n{valid}\n")).unwrap();
    let conflict = import("one/restart.dat");
    assert!(!conflict.status.success());
    assert!(String::from_utf8_lossy(&conflict.stderr).contains("cannot override"));
    let result = import("unmarked.dat");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    for name in ["restart.rsdat", "restart.dat", "rng_state"] {
        assert_eq!(
            fs::read(path.join(name)).unwrap(),
            fs::read(dir.0.join("result").join(name)).unwrap()
        );
    }
}

#[test]
fn only_opposite_free_changes_have_a_unique_split_in_unmarked_contact_text() {
    for (source, target) in [("P", "U"), ("U", "P")] {
        let dir = points("state/reverse");
        dir.replace("short.inp","end reactions",&format!(
            "observeLabel=net\nB(s~{source}) -> B(s~{target})\nrate=1e7\nobserveLabel=net\nend reactions"));
        let model = Model::load(dir.input()).unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, 1, Path::new(GUI).join("state/contact.txt"))
                .unwrap();
        let path = dir.0.join("out");
        sim.run_to_with_cpp(1, &path).unwrap();
        let file = path.join("restart.dat");
        let rng = path.join("rng_state");
        let text = fs::read_to_string(&file).unwrap();
        let (head, meta) = text.split_once(" PC1 ").unwrap();
        assert!(meta.lines().next().unwrap().contains(" PS1 "));
        let unmarked = format!("{head}\n{}", meta.split_once('\n').unwrap().1);
        fs::write(&file, &unmarked).unwrap();
        let loaded = Simulation::import_cpp_with_rng(&model, &file, &rng);
        if source == "P" {
            assert_eq!(sim.snapshot(), loaded.unwrap().snapshot());
            assert!(unmarked.contains("\nnet 1\n"));
            fs::write(&file, unmarked.replace("\nnet 1\n", "\nnet 2\n")).unwrap();
            assert!(Simulation::import_cpp_with_rng(&model, &file, &rng).is_err());
            fs::write(&file, text.replace(" PS1 1 0\n", " PS1 1 1\n")).unwrap();
            assert!(Simulation::import_cpp_with_rng(&model, &file, &rng).is_err());
        } else {
            let error = loaded.err().unwrap();
            assert!(error.contains("require PS1"), "{error}");
        }
    }
}

#[test]
fn restoring_point_rates_preserves_free_reaction_order_and_shared_counts() {
    fn records(data: &str) -> &str {
        data.split_once("#MolTemplates")
            .unwrap()
            .1
            .split_once("#All Molecules and coordinates")
            .unwrap()
            .0
    }

    for first in [true, false] {
        let dir = points("state/reverse");
        let free = "B(s~P) -> B(s~U)\nrate=1e6\nobserveLabel=net";
        dir.replace(
            "short.inp",
            "offRatekb = 99.15",
            "offRatekb = 99.15\nobserveLabel=net",
        );
        if first {
            dir.replace(
                "short.inp",
                "start reactions",
                &format!("start reactions\n{free}"),
            );
        } else {
            dir.replace(
                "short.inp",
                "end reactions",
                &format!("{free}\nend reactions"),
            );
        }
        let edit = dir.0.join("edit.inp");
        let reset = dir.0.join("reset.inp");
        fs::write(&edit, contact_edit("B", "205", "302")).unwrap();
        fs::write(&reset, contact_edit("B", "988.19", "99.15")).unwrap();
        let base = Model::load(dir.input()).unwrap();
        let changed = Model::load_with_add(dir.input(), &edit).unwrap();
        let restored = Model::load_with_additions(dir.input(), &[&edit, &reset]).unwrap();
        let mut sim =
            Simulation::with_coordinates(&base, 1, Path::new(GUI).join("state/contact.txt"))
                .unwrap();
        let mut path = dir.0.join("initial");
        sim.run_to_with_cpp(1, &path).unwrap();
        let original = fs::read_to_string(path.join("restart.dat")).unwrap();
        assert!(original.contains(&format!(" PS1 1 {}\n", i64::from(first))));
        for (index, model) in [&changed, &restored].into_iter().enumerate() {
            let mut native = Simulation::restore(model, path.join("restart.rsdat")).unwrap();
            let imported = Simulation::import_cpp_with_rng(
                model,
                path.join("restart.dat"),
                path.join("rng_state"),
            )
            .unwrap();
            assert_eq!(native.snapshot(), imported.snapshot());
            path = dir.0.join(index.to_string());
            native.run_to_with_cpp(1, &path).unwrap();
            let saved = fs::read_to_string(path.join("restart.dat")).unwrap();
            assert_eq!(records(&saved) == records(&original), index == 1);
            let mut reread = Simulation::import_cpp_with_rng(
                model,
                path.join("restart.dat"),
                path.join("rng_state"),
            )
            .unwrap();
            assert_eq!(native.snapshot(), reread.snapshot());
            native.step().unwrap();
            reread.step().unwrap();
            assert_eq!(native.snapshot(), reread.snapshot());
        }
    }
}

#[test]
fn first_membrane_addition_carries_the_bulk_histogram_into_two_new_classes() {
    let dir = contact_pair();
    let mut edits = Vec::new();
    for (kind, source) in [("C", "A"), ("D", "C")] {
        let template = include_str!("fixtures/gui/A.mol")
            .replace("Name = A", &format!("Name = {kind}"))
            .replace("D = [10,10,10]", "isLipid = true\nD = [2,2,0]")
            .replace("Dr = [0.1,0.1,0.1]", "Dr = [0,0,0]");
        fs::write(dir.0.join(format!("{kind}.mol")), template).unwrap();
        let file = dir.0.join(format!("add-{kind}.inp"));
        fs::write(&file, format!("start molecules\n{kind} : 2\nend molecules\nstart reactions\n{source}(s)+{kind}(s)<->{source}(s!1).{kind}(s!1)\nonRate3Dka=988.19\noffRatekb=99.15\nsigma=2\nend reactions\n")).unwrap();
        edits.push(file);
    }
    let rate = dir.0.join("release.inp");
    fs::write(&rate, "start reactions\nA(s)+B(s)<->A(s!1).B(s!1)\nonRate3Dka=988.19\noffRatekb=1e9\nend reactions\n").unwrap();
    edits.push(rate);
    let parent = Model::load(dir.input()).unwrap();
    let mut bound = Simulation::with_coordinates(&parent, 1, dir.0.join("contact.txt")).unwrap();
    let start = dir.0.join("initial");
    bound.run_to_with_cpp(1, &start).unwrap();
    assert_eq!(bound.point_association_counts(), Some([1, 0, 0]));
    assert!(bound.snapshot().starts_with("NERDSS-RS 26 "));
    let mut previous = start.clone();
    for n in 1..=edits.len() {
        let model = Model::load_with_additions(dir.input(), &edits[..n]).unwrap();
        let mut staged = Simulation::restore(&model, previous.join("restart.rsdat")).unwrap();
        assert!(staged.snapshot().starts_with("NERDSS-RS 52 "));
        assert_eq!(staged.point_association_counts(), Some([1, 0, 0]));
        assert!(staged
            .particle_centers()
            .take(2)
            .eq(bound.particle_centers()));
        assert_eq!(staged.population(), 2 + 2 * n.min(2));
        assert!(staged.particle_centers().skip(2).all(|(_, p)| p[2] == -50.));
        let snapshot = staged.snapshot();
        for origin in [&previous, &start] {
            let native = Simulation::restore(&model, origin.join("restart.rsdat")).unwrap();
            let text = Simulation::import_cpp_with_rng(
                &model,
                origin.join("restart.dat"),
                origin.join("rng_state"),
            )
            .unwrap();
            assert_eq!(native.snapshot(), snapshot);
            assert_eq!(text.snapshot(), snapshot);
        }
        previous = dir.0.join(format!("step-{n}"));
        staged.run_to_with_cpp(1, &previous).unwrap();
        let mut imported = Simulation::import_cpp_with_rng(
            &model,
            previous.join("restart.dat"),
            previous.join("rng_state"),
        )
        .unwrap();
        assert_eq!(imported.snapshot(), snapshot);
        for step in 2..=8 {
            staged.step().unwrap();
            imported.step().unwrap();
            assert_eq!(staged.snapshot(), imported.snapshot());
            if n == 3 && step == 2 {
                assert_eq!(staged.links().count(), 0);
                assert_eq!(staged.point_association_counts(), Some([1, 0, 0]));
            }
        }
    }
    dir.replace(
        "short.inp",
        "WaterBox = [100,100,100]",
        "isSphere = true\n    sphereR = 50",
    );
    assert!(Model::load(dir.input()).is_ok());
    let reason = Model::load_with_add(dir.input(), &edits[0]).err().unwrap();
    assert!(reason.contains("parent geometry"), "{reason}");
}

#[test]
fn contact_records_reference_the_free_change_on_both_binding_directions() {
    let bind = "A(s)+B(s~U)<->A(s!1).B(s~U!1)\nonRate3Dka=1e10\noffRatekb=0\nsigma=2\nkcat=1e10\ncoupledRxnLabel=flip\nobserveLabel=bound";
    let free = "B(s~U)->B(s~P)\nrate=0\nrxnLabel=flip\nobserveLabel=edits";
    for (arrow, off, reverse) in [
        ("->", "", 0usize),
        ("<->", "offRatekb=0\n", 1),
        ("<->", "offRatekb=1e6\n", 1),
    ] {
        let contact = format!(
            "C(s)+B(s~U){arrow}C(s)+B(s~P)\nonRate3Dka=1e10\n{off}sigma=2\nobserveLabel=hits"
        );
        for (order, absolute, forward) in [
            ([free, bind, &contact], 0usize, 0),
            ([bind, free, &contact], 2, 1),
            ([&contact, free, bind], 1 + reverse, 1),
            ([&contact, bind, free], 3 + reverse, 2),
        ] {
            let dir = points("state/reverse");
            let c = fs::read_to_string(dir.0.join("A.mol"))
                .unwrap()
                .replace("Name = A", "Name = C");
            fs::write(dir.0.join("C.mol"), c).unwrap();
            let text = fs::read_to_string(dir.input()).unwrap();
            let (header, _) = text.split_once("end molecules").unwrap();
            fs::write(
                dir.input(),
                format!(
                    "{header}C : 1\nend molecules\nstart reactions\n{}\nend reactions\n",
                    order.join("\n")
                ),
            )
            .unwrap();
            let coords = dir.0.join("coords");
            fs::write(
                &coords,
                format!(
                    "{}ATOM      3 COM    C     3      12.000   0.000   0.000\n",
                    fs::read_to_string(Path::new(GUI).join("state/contact.txt")).unwrap()
                ),
            )
            .unwrap();
            let m = Model::load(dir.input()).unwrap();
            let mut sim = Simulation::with_coordinates(&m, 123, &coords).unwrap();
            for step in 1..=3 {
                let path = dir.0.join(format!("out-{step}"));
                sim.run_to_with_cpp(step, &path).unwrap();
                let restart = path.join("restart.dat");
                let rng = path.join("rng_state");
                let text = fs::read_to_string(&restart).unwrap();
                let ids = format!("1 {absolute} {forward} 0 flip ");
                assert_eq!(
                    text.lines().filter(|line| line.starts_with(&ids)).count(),
                    2
                );
                assert!(text.contains(&format!(
                    "#Reactions\n{} 3 {} 0 0 5\n",
                    4 + reverse,
                    1 + reverse
                )));
                let obs = fs::read_to_string(path.join("observables_time.dat")).unwrap();
                let expected = if step == 1 { ",1,0,0" } else { ",0,1,0" };
                assert!(obs.lines().last().unwrap().ends_with(expected), "{obs}");
                let mut from_text = Simulation::import_cpp_with_rng(&m, &restart, &rng).unwrap();
                assert_eq!(sim.snapshot(), from_text.snapshot());
                let mut direct = sim.clone();
                direct.step().unwrap();
                from_text.step().unwrap();
                assert_eq!(direct.snapshot(), from_text.snapshot());
                if step == 1 {
                    let wrong = path.join("other.dat");
                    fs::write(&wrong, text.replacen(&ids, "1 7 6 0 flip ", 1)).unwrap();
                    assert!(Simulation::import_cpp_with_rng(&m, &wrong, &rng).is_err());
                }
            }
        }
    }
}

#[test]
fn one_way_contact_survives_only_for_the_next_free_return_to_its_input() {
    for target in ["U", "Q"] {
        let dir = points("state/convert");
        dir.replace("B.mol", "state=s~U~P", "state=s~U~P~Q");
        dir.replace("short.inp", "onRate3Dka = 988.19", "onRate3Dka = 1e6");
        dir.replace(
            "short.inp",
            "end reactions",
            &format!("B(s~P)->B(s~{target})\nrate=1e11\nobserveLabel=recovered\nend reactions"),
        );
        let coords = dir.0.join("coords");
        fs::write(
            &coords,
            include_str!("fixtures/pair/contact.txt").replace("COM    R", "COM    B"),
        )
        .unwrap();
        let base = Model::load(dir.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&base, 1, &coords).unwrap();
        let cut = dir.0.join("cut");
        sim.run_to_with_cpp(1, &cut).unwrap();
        let records = |p: &Path| {
            let raw = fs::read_to_string(p.join("restart.dat")).unwrap();
            raw.split_once(" PC1 ")
                .unwrap()
                .1
                .split_whitespace()
                .nth(2)
                .unwrap()
                .parse::<usize>()
                .unwrap()
        };
        assert_eq!(records(&cut), usize::from(target == "U"));
        let mut serial =
            Simulation::import_cpp_with_rng(&base, cut.join("restart.dat"), cut.join("rng_state"))
                .unwrap();
        let mut native = Simulation::restore(&base, cut.join("restart.rsdat")).unwrap();
        let plain = dir.0.join("plain.dat");
        let stock = fs::read_to_string(cut.join("restart.dat"))
            .unwrap()
            .lines()
            .map(|line| line.split_once(" PC1 ").map_or(line, |p| p.0))
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(&plain, stock + "\n").unwrap();
        let mut legacy =
            Simulation::import_cpp_with_rng(&base, &plain, cut.join("rng_state")).unwrap();
        assert!(serial.snapshot() == sim.snapshot());
        assert!(native.snapshot() == sim.snapshot());
        assert!(legacy.snapshot() == sim.snapshot());
        for _ in 1..5 {
            sim.step().unwrap();
            serial.step().unwrap();
            native.step().unwrap();
            legacy.step().unwrap();
            assert!(serial.snapshot() == sim.snapshot());
            assert!(native.snapshot() == sim.snapshot());
            assert!(legacy.snapshot() == sim.snapshot());
        }
        if target == "U" {
            let edit = dir.0.join("pause.inp");
            fs::write(
                &edit,
                "start reactions\nB(s~P)->B(s~U)\nrate=0\nend reactions\n",
            )
            .unwrap();
            let updated = Model::load_with_add(dir.input(), edit).unwrap();
            let mut stopped = Simulation::restore(&updated, cut.join("restart.rsdat")).unwrap();
            let mut reread = Simulation::import_cpp_with_rng(
                &updated,
                cut.join("restart.dat"),
                cut.join("rng_state"),
            )
            .unwrap();
            let before = dir.0.join("immediate");
            stopped.run_to_with_cpp(1, &before).unwrap();
            assert_eq!(records(&before), 1);
            let after = dir.0.join("expired");
            stopped.run_to_with_cpp(2, &after).unwrap();
            reread.step().unwrap();
            assert!(reread.snapshot() == stopped.snapshot());
            assert_eq!(records(&after), 0);
        }
    }
}

#[test]
fn free_switch_across_capture_radii_restarts_at_each_step() {
    let root = Path::new("tests/fixtures/point_types");
    let file = root.join("mixed.inp");
    let dir = Temp::new();
    let path = dir.0.join("step.rsdat");
    for model in [
        Model::load(&file).unwrap(),
        Model::load_optimized(&file).unwrap(),
    ] {
        let mut direct = Simulation::with_coordinates(&model, 123, root.join("mixed.txt")).unwrap();
        let mut resumed = direct.clone();
        for step in 1..=model.last_iteration() {
            direct.step().unwrap();
            resumed.step().unwrap();
            assert_eq!(resumed.snapshot(), direct.snapshot(), "step {step}");
            fs::write(&path, direct.snapshot()).unwrap();
            resumed = Simulation::restore(&model, &path).unwrap();
            assert_eq!(resumed.snapshot(), direct.snapshot(), "readback {step}");
        }
    }
}
