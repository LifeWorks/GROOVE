use super::*;

const BASE: &str = "tests/fixtures/compartment/transit";

fn model(sites: &str) -> Temp {
    let tmp = Temp::new();
    for name in ["A.mol", "B.mol"] {
        let mut text = fs::read_to_string(Path::new(BASE).join(name)).unwrap();
        if sites != "x 0 0 0" {
            text = text.replace("Dr = [0,0,0]", "Dr = [0.03,0.03,0.03]");
        }
        fs::write(tmp.0.join(name), text.replace("x 0 0 0", sites)).unwrap();
    }
    fs::copy(Path::new(BASE).join("model.inp"), tmp.input()).unwrap();
    tmp
}

fn check_sides(sim: &Simulation) -> [usize; 2] {
    assert_eq!(sim.population(), 2);
    assert_eq!(sim.links().count(), 0);
    let state = sim.snapshot();
    assert!(state.starts_with("NERDSS-RS 17 "));
    std::array::from_fn(|i| {
        let fields = state
            .lines()
            .nth(i + 3)
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>();
        assert_eq!(fields[0], i.to_string());
        let kind = fields[1].parse::<usize>().unwrap();
        let r = fields[2..5]
            .iter()
            .map(|v| v.parse::<f64>().unwrap().powi(2))
            .sum::<f64>()
            .sqrt();
        assert!((kind == 0 && r >= 24.) || (kind == 1 && r <= 24.));
        kind
    })
}

#[test]
fn transit_of_points_arms_and_rods_through_both_sides() {
    for sites in [
        "x 0 0 0",
        "x 2 0 0",
        "x 2 0 0\ny -2 0 0",
        "x 0 0 0\ny 2 0 0",
    ] {
        let tmp = model(sites);
        let m = Model::load(tmp.input()).unwrap();
        let mut directions = [0; 2];
        for seed in [1, 2, 7, 17, 123, 832] {
            let mut sim =
                Simulation::with_coordinates(&m, seed, Path::new(BASE).join("initial.txt"))
                    .unwrap();
            let mut before = check_sides(&sim);
            assert_eq!(before, [0, 1]);
            for _ in 0..3 {
                sim.step().unwrap();
                let now = check_sides(&sim);
                for i in 0..2 {
                    directions[before[i]] += usize::from(before[i] != now[i]);
                }
                before = now;
            }
            let dir = tmp.0.join(format!("seed-{seed}"));
            sim.run_to_with_cpp(3, &dir).unwrap();
            let mut native = Simulation::restore(&m, dir.join("restart.rsdat")).unwrap();
            let mut imported =
                Simulation::import_cpp_with_rng(&m, dir.join("restart.dat"), dir.join("rng_state"))
                    .unwrap();
            for _ in 3..10 {
                sim.step().unwrap();
                native.step().unwrap();
                imported.step().unwrap();
                assert_eq!(sim.snapshot(), native.snapshot());
                assert_eq!(check_sides(&sim), check_sides(&imported));
                assert_eq!(
                    sim.snapshot().lines().nth(2),
                    imported.snapshot().lines().nth(2)
                );
            }
            for (s, name) in [(&mut sim, "full"), (&mut imported, "serial")] {
                s.run_to_with_cpp(10, dir.join(name)).unwrap();
            }
            for name in ["final_coords.xyz", "rng_state"] {
                assert_eq!(
                    fs::read(dir.join("full").join(name)).unwrap(),
                    fs::read(dir.join("serial").join(name)).unwrap()
                );
            }
        }
        assert!(directions.iter().all(|&n| n > 0), "{sites} {directions:?}");
    }
}

#[test]
fn transit_point_uses_template_radius_and_reads_earlier_geometric_values() {
    let tmp = model("x 0 0 0");
    let m = Model::load(tmp.input()).unwrap();
    let mut s = Simulation::new(&m, 1).unwrap();
    let out = tmp.0.join("serial");
    s.run_to_with_cpp(1, &out).unwrap();
    let saved = out.join("restart.dat");
    let tx = fs::read_to_string(&saved).unwrap();
    let marker = "#All Complexes and their components";
    let (prefix, body) = tx.split_once(marker).unwrap();
    let radius = "\n0 0 0.00010000000000000000 ";
    assert!(body.contains(radius), "{body}");
    for (value, valid) in [("0.0001", true), ("0", true), ("0.2", false)] {
        let part = body.replacen(radius, &format!("\n0 0 {value} "), 1);
        fs::write(&saved, format!("{prefix}{marker}{part}")).unwrap();
        assert_eq!(Simulation::import_cpp(&m, &saved, 1).is_ok(), valid);
    }
}

#[test]
fn transit_accepts_distinct_geometry_and_retains_the_selected_site() {
    let tmp = model("x 0 0 0\ny 2 0 0");
    let raw = fs::read_to_string(tmp.input()).unwrap();
    fs::write(tmp.input(), raw.replace("(x)", "(y)")).unwrap();
    let m = Model::load(tmp.input()).unwrap();
    let mut s = Simulation::new(&m, 1).unwrap();
    let out = tmp.0.join("serial");
    s.run_to_with_cpp(1, &out).unwrap();
    let saved = out.join("restart.dat");
    let tx = fs::read_to_string(&saved).unwrap();
    assert!(tx.contains(" 2 y y "));
    fs::write(tmp.input(), raw).unwrap();
    let other = Model::load(tmp.input()).unwrap();
    assert!(Simulation::import_cpp(&other, &saved, 1).is_err());
    let b = tmp.0.join("B.mol");
    fs::write(&b, fs::read_to_string(&b).unwrap().replace("y 2", "y 3")).unwrap();
    let changed = Model::load(tmp.input()).unwrap();
    assert!(Simulation::import_cpp(&changed, &saved, 1).is_err());
    fs::write(&b, fs::read_to_string(&b).unwrap().replace("y 3", "y 24")).unwrap();
    assert!(Model::load(tmp.input()).is_err());
}

// The original transit input with a distinct interior template is archived
// in reports/9yq. Changes in site count must also survive a numbered cut.
#[test]
fn asymmetric_passage_keeps_directed_sites_mobility_and_live_widths() {
    let tmp = model("x 0 0 0");
    let inside = tmp.0.join("B.mol");
    fs::write(
        &inside,
        fs::read_to_string(&inside)
            .unwrap()
            .replace("13,13,13", "5,5,5")
            .replace("x 0 0 0", "z 0.25 0 0\ny 0 0 0"),
    )
    .unwrap();
    fs::write(
        tmp.input(),
        fs::read_to_string(tmp.input())
            .unwrap()
            .replace("B(x)", "B(y)"),
    )
    .unwrap();
    let m = Model::load(tmp.input()).unwrap();
    let mut sim =
        Simulation::with_coordinates(&m, 123, Path::new(BASE).join("initial.txt")).unwrap();
    for step in 1..=10 {
        sim.step().unwrap();
        let kinds = check_sides(&sim);
        let interior = kinds.iter().sum::<usize>();
        assert_eq!(
            interior,
            if step == 1 || step == 9 { 2 } else { 1 },
            "step {step}"
        );
        let cut = tmp.0.join(format!("asymmetric-{step}"));
        sim.run_to_with_cpp(step, &cut).unwrap();
        let path = cut.join("restart.dat");
        let rng = cut.join("rng_state");
        let text = fs::read_to_string(&path).unwrap();
        let tx = text.lines().find(|s| s.contains(" TX1 ")).unwrap();
        assert!(tx.contains(" 2 x y ") && tx.contains(" y x "));
        assert!(text.contains(&format!("numTotalUnits = {}\n", 4 + interior)));
        let mut native = Simulation::restore(&m, cut.join("restart.rsdat")).unwrap();
        let mut paired = Simulation::import_cpp_with_rng(&m, &path, &rng).unwrap();
        let rebuilt = Model::from_cpp_restart(&path, &[] as &[&Path]).unwrap();
        let mut alone = Simulation::import_cpp_with_rng(&rebuilt, &path, &rng).unwrap();
        if step < 10 {
            let mut next = sim.clone();
            next.step().unwrap();
            for replay in [&mut native, &mut paired, &mut alone] {
                replay.step().unwrap();
                assert_eq!(check_sides(replay), check_sides(&next));
                assert_eq!(
                    replay.snapshot().lines().nth(2),
                    next.snapshot().lines().nth(2)
                );
            }
            assert_eq!(native.snapshot(), next.snapshot());
            assert_eq!(paired.snapshot(), next.snapshot());
        }
        if step == 1 {
            for wrong in [
                text.replace(" 2 x y ", " 2 x z "),
                text.replace(" y x ", " z x "),
                text.replace("numTotalUnits = 6", "numTotalUnits = 5"),
            ] {
                assert_ne!(text, wrong);
                fs::write(&path, wrong).unwrap();
                assert!(Simulation::import_cpp_with_rng(&m, &path, &rng).is_err());
            }
        }
    }
}

#[test]
fn transmission_rates_change_without_moving_the_existing_population() {
    for sites in ["x 0 0 0", "x 2 0 0\ny -2 0 0"] {
        let tmp = model(sites);
        let edit = |file: &str, k: &str| {
            let p = tmp.0.join(file);
            fs::write(&p, format!("start reactions\n    A(x) + compartment() <-> B(x) + compartment()\n    onRate3Dka = {k}\n    offRatekb = {k}\nend reactions\n")).unwrap();
            p
        };
        let close = edit("close", "0");
        let open = edit("open", "1e7");
        let initial = Model::load(tmp.input()).unwrap();
        let stopped = Model::load_with_add(tmp.input(), &close).unwrap();
        let active = Model::load_with_additions(tmp.input(), &[&close, &open]).unwrap();
        let mut changed = false;
        for seed in [1, 17, 123, 832] {
            let first = tmp.0.join(format!("parent-{seed}"));
            let middle = tmp.0.join(format!("stop-{seed}"));
            let mut full =
                Simulation::with_coordinates(&initial, seed, Path::new(BASE).join("initial.txt"))
                    .unwrap();
            full.run_to_with_cpp(1, &first).unwrap();
            let mut off = Simulation::restore(&stopped, first.join("restart.rsdat")).unwrap();
            let fixed = check_sides(&off);
            assert_eq!(fixed, check_sides(&full));
            off.run_to_with_cpp(1, &middle).unwrap();
            let text = fs::read_to_string(middle.join("restart.dat")).unwrap();
            let tx = text.split_once(" TX1 ").unwrap().1.lines().next().unwrap();
            assert_eq!(tx.split_whitespace().count(), 9);
            assert!(text
                .lines()
                .any(|line| line.starts_with("rMaxLimit = ") && line.contains(" BR1 ")));
            let mut direct = Simulation::restore(&active, first.join("restart.rsdat")).unwrap();
            let mut staged = Simulation::restore(&active, middle.join("restart.rsdat")).unwrap();
            let mut serial = Simulation::import_cpp_with_rng(
                &active,
                middle.join("restart.dat"),
                middle.join("rng_state"),
            )
            .unwrap();
            for _ in 1..10 {
                full.step().unwrap();
                off.step().unwrap();
                direct.step().unwrap();
                staged.step().unwrap();
                serial.step().unwrap();
                assert_eq!(check_sides(&off), fixed);
                changed |= check_sides(&full) != fixed;
                assert_eq!(check_sides(&direct), check_sides(&serial));
                assert!(direct.snapshot() == staged.snapshot());
                assert!(full
                    .snapshot()
                    .split_whitespace()
                    .skip(4)
                    .eq(direct.snapshot().split_whitespace().skip(4)));
                assert_eq!(
                    direct.snapshot().lines().nth(2),
                    serial.snapshot().lines().nth(2)
                );
            }
        }
        assert!(changed);
        let rates = fs::read_to_string(&open).unwrap();
        for wrong in [
            rates.replace("(x)", "(y)"),
            rates
                .replace("onRate3Dka", "onRate3DMacro")
                .replace("offRatekb", "offRateMacro"),
            rates.replace("end reactions", "    sigma = 2\nend reactions"),
        ] {
            fs::write(&open, wrong).unwrap();
            assert!(Model::load_with_add(tmp.input(), &open).is_err());
        }
    }
}

#[test]
fn a_pending_compartment_contact_keeps_the_pre_edit_rates() {
    let tmp = line_edit_case(
        "tests/fixtures/compartment",
        "pair1_held",
        "../sample_inputs/compartment/clath_compartment.inp",
        &["clat.mol", "clatComp.mol"],
    );
    let inside = fs::read_to_string(tmp.0.join("clatComp.mol")).unwrap();
    fs::write(tmp.0.join("inr.mol"), inside.replace("clatComp", "inr")).unwrap();
    let text = fs::read_to_string(tmp.input())
        .unwrap()
        .replace("10000000", "1");
    fs::write(tmp.input(), &text).unwrap();
    let mut rows = String::from("start reactions\n");
    for line in text
        .lines()
        .map(str::trim)
        .filter(|s| s.contains("<->") && s.starts_with("inr(cd"))
    {
        rows.push_str(&format!(
            "    {line}\n    onRate3Dka = 1e7\n    offRatekb = 0\n"
        ));
    }
    rows.push_str("end reactions\n");
    let path = tmp.0.join("fast");
    fs::write(&path, rows).unwrap();
    let initial = Model::load(tmp.input()).unwrap();
    let fast = Model::load_with_add(tmp.input(), path).unwrap();
    let before = tmp.0.join("before");
    let now = tmp.0.join("now");
    let mut start = Simulation::with_coordinates(&initial, 123, tmp.0.join("coords")).unwrap();
    start.run_to_with_cpp(1, &before).unwrap();
    assert_eq!(start.links().count(), 0);
    let mut direct = Simulation::restore(&fast, before.join("restart.rsdat")).unwrap();
    assert!(direct.snapshot().starts_with("NERDSS-RS 46 "));
    direct.run_to_with_cpp(1, &now).unwrap();
    let mut native = Simulation::restore(&fast, now.join("restart.rsdat")).unwrap();
    let mut serial =
        Simulation::import_cpp_with_rng(&fast, now.join("restart.dat"), now.join("rng_state"))
            .unwrap();
    for _ in 1..10 {
        direct.step().unwrap();
        native.step().unwrap();
        serial.step().unwrap();
        assert!(native.snapshot().starts_with("NERDSS-RS 17 "));
        assert!(native.snapshot() == direct.snapshot());
        assert!(native.links().eq(serial.links()));
        assert_eq!(
            native.snapshot().lines().nth(2),
            serial.snapshot().lines().nth(2)
        );
    }
}

#[test]
fn consecutive_compartment_releases_keep_the_serial_separation() {
    let tmp = line_edit_case(
        "tests/fixtures/compartment",
        "pair2_held",
        "../sample_inputs/compartment/clath_compartment.inp",
        &["clat.mol", "clatComp.mol"],
    );
    let inside = fs::read_to_string(tmp.0.join("clatComp.mol")).unwrap();
    fs::write(tmp.0.join("inr.mol"), inside.replace("clatComp", "inr")).unwrap();
    let text = fs::read_to_string(tmp.input())
        .unwrap()
        .replace("10000000", "1");
    fs::write(tmp.input(), &text).unwrap();
    let rates = |name: &str, transfer: u32, on: u32, off: u32| {
        let path = tmp.0.join(name);
        let mut rows = String::from("start reactions\n");
        for line in text.lines().map(str::trim).filter(|s| s.contains("<->")) {
            let (a, b) = if line.starts_with("clat(cd1) + compartment()") {
                (transfer, transfer)
            } else if line.starts_with("inr(cd") {
                (on, off)
            } else {
                continue;
            };
            rows.push_str(&format!(
                "    {line}\n    onRate3Dka = {a}\n    offRatekb = {b}\n"
            ));
        }
        fs::write(&path, rows + "end reactions\n").unwrap();
        path
    };
    let slow = rates("slow", 0, 100, 0);
    let fast = rates("fast", 10_000_000, 10_000_000, 1_000_000_000);
    let m = Model::load(tmp.input()).unwrap();
    let mid = Model::load_with_add(tmp.input(), &slow).unwrap();
    let last = Model::load_with_additions(tmp.input(), &[slow, fast]).unwrap();
    let mut s = Simulation::with_coordinates(&m, 17, tmp.0.join("coords")).unwrap();
    let one = tmp.0.join("one");
    let two = tmp.0.join("two");
    s.run_to_with_cpp(1, &one).unwrap();
    let mut s = Simulation::restore(&mid, one.join("restart.rsdat")).unwrap();
    s.run_to_with_cpp(1, &two).unwrap();
    let mut s = Simulation::restore(&last, two.join("restart.rsdat")).unwrap();
    let center = |s: &Simulation| {
        s.snapshot()
            .lines()
            .nth(3)
            .unwrap()
            .split_whitespace()
            .nth(2)
            .unwrap()
            .parse::<f64>()
            .unwrap()
    };
    for _ in 0..4 {
        s.step().unwrap();
        assert_eq!(s.links().count(), 1);
        let x = center(&s);
        s.step().unwrap();
        assert_eq!(s.links().count(), 0);
        assert_eq!(center(&s), x - 1e-9);
    }
    s.step().unwrap();
    let snapshot = s.snapshot();
    let fields = snapshot
        .lines()
        .nth(4)
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>();
    let x = fields[2].parse::<f64>().unwrap() + fields[11].parse::<f64>().unwrap();
    // C++ return from the second edit, seed 17, step 10 (#237).
    assert_eq!(format!("{x:.6}"), "1.327070");
}

const PARTNERS: &str = "tests/fixtures/compartment/partners";

fn partner_kinds(s: &Simulation<'_>) -> [usize; 6] {
    let state = s.snapshot();
    assert_eq!(s.population(), 6);
    assert!(state.starts_with("NERDSS-RS 17 "));
    // The input lists two residents and two independent transfer pairs
    // in the order I, B, C, O, D, A. The two interior labels are not adjacent.
    let allowed = [[0, 0], [1, 5], [2, 4], [3, 3], [2, 4], [1, 5]];
    std::array::from_fn(|i| {
        let row = state.lines().nth(i + 3).unwrap();
        let fields: Vec<_> = row.split_whitespace().collect();
        assert_eq!(fields[0], i.to_string());
        let kind = fields[1].parse().unwrap();
        let r = fields[2..5]
            .iter()
            .map(|v| v.parse::<f64>().unwrap().powi(2))
            .sum::<f64>()
            .sqrt();
        assert!(allowed[i].contains(&kind), "slot {i} has kind {kind}");
        if [0, 1, 4].contains(&kind) {
            assert!(r <= 24.);
        } else {
            assert!(r >= 24.);
        }
        kind
    })
}

#[test]
fn different_passages_and_residents_keep_their_identity_across_rate_edits() {
    let path = Path::new(PARTNERS);
    let source = path.join("model.inp");
    let initial = Model::load(&source).unwrap();
    let paused = Model::load_with_add(&source, path.join("stop.add")).unwrap();
    let resumed =
        Model::load_with_additions(&source, &[path.join("stop.add"), path.join("open.add")])
            .unwrap();
    let mut crossed = [false; 6];
    for seed in [1, 2, 7, 17, 123, 832] {
        let tmp = Temp::new();
        let mut parent =
            Simulation::with_coordinates(&initial, seed, path.join("cross.txt")).unwrap();
        let start = partner_kinds(&parent);
        assert_eq!(start, [0, 1, 2, 3, 4, 5]);
        parent.run_to(1, tmp.0.join("one")).unwrap();
        let cut = tmp.0.join("one/restart.rsdat");
        let mut off = Simulation::restore(&paused, &cut).unwrap();
        let frozen = partner_kinds(&parent);
        assert_eq!(partner_kinds(&off), frozen);
        off.run_to(1, tmp.0.join("stop")).unwrap();
        let mut direct = Simulation::restore(&resumed, &cut).unwrap();
        let mut split = Simulation::restore(&resumed, tmp.0.join("stop/restart.rsdat")).unwrap();
        for i in 0..6 {
            crossed[i] |= start[i] != frozen[i];
        }
        for _ in 1..10 {
            parent.step().unwrap();
            direct.step().unwrap();
            split.step().unwrap();
            off.step().unwrap();
            assert_eq!(partner_kinds(&off), frozen);
            let now = partner_kinds(&parent);
            for i in 0..6 {
                crossed[i] |= now[i] != start[i];
            }
            assert_eq!(now, partner_kinds(&direct));
            assert!(direct.snapshot() == split.snapshot());
            assert!(parent
                .snapshot()
                .split_whitespace()
                .skip(4)
                .eq(split.snapshot().split_whitespace().skip(4)));
        }
    }
    assert_eq!(crossed, [false, true, true, false, true, true]);
}

#[test]
fn resident_partners_bind_and_release_on_each_side_of_the_wall() {
    let path = Path::new(PARTNERS);
    let source = path.join("model.inp");
    let initial = Model::load(&source).unwrap();
    let release = Model::load_with_add(&source, path.join("release.add")).unwrap();
    let mut both = 0;
    for seed in [1, 2, 7, 17, 123, 832] {
        let tmp = Temp::new();
        let mut parent =
            Simulation::with_coordinates(&initial, seed, path.join("close.txt")).unwrap();
        parent.run_to(1, tmp.0.join("one")).unwrap();
        let cut = tmp.0.join("one/restart.rsdat");
        let mut same = Simulation::restore(&initial, &cut).unwrap();
        let mut edited = Simulation::restore(&release, &cut).unwrap();
        assert!(parent.snapshot() == same.snapshot());
        let count = parent.links().count();
        assert_eq!(edited.links().count(), count);
        both += usize::from(count == 2);
        let at_cut = partner_kinds(&parent);
        for _ in 1..10 {
            parent.step().unwrap();
            same.step().unwrap();
            edited.step().unwrap();
            let now = partner_kinds(&parent);
            partner_kinds(&edited);
            assert_eq!(edited.links().count(), 0);
            assert!(parent.snapshot() == same.snapshot());
            if count == 2 {
                assert_eq!(same.links().count(), 2);
                assert_eq!([now[1], now[5]], [at_cut[1], at_cut[5]]);
            }
        }
    }
    assert!(both > 0);
}

#[test]
fn transfer_pairs_are_disjoint_and_resident_bonds_cannot_cross_the_wall() {
    let path = Path::new(PARTNERS);
    let tmp = Temp::new();
    for name in ["A", "B", "C", "D", "I", "O"] {
        let file = format!("{name}.mol");
        fs::copy(path.join(&file), tmp.0.join(&file)).unwrap();
    }
    let src = fs::read_to_string(path.join("model.inp")).unwrap();
    for (model, error) in [
        (src.replace("I(x", "O(x"), "same side"),
        (
            src.replace(
                "C(q) + compartment() <-> D(q)",
                "A(x) + compartment() <-> I(x)",
            ),
            "ambiguous",
        ),
        (
            src.replace(
                "C(q) + compartment() <-> D(q)",
                "A(y) + compartment() <-> B(y)",
            ),
            "ambiguous",
        ),
        (src.replace("D(q)", "D(missing)"), "unknown site"),
        (
            src.replace("B(x) + compartment()", "O(x) + compartment()"),
            "exterior to interior",
        ),
    ] {
        fs::write(tmp.input(), model).unwrap();
        let reason = Model::load(tmp.input()).unwrap_err();
        assert!(reason.contains(error), "{reason}");
    }
    fs::write(tmp.input(), src.replace("D(q)", "D(z)")).unwrap();
    Model::load(tmp.input()).unwrap();
    fs::write(tmp.input(), src).unwrap();
    for flags in ["", "outsideCompartment = true\ninsideCompartment = true"] {
        let mol = fs::read_to_string(path.join("O.mol")).unwrap();
        fs::write(
            tmp.0.join("O.mol"),
            mol.replace("outsideCompartment = true", flags),
        )
        .unwrap();
        assert!(Model::load(tmp.input())
            .unwrap_err()
            .contains("exactly one compartment side"));
    }
}

#[test]
fn serial_order_retains_two_directed_records_per_passage_and_excludes_residents() {
    let path = Path::new(PARTNERS);
    let source = path.join("model.inp");
    let initial = Model::load(&source).unwrap();
    let edited = Model::load_with_additions(
        &source,
        &[
            path.join("stop.add"),
            path.join("open.add"),
            path.join("release.add"),
        ],
    )
    .unwrap();
    for setup in ["cross.txt", "close.txt"] {
        for seed in [1, 17, 123, 832] {
            let tmp = Temp::new();
            let mut parent =
                Simulation::with_coordinates(&initial, seed, path.join(setup)).unwrap();
            let dir = tmp.0.join("one");
            parent.run_to_with_cpp(1, &dir).unwrap();
            let archive = dir.join("restart.dat");
            let rng = dir.join("rng_state");
            let text = fs::read_to_string(&archive).unwrap();
            let tx = text.split_once(" TX1 ").unwrap().1.lines().next().unwrap();
            let fields: Vec<_> = tx.split_whitespace().collect();
            assert_eq!(fields.len(), 15);
            assert_eq!(fields[2], "4");
            for (i, field) in fields[3..].as_chunks::<3>().0.iter().enumerate() {
                let (name, radius) = if i < 2 { ("x", 1.) } else { ("q", 0.7) };
                assert_eq!(field[..2], [name; 2]);
                assert_eq!(field[2].parse::<f64>().unwrap(), radius);
            }
            // I and O have a side without a transfer index. A and B take
            // the first two directed reactions despite appearing last and second.
            let flags = [
                "0 1 0 -1", "0 1 1 1", "1 0 1 2", "1 0 0 -1", "0 1 1 3", "1 0 1 0",
            ];
            for (i, name) in "IBCODA".chars().enumerate() {
                let key = format!("\n{i} {name}\n");
                let template = text.split_once(&key).unwrap().1;
                assert!(
                    template.lines().nth(1).unwrap().ends_with(flags[i]),
                    "{name}"
                );
            }
            let invalid = tmp.0.join("changed");
            for bad in [
                tx.replace(" q q ", " x x "),
                tx.replacen(" 4 ", " 2 ", 1),
                format!("{tx} q q 1"),
                fields[..12].join(" "),
            ] {
                fs::write(&invalid, text.replace(tx, &bad)).unwrap();
                assert!(Simulation::import_cpp_with_rng(&initial, &invalid, &rng).is_err());
            }
            let wrong = text.replace(&format!(" TX1 {tx}"), "");
            fs::write(&invalid, wrong).unwrap();
            assert!(Simulation::import_cpp_with_rng(&initial, &invalid, &rng).is_err());
            for target in [&initial, &edited] {
                let mut native = Simulation::restore(target, dir.join("restart.rsdat")).unwrap();
                let mut serial = Simulation::import_cpp_with_rng(target, &archive, &rng).unwrap();
                for _ in 1..10 {
                    assert_eq!(partner_kinds(&native), partner_kinds(&serial));
                    assert_eq!(
                        native.links().collect::<Vec<_>>(),
                        serial.links().collect::<Vec<_>>()
                    );
                    native.step().unwrap();
                    serial.step().unwrap();
                }
                assert_eq!(partner_kinds(&native), partner_kinds(&serial));
                assert_eq!(
                    native.snapshot().lines().nth(2),
                    serial.snapshot().lines().nth(2)
                );
            }
        }
    }
}

#[test]
fn add_two_residents_and_a_third_passage_at_the_same_compartment_cut() {
    let path = Path::new(PARTNERS);
    let source = path.join("model.inp");
    let input = Model::load(&source).unwrap();
    let edits = [
        "stop.add",
        "residents.add",
        "passage.add",
        "third_stop.add",
        "open.add",
    ]
    .map(|name| path.join(name));
    let intermediate = Model::load_with_additions(&source, &edits[..2]).unwrap();
    let changed = Model::load_with_additions(&source, &edits).unwrap();
    for seed in [1, 123] {
        let tmp = Temp::new();
        let mut parent =
            Simulation::with_coordinates(&input, seed, path.join("close.txt")).unwrap();
        parent.run_to_with_cpp(1, tmp.0.join("prior")).unwrap();
        let cut = tmp.0.join("prior/restart.rsdat");
        let mut first = Simulation::restore(&intermediate, &cut).unwrap();
        assert_eq!(first.population(), 8);
        first.run_to_with_cpp(1, tmp.0.join("partial")).unwrap();
        let mut direct = Simulation::restore(&changed, &cut).unwrap();
        let mut split = Simulation::restore(&changed, tmp.0.join("partial/restart.rsdat")).unwrap();
        assert_eq!(direct.population(), 10);
        assert_eq!(direct.links().count(), parent.links().count());
        assert!(direct.typed_centers().take(6).eq(parent.typed_centers()));
        let mut serial = Simulation::import_cpp_with_rng(
            &changed,
            tmp.0.join("partial/restart.dat"),
            tmp.0.join("partial/rng_state"),
        )
        .unwrap();
        for step in 1..=10 {
            assert!(direct.snapshot() == split.snapshot(), "step {step}");
            assert_eq!(direct.links().count(), serial.links().count());
            for (id, kind, center) in direct.typed_centers().skip(6) {
                assert_eq!(kind, [6, 7, 8, 8][id.0 as usize - 6]);
                let r = center.into_iter().map(|x| x * x).sum::<f64>().sqrt();
                assert_eq!(r < 24., kind != 7);
            }
            if step < 10 {
                direct.step().unwrap();
                split.step().unwrap();
                serial.step().unwrap();
            }
        }
        direct.run_to_with_cpp(10, tmp.0.join("last")).unwrap();
        let again = Simulation::import_cpp_with_rng(
            &changed,
            tmp.0.join("last/restart.dat"),
            tmp.0.join("last/rng_state"),
        )
        .unwrap();
        assert_eq!(again.population(), 10);
        assert!(again
            .typed_centers()
            .map(|(_, k, _)| k)
            .eq(direct.typed_centers().map(|(_, k, _)| k)));
    }
}

#[test]
fn compartment_additions_retain_side_and_transfer_constraints() {
    let path = Path::new(PARTNERS);
    let source = path.join("model.inp");
    let tmp = Temp::new();
    for name in ["E.mol", "F.mol", "T.mol", "J.mol"] {
        fs::copy(path.join(name), tmp.0.join(name)).unwrap();
    }
    let residents = fs::read_to_string(path.join("residents.add")).unwrap();
    let passage = fs::read_to_string(path.join("passage.add")).unwrap();
    fs::write(tmp.input(), passage.replace("F(x)", "F(y)")).unwrap();
    Model::load_with_add(&source, tmp.input()).unwrap();
    for (raw, reason) in [
        (residents.replace("C(z", "D(z"), "same side"),
        (passage.replace("E(x)", "F(x)"), "exterior to interior"),
        (passage.replace("F(x)", "F(missing)"), "unknown site"),
    ] {
        fs::write(tmp.input(), raw).unwrap();
        let error = Model::load_with_add(&source, tmp.input()).unwrap_err();
        assert!(error.contains(reason), "{error}");
    }
    let template = fs::read_to_string(path.join("J.mol")).unwrap();
    fs::write(
        tmp.0.join("J.mol"),
        template.replace("insideCompartment = true", ""),
    )
    .unwrap();
    fs::write(tmp.input(), residents).unwrap();
    assert!(Model::load_with_add(&source, tmp.input())
        .unwrap_err()
        .contains("exactly one compartment side"));
}

#[test]
fn residents_gain_a_passage_with_or_without_a_new_template() {
    let path = Path::new(PARTNERS);
    let source = path.join("model.inp");
    let base = Model::load(&source).unwrap();
    let tmp = Temp::new();
    for (old, new) in [("I", "Z"), ("O", "Y")] {
        let mol = fs::read_to_string(path.join(format!("{old}.mol"))).unwrap();
        fs::write(
            tmp.0.join(format!("{new}.mol")),
            mol.replace(&format!("Name = {old}"), &format!("Name = {new}")),
        )
        .unwrap();
    }
    for (types, from, to, expected) in [
        ("", "O", "I", [3, 0]),
        ("Z", "O", "Z", [0, 6]),
        ("Y", "Y", "I", [6, 3]),
    ] {
        let add = tmp.0.join("new.add");
        let off = tmp.0.join("off.add");
        let on = tmp.0.join("on.add");
        let header = if types.is_empty() {
            String::new()
        } else {
            format!("start molecules\n{types} : 0\nend molecules\n")
        };
        let expr = format!("{from}(x) + compartment() <-> {to}(x) + compartment()");
        let row = |rate: &str, sigma: &str| {
            format!(
            "start reactions\n{expr}\nonRate3Dka = {rate}\noffRatekb = {rate}\n{sigma}end reactions\n"
        )
        };
        fs::write(&add, header + &row("1e7", "sigma = 0.8\n")).unwrap();
        fs::write(&off, row("0", "")).unwrap();
        fs::write(&on, row("1e7", "")).unwrap();
        let linked = Model::load_with_add(&source, &add).unwrap();
        let stopped = Model::load_with_additions(&source, &[&add, &off]).unwrap();
        let resumed = Model::load_with_additions(&source, &[&add, &off, &on]).unwrap();
        let mut crossed = [false; 2];
        for seed in [1, 2, 7, 17, 19, 123, 832] {
            let work = Temp::new();
            let mut parent =
                Simulation::with_coordinates(&base, seed, path.join("cross.txt")).unwrap();
            parent.run_to_with_cpp(1, work.0.join("base")).unwrap();
            let mut first =
                Simulation::restore(&linked, work.0.join("base/restart.rsdat")).unwrap();
            assert!(first.typed_centers().eq(parent.typed_centers()));
            first.run_to_with_cpp(1, work.0.join("added")).unwrap();
            let serial = fs::read_to_string(work.0.join("added/restart.dat")).unwrap();
            let records = serial
                .split_once(" TX1 ")
                .unwrap()
                .1
                .lines()
                .next()
                .unwrap();
            assert_eq!(records.split_whitespace().nth(2), Some("6"));
            let mut paused = Simulation::import_cpp_with_rng(
                &stopped,
                work.0.join("added/restart.dat"),
                work.0.join("added/rng_state"),
            )
            .unwrap();
            paused.run_to_with_cpp(2, work.0.join("paused")).unwrap();
            let kinds = |s: &Simulation| {
                s.typed_centers()
                    .map(|(_, kind, _)| kind)
                    .collect::<Vec<_>>()
            };
            let k = kinds(&paused);
            assert_eq!([k[0], k[3]], [0, 3]);
            let mut direct =
                Simulation::restore(&resumed, work.0.join("paused/restart.rsdat")).unwrap();
            let mut text = Simulation::import_cpp_with_rng(
                &resumed,
                work.0.join("paused/restart.dat"),
                work.0.join("paused/rng_state"),
            )
            .unwrap();
            for _ in 3..=10 {
                direct.step().unwrap();
                text.step().unwrap();
                let k = kinds(&direct);
                assert_eq!(k, kinds(&text));
                assert_eq!(k.len(), 6);
                for (i, id) in [0, 3].into_iter().enumerate() {
                    assert!(k[id] == id || k[id] == expected[i]);
                    crossed[i] |= k[id] != id;
                }
            }
        }
        assert_eq!(crossed, [expected[0] != 0, expected[1] != 3]);
        // A type cannot acquire a second partner or change sides by itself.
        assert!(Model::load_with_additions(&source, &[&add, &add]).is_err());
    }
}

#[test]
fn a_new_resident_passage_does_not_move_a_bound_parent() {
    let path = Path::new(PARTNERS);
    let source = path.join("model.inp");
    let base = Model::load(&source).unwrap();
    let tmp = Temp::new();
    fs::write(tmp.input(), "start reactions\nO(x)+compartment()<->I(x)+compartment()\nonRate3Dka=1e7\noffRatekb=1e7\nsigma=1\nend reactions\n").unwrap();
    let linked = Model::load_with_add(&source, tmp.input()).unwrap();
    let mut seen = 0;
    for seed in [1, 2, 7, 123] {
        let work = Temp::new();
        let mut parent = Simulation::with_coordinates(&base, seed, path.join("close.txt")).unwrap();
        parent.run_to_with_cpp(1, work.0.join("parent")).unwrap();
        let bonds = parent.links().count();
        seen += bonds;
        let mut fresh = Simulation::restore(&linked, work.0.join("parent/restart.rsdat")).unwrap();
        let mut serial = Simulation::import_cpp_with_rng(
            &linked,
            work.0.join("parent/restart.dat"),
            work.0.join("parent/rng_state"),
        )
        .unwrap();
        assert!(fresh.typed_centers().eq(parent.typed_centers()));
        assert_eq!(fresh.links().count(), bonds);
        for _ in 2..=10 {
            fresh.step().unwrap();
            serial.step().unwrap();
            assert!(fresh.links().count() >= bonds);
            assert_eq!(fresh.links().count(), serial.links().count());
        }
    }
    assert!(seen > 0);
}

fn resident_binding_rows() -> String {
    let path = Path::new(PARTNERS).join("residents.add");
    let text = fs::read_to_string(path).unwrap();
    let (_, rows) = text.split_once("start reactions\n").unwrap();
    format!("start reactions\n{rows}")
        .replace("T(x", "O(x")
        .replace("J(x", "I(x")
        .replace("= CT", "= CO")
        .replace("= DJ", "= DI")
}

#[test]
fn added_resident_bonds_keep_existing_links_and_serial_channels() {
    let path = Path::new(PARTNERS);
    let source = path.join("model.inp");
    let base = Model::load(&source).unwrap();
    let tmp = Temp::new();
    let add = tmp.0.join("binding.add");
    let passage =
        "O(x)+compartment()<->I(x)+compartment()\nonRate3Dka=1e7\noffRatekb=1e7\nsigma=0.8\n";
    for row in [
        resident_binding_rows(),
        resident_binding_rows().replace("end reactions", &format!("{passage}end reactions")),
    ] {
        fs::write(&add, &row).unwrap();
        let model = Model::load_with_add(&source, &add).unwrap();
        for seed in [1, 123] {
            let work = Temp::new();
            let mut parent =
                Simulation::with_coordinates(&base, seed, path.join("close.txt")).unwrap();
            parent.run_to_with_cpp(1, work.0.join("base")).unwrap();
            assert_eq!(parent.links().count(), 2);
            let mut fresh = Simulation::restore(&model, work.0.join("base/restart.rsdat")).unwrap();
            assert!(fresh.typed_centers().eq(parent.typed_centers()));
            assert!(fresh.links().eq(parent.links()));
            fresh.run_to_with_cpp(1, work.0.join("edit")).unwrap();
            let mut native =
                Simulation::restore(&model, work.0.join("edit/restart.rsdat")).unwrap();
            let mut text = Simulation::import_cpp_with_rng(
                &model,
                work.0.join("edit/restart.dat"),
                work.0.join("edit/rng_state"),
            )
            .unwrap();
            for _ in 2..=5 {
                fresh.step().unwrap();
                native.step().unwrap();
                text.step().unwrap();
                assert!(fresh.snapshot() == native.snapshot());
                assert!(fresh.links().eq(text.links()));
                assert_eq!(fresh.links().count(), 2);
            }
        }
        assert!(Model::load_with_additions(&source, &[&add, &add]).is_err());
    }
    fs::write(&add, resident_binding_rows().replace("C(z", "D(z")).unwrap();
    assert!(Model::load_with_add(&source, &add)
        .unwrap_err()
        .contains("same side"));
}

#[test]
fn adding_a_binding_at_the_initial_cut_enables_it_on_the_next_step() {
    let path = Path::new(PARTNERS);
    let tmp = Temp::new();
    for name in ["I", "B", "C", "O", "D", "A"] {
        let file = format!("{name}.mol");
        fs::copy(path.join(&file), tmp.0.join(&file)).unwrap();
    }
    let text = fs::read_to_string(path.join("model.inp")).unwrap();
    let start = text.find("    B(y)").unwrap();
    let end = text.find("    A(x)").unwrap();
    let add = tmp.0.join("bi.add");
    fs::write(tmp.input(), format!("{}{}", &text[..start], &text[end..])).unwrap();
    fs::write(
        &add,
        format!("start reactions\n{}end reactions\n", &text[start..end]),
    )
    .unwrap();
    let original = Model::load(tmp.input()).unwrap();
    let added = Model::load_with_add(tmp.input(), &add).unwrap();
    let disabled = tmp.0.join("off.add");
    fs::write(
        &disabled,
        "start reactions\nB(y)+I(x)<->B(y!1).I(x!1)\nonRate3Dka=0\noffRatekb=0\nend reactions\n",
    )
    .unwrap();
    let stopped = Model::load_with_additions(tmp.input(), &[&add, &disabled]).unwrap();
    for seed in [1, 123] {
        let work = Temp::new();
        let mut parent =
            Simulation::with_coordinates(&original, seed, path.join("close.txt")).unwrap();
        parent.run_to_with_cpp(0, work.0.join("initial")).unwrap();
        let saved = work.0.join("initial/restart.rsdat");
        for (model, expected) in [(&original, 1), (&added, 2), (&stopped, 1)] {
            let mut next = Simulation::restore(model, &saved).unwrap();
            assert_eq!(next.links().count(), 0);
            next.step().unwrap();
            assert_eq!(next.links().count(), expected);
        }
    }
}

#[test]
fn passage_matches_the_active_site_and_installs_the_destination_state() {
    let tmp = model("x 0 0 0");
    for (name, states) in [("A", "U~P"), ("B", "U~Q~P")] {
        let file = tmp.0.join(format!("{name}.mol"));
        fs::write(
            &file,
            format!(
                "{}\nstate = x~{states}\n",
                fs::read_to_string(&file).unwrap()
            ),
        )
        .unwrap();
    }
    let input = fs::read_to_string(tmp.input())
        .unwrap()
        .replace("A(x)", "A(x~P)")
        .replace("B(x)", "B(x~P)");
    for (initial, first, second) in [("P", [1, 1], [0, 1]), ("U", [0, 1], [0, 1])] {
        let declared = input.replace(" : 1\n", &format!(" : 1(x~{initial})\n"));
        fs::write(tmp.input(), declared).unwrap();
        let m = Model::load(tmp.input()).unwrap();
        let mut sim =
            Simulation::with_coordinates(&m, 123, Path::new(BASE).join("initial.txt")).unwrap();
        let dir = tmp.0.join(initial);
        sim.run_to_with_cpp(1, &dir).unwrap();
        assert_eq!(check_sides(&sim), first);
        let saved = dir.join("restart.dat");
        let text = fs::read_to_string(&saved).unwrap();
        assert_eq!(text.matches("\nP 0\n").count(), 4);
        let sites = text.split_once("#All Molecules and coordinates").unwrap().1;
        if initial == "P" {
            // Same name, distinct template-local indices. Both are B in P.
            assert_eq!(sites.matches("\n4 0 1 2 P 0\n").count(), 2);
        } else {
            assert!(sites.contains("\n0 0 0 0 U 0\n"));
            assert!(sites.contains("\n2 0 1 0 U 0\n"));
        }
        let mut native = Simulation::restore(&m, dir.join("restart.rsdat")).unwrap();
        let rebuilt = Model::from_cpp_restart(&saved, &[] as &[&Path]).unwrap();
        let mut imported =
            Simulation::import_cpp_with_rng(&rebuilt, &saved, dir.join("rng_state")).unwrap();
        for step in 2..=10 {
            sim.step().unwrap();
            native.step().unwrap();
            imported.step().unwrap();
            let kinds = check_sides(&sim);
            if step == 2 || initial == "U" {
                assert_eq!(kinds, second);
            }
            assert_eq!(native.snapshot(), sim.snapshot());
            assert_eq!(check_sides(&imported), kinds);
            assert_eq!(
                sim.snapshot().lines().nth(2),
                imported.snapshot().lines().nth(2)
            );
        }
        for (s, path) in [(&mut sim, "full"), (&mut imported, "archive")] {
            s.run_to_with_cpp(10, dir.join(path)).unwrap();
        }
        for name in ["copy_numbers_time.dat", "final_coords.xyz", "rng_state"] {
            assert_eq!(
                fs::read(dir.join("full").join(name)).unwrap(),
                fs::read(dir.join("archive").join(name)).unwrap()
            );
        }
    }
}

#[test]
fn compartment_sources_and_losses_continue_across_passages() {
    let tmp = model("x 0 0 0");
    let base = fs::read_to_string(tmp.input()).unwrap();
    let rates = "NULL -> A(x)\n rate = 20\nNULL -> B(x)\n rate = 290\nB(x) -> NULL\n rate = 2e6\n";
    let target = "NULL -> A(x)\n rate = -1\nB(x) -> NULL\n rate = -1\n";
    let source = |mode: &str| base.replace("end reactions", &format!("{mode}end reactions"));
    for (name, declarations) in [("rates", rates), ("target", target)] {
        fs::write(tmp.input(), source(declarations)).unwrap();
        let m = Model::load(tmp.input()).unwrap();
        let mut sim =
            Simulation::with_coordinates(&m, 123, Path::new(BASE).join("initial.txt")).unwrap();
        let dir = tmp.0.join(name);
        fs::create_dir(&dir).unwrap();
        let mut grew = false;
        let mut switched = false;
        for step in 1..=10 {
            sim.step().unwrap();
            let snap = sim.snapshot();
            let mut counts = [0, 0];
            for line in snap.lines().skip(3).take(sim.population()) {
                let row: Vec<_> = line.split_whitespace().collect();
                let kind = row[1].parse::<usize>().unwrap();
                let r2: f64 = row[2..5]
                    .iter()
                    .map(|x| x.parse::<f64>().unwrap().powi(2))
                    .sum();
                assert!(if kind == 0 {
                    r2 >= 24. * 24.
                } else {
                    r2 <= 24. * 24.
                });
                counts[kind] += 1;
                switched |= (row[0..2] == ["0", "1"]) || (row[0..2] == ["1", "0"]);
            }
            assert_eq!(counts.iter().sum::<usize>(), sim.population());
            grew |= sim.population() > 2;
            if name == "target" && step == 1 {
                // No deficit or excess exists before the first passage.
                assert_eq!(sim.population(), 2);
            }
            let cut = dir.join(step.to_string());
            sim.run_to_with_cpp(step, &cut).unwrap();
            let mut native = Simulation::restore(&m, cut.join("restart.rsdat")).unwrap();
            let mut paired =
                Simulation::import_cpp_with_rng(&m, cut.join("restart.dat"), cut.join("rng_state"))
                    .unwrap();
            let rebuilt =
                Model::from_cpp_restart(cut.join("restart.dat"), &[] as &[&Path]).unwrap();
            let mut alone = Simulation::import_cpp_with_rng(
                &rebuilt,
                cut.join("restart.dat"),
                cut.join("rng_state"),
            )
            .unwrap();
            assert_eq!(native.snapshot(), sim.snapshot());
            if step < 10 {
                let mut next = sim.clone();
                next.step().unwrap();
                native.step().unwrap();
                paired.step().unwrap();
                alone.step().unwrap();
                // The reconstructed model has its own source fingerprint.
                // Compare the version and every field of the simulation.
                let full = next.snapshot();
                let replay = alone.snapshot();
                let payload = |state: &str| {
                    let (layout, body) = state.split_once('\n').unwrap();
                    let (writer, data) = body.split_once(' ').unwrap();
                    let version = layout.rsplit_once(' ').unwrap().0;
                    (
                        version.to_owned(),
                        writer.parse::<u64>().unwrap(),
                        data.to_owned(),
                    )
                };
                let (version, writer, data) = payload(&full);
                let (other_version, other_writer, other_data) = payload(&replay);
                assert_eq!(version, other_version);
                assert_eq!(writer, payload(&sim.snapshot()).1);
                assert_ne!(writer, other_writer);
                assert_eq!(data, other_data, "{name} after cut {step}");
                assert_eq!(next.snapshot(), native.snapshot());
                assert_eq!(next.snapshot(), paired.snapshot());
            }
        }
        assert!(grew || switched);
        let pause = tmp.0.join("pause.add");
        fs::write(
            &pause,
            format!(
                "start reactions\n{}end reactions\n",
                declarations
                    .lines()
                    .map(|line| if line.starts_with(" rate") {
                        " rate = 0"
                    } else {
                        line
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
                    + "\n"
            ),
        )
        .unwrap();
        let paused = Model::load_with_add(tmp.input(), &pause).unwrap();
        let mut sim = Simulation::restore(&paused, dir.join("3/restart.rsdat")).unwrap();
        let n = sim.population();
        for _ in 3..10 {
            sim.step().unwrap();
            assert_eq!(n, sim.population());
        }
    }
    fs::write(tmp.input(), source(&target.replace("-1", "-2"))).unwrap();
    assert!(Model::load(tmp.input()).is_err());
}
