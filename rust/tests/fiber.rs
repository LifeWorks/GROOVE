#[allow(dead_code)]
mod common;

use common::Temp;
use nerdss_rs::{Model, PairKernel1D, Simulation};
use std::{fs, path::Path};

#[test]
fn fiber_geometry_and_exchange() {
    let dir = Temp::new();
    let root = Path::new("tests/fixtures/fiber");
    for name in ["area.inp", "A.mol", "R.mol", "contact.txt"] {
        fs::copy(root.join(name), dir.0.join(name)).unwrap();
    }
    let inp = dir.0.join("area.inp");
    let model = Model::load(&inp).unwrap();
    let xyz = dir.0.join("contact.txt");
    let sim = Simulation::with_coordinates(&model, 123, &xyz).unwrap();
    let out = dir.0.join("serial");
    let mut original = sim;
    original.run_to_with_cpp(1, &out).unwrap();
    let archive = out.join("restart.dat");
    let state = out.join("rng_state");
    let mut imported = Simulation::import_cpp_with_rng(&model, &archive, &state).unwrap();
    for _ in 1..model.last_iteration() {
        original.step().unwrap();
        imported.step().unwrap();
        assert_eq!(imported.snapshot(), original.snapshot());
    }
    let source = fs::read_to_string(&archive).unwrap();
    for (from, to, diagnostic) in [
        (
            "implicitLipidsParams = 0 1 1",
            "implicitLipidsParams = 0 0 1",
            "boundary geometry",
        ),
        ("\n1.25\n", "\n1.5\n", "capture area"),
        ("0.0001 0 0 0 1 0\n", "0.0001 0 0 0 0 0\n", "point record"),
        ("\n0 0 0\n1\n", "\n0 0 0\n0\n", "fiber flag"),
    ] {
        let data = if diagnostic == "fiber flag" {
            let (head, body) = source.split_once("#All Complexes").unwrap();
            format!("{head}#All Complexes{}", body.replacen(from, to, 1))
        } else {
            source.replacen(from, to, 1)
        };
        assert_ne!(data, source, "{diagnostic}");
        fs::write(&archive, data).unwrap();
        let err = Simulation::import_cpp_with_rng(&model, &archive, &state)
            .err()
            .expect("invalid archive");
        assert!(err.contains(diagnostic), "{err}");
    }
    dir.replace("contact.txt", "   1.000   0.000", "   1.000   1.000");
    assert!(Simulation::with_coordinates(&model, 123, &xyz).is_err());
    let text = fs::read_to_string(&inp).unwrap();
    for (from, to) in [
        ("A : 1", "A : 0"),
        ("1.25", "0"),
        ("sigma = 2.0", "sigma = 0"),
    ] {
        fs::write(&inp, text.replace(from, to)).unwrap();
        assert!(Model::load(&inp).is_err(), "{from} -> {to}");
    }
    fs::write(&inp, text).unwrap();
    let a = fs::read_to_string(root.join("A.mol")).unwrap();
    for (from, to) in [
        ("true", "false"),
        ("[20.0,0.0", "[20.0,1.0"),
        ("Dr      = [0.0", "Dr      = [1.0"),
    ] {
        fs::write(dir.0.join("A.mol"), a.replace(from, to)).unwrap();
        assert!(Model::load(&inp).is_err(), "{from} -> {to}");
    }
}

#[test]
fn fiber_kernel_limits() {
    for bad in [f64::NAN, -1., f64::INFINITY] {
        assert!(PairKernel1D::new(bad, 1., 0., 1.).is_err());
        assert!(PairKernel1D::new(1., bad, 0., 1.).is_err());
        assert!(PairKernel1D::new(1., 1., bad, 1.).is_err());
        assert!(PairKernel1D::new(1., 1., 0., bad).is_err());
    }
    let fixed = PairKernel1D::new(0., 1., 1., 1.).unwrap();
    assert_eq!(fixed.association(1.).unwrap(), 1.);
    assert_eq!(fixed.association(1.001).unwrap(), 0.);
    let k = PairKernel1D::new(1., 1., 1., 1.).unwrap();
    let old = k.encounter(k.cutoff(), None).unwrap().unwrap();
    assert_eq!(k.encounter(1., Some(old)).unwrap().unwrap().weight(), 1.);
    assert!(k.encounter(k.cutoff() + 1e-9, None).unwrap().is_none());
    assert!(k.density_ratio(1., 1., 0.).is_err());
    assert!(k.density_ratio(0., 1., 1.).is_err());
    assert!(k.encounter(-1., None).is_err());
    assert!(PairKernel1D::new(1., 1., 1., 0.)
        .unwrap()
        .encounter(1., None)
        .unwrap()
        .is_none());
    let large = PairKernel1D::new(1., 1., 0., 1e10).unwrap();
    let r = large.density_ratio(0., 0., 1.).unwrap();
    assert!((r / 5e-21 - 1.).abs() < 1e-12);
    let slow = PairKernel1D::new(1., 1., 0., 1e-20).unwrap();
    assert!(slow.association(0.).unwrap() > 0.);
}

#[test]
fn fiber_many_splits() {
    let dir = Temp::new();
    let root = Path::new("tests/fixtures/fiber");
    for name in ["A.mol", "R.mol"] {
        fs::copy(root.join(name), dir.0.join(name)).unwrap();
    }
    let input = dir.0.join("model.inp");
    let coords = dir.0.join("contact.txt");
    let snap = dir.0.join("native.rsdat");
    let template = fs::read_to_string(root.join("release.inp")).unwrap();
    for (a, b) in [
        (&[-81, 79][..], &[-79, 81][..]),
        (&[-2, 2], &[0]),
        (&[0], &[-2, 2]),
        (&[-3, 1], &[-1, 3]),
        (&[-7, -3, 1, 5], &[-5, -1, 3, 7]),
    ] {
        let text = template
            .replace("A : 1", &format!("A : {}", a.len()))
            .replace("R : 1", &format!("R : {}", b.len()));
        fs::write(&input, text).unwrap();
        let mut positions = String::new();
        for (kind, group) in [("A", a), ("R", b)] {
            for x in group {
                positions.push_str(&format!(
                    "ATOM      1 COM    {kind}     1    {:8.3}   0.000   0.000\n",
                    *x as f64
                ));
            }
        }
        fs::write(&coords, positions).unwrap();
        let model = Model::load(&input).unwrap();
        for seed in [1, 17, 123, 832] {
            let mut sim = Simulation::with_coordinates(&model, seed, &coords).unwrap();
            for step in 1..=64 {
                sim.step().unwrap();
                if [1, 2, 3, 16, 32, 63].contains(&step) {
                    let saved = sim.snapshot();
                    fs::write(&snap, &saved).unwrap();
                    let mut resumed = Simulation::restore(&model, &snap)
                        .unwrap_or_else(|e| panic!("{a:?} {b:?} {seed} {step} {e}"));
                    assert_eq!(resumed.snapshot(), saved);
                    resumed.step().unwrap();
                    let mut direct = sim.clone();
                    direct.step().unwrap();
                    assert_eq!(resumed.snapshot(), direct.snapshot());
                }
            }
        }
    }
}

#[test]
fn fiber_mixed_competition_restarts() {
    let dir = Temp::new();
    let root = Path::new("tests/fixtures/fiber");
    let input = dir.0.join("mixed.inp");
    let coords = dir.0.join("coords");
    let native = dir.0.join("state.rsdat");
    let positions = fs::read_to_string(root.join("contact.txt")).unwrap();
    for first in ["A", "R"] {
        let fixture = root.join(format!("bulk-{first}"));
        for name in ["A.mol", "R.mol"] {
            fs::copy(fixture.join(name), dir.0.join(name)).unwrap();
        }
        let template = fs::read_to_string(fixture.join("release.inp")).unwrap();
        for (a, b) in [
            (&[-2, 2][..], &[0][..]),
            (&[0], &[-2, 2]),
            (&[-3, 1], &[-1, 3]),
            (&[-7, -3, 1, 5], &[-5, -1, 3, 7]),
        ] {
            let text = template
                .replace("A : 1", &format!("A : {}", a.len()))
                .replace("R : 1", &format!("R : {}", b.len()));
            fs::write(&input, text).unwrap();
            let mut rows = String::new();
            for (line, group) in positions.lines().zip([a, b]) {
                for x in group {
                    rows.push_str(&format!(
                        "{}{:8.3}{}\n",
                        &line[..30],
                        *x as f64,
                        &line[38..]
                    ));
                }
            }
            fs::write(&coords, rows).unwrap();
            let model = Model::load(&input).unwrap();
            for seed in [1, 17, 123, 832] {
                let mut sim = Simulation::with_coordinates(&model, seed, &coords).unwrap();
                for step in 1..=64 {
                    sim.step().unwrap();
                    let saved = sim.snapshot();
                    fs::write(&native, &saved).unwrap();
                    // Restoring also rechecks the free geometry, history and bond graph.
                    let mut resumed = Simulation::restore(&model, &native).unwrap_or_else(|e| {
                        panic!("{first} {a:?} {b:?} seed={seed} step={step}: {e}")
                    });
                    assert_eq!(resumed.snapshot(), saved);
                    if step < 64 {
                        let mut direct = sim.clone();
                        direct.step().unwrap();
                        resumed.step().unwrap();
                        assert_eq!(resumed.snapshot(), direct.snapshot());
                    }
                    if first == "A" && a.len() == 4 && seed == 17 && step == 2 {
                        assert_eq!(sim.links().count(), 0, "precision shift canceled releases");
                    }
                    if first == "A" && a == [-2, 2] && seed == 17 && step == 2 {
                        assert_eq!(sim.links().count(), 1, "conflicting release must roll back");
                    }
                }
            }
        }
    }
}

#[test]
fn fiber_competes_with_bulk_at_one_site() {
    use nerdss_rs::Endpoint;
    let root = Path::new("tests/fixtures/fiber/competition");
    let model = Model::load(root.join("release.inp"))
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let dir = Temp::new();
    let xyz = root.join("contact.txt");
    let mut sim = Simulation::with_coordinates(&model, 1, &xyz).unwrap();
    let mut first = sim.clone();
    let out = dir.0.join("serial");
    first.run_to_with_cpp(3, &out).unwrap();
    let mut imported =
        Simulation::import_cpp_with_rng(&model, out.join("restart.dat"), out.join("rng_state"))
            .unwrap();
    let native = dir.0.join("state.rsdat");
    for step in 1..=64 {
        sim.step().unwrap();
        let partner = match step {
            1 | 2 | 8 => Some(Endpoint::new(1, 0)),
            16 | 17 => Some(Endpoint::new(2, 0)),
            _ => None,
        };
        assert_eq!(sim.partner(Endpoint::new(0, 0)), partner, "step {step}");
        assert_eq!(sim.links().count(), usize::from(partner.is_some()));
        if step > 3 {
            imported.step().unwrap();
        }
        if step >= 3 {
            assert_eq!(
                sim.snapshot(),
                imported.snapshot(),
                "serial split at step {step}"
            );
        }
        fs::write(&native, sim.snapshot()).unwrap();
        sim = Simulation::restore(&model, &native).unwrap();
    }
    // The bulk competitor can be displaced transversely, the other
    // promoter must occupy the same line as its axial partner.
    let coords = fs::read_to_string(&xyz).unwrap();
    let off_axis = dir.0.join("offset.txt");
    fs::write(
        &off_axis,
        coords.replace("2.000   0.000   0.000", "2.000   1.000   0.000"),
    )
    .unwrap();
    assert!(Simulation::with_coordinates(&model, 1, &off_axis).is_err());
}

#[test]
fn parallel_fibers_keep_separate_histories_and_partners() {
    let tmp = Temp::new();
    let base = Path::new("tests/fixtures/fiber");
    let model = Model::load(base.join("chain.inp"))
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let xyz = base.join("parallel.txt");
    let mut direct = Simulation::with_coordinates(&model, 1, &xyz).unwrap();
    let first = tmp.0.join("first");
    direct.run_to_with_cpp(1, &first).unwrap();
    let mut native = Simulation::restore(&model, first.join("restart.rsdat")).unwrap();
    let mut serial =
        Simulation::import_cpp_with_rng(&model, first.join("restart.dat"), first.join("rng_state"))
            .unwrap();
    let mut bound = [false; 2];
    for step in 1..=16 {
        assert_eq!(direct.snapshot(), native.snapshot());
        assert_eq!(direct.snapshot(), serial.snapshot());
        for (a, b) in direct.links() {
            let line = (a.particle.0 % 2) as usize;
            assert_eq!(b.particle.0 % 2, line as u64);
            bound[line] = true;
        }
        if step < 16 {
            direct.step().unwrap();
            native.step().unwrap();
            serial.step().unwrap();
        }
    }
    assert_eq!(bound, [true, true]);
    // sigma + 3 sqrt(6 D dt) = 16.696938... nm. The axial cutoff alone
    // would let both of these spacings through.
    let text = fs::read_to_string(xyz).unwrap();
    for (spacing, accepted) in [("16.696", false), ("16.697", true)] {
        let path = tmp.0.join("offset");
        fs::write(
            &path,
            text.replace("-20.000", "  0.000")
                .replace("20.000", spacing),
        )
        .unwrap();
        assert_eq!(
            Simulation::with_coordinates(&model, 1, path).is_ok(),
            accepted
        );
    }
}

#[test]
fn simultaneous_releases_on_distinct_lines_are_independent() {
    let base = Path::new("tests/fixtures/fiber");
    let model = Model::load(base.join("chain.inp"))
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut sim = Simulation::with_coordinates(&model, 17, base.join("parallel.txt")).unwrap();
    for (i, expected) in [2, 1, 1, 2, 0].into_iter().enumerate() {
        sim.step().unwrap();
        assert_eq!(sim.links().count(), expected, "step {}", i + 1);
    }
}

#[test]
fn nearby_independent_tracks_follow_separated_control_without_exchanging_partners() {
    let tmp = Temp::new();
    let base = Path::new("tests/fixtures/fiber");
    let load = || {
        Model::load(base.join("chain.inp"))
            .unwrap()
            .with_serial_neighbors()
            .unwrap()
    };
    let ordinary = load();
    let model = load().with_independent_fibers().unwrap();
    let records = fs::read_to_string(base.join("parallel.txt")).unwrap();
    let near = tmp.0.join("near");
    fs::write(
        &near,
        records
            .replace("-20.000", "  0.000")
            .replace("20.000", " 0.125"),
    )
    .unwrap();
    assert!(Simulation::with_coordinates(&ordinary, 17, &near).is_err());
    let mut trial = Simulation::with_coordinates(&model, 17, &near).unwrap();
    let mut control =
        Simulation::with_coordinates(&ordinary, 17, base.join("parallel.txt")).unwrap();
    assert!(trial
        .run_to_with_cpp(0, tmp.0.join("out"))
        .unwrap_err()
        .contains("nearby independent"));
    for step in 1..=16 {
        trial.step().unwrap();
        control.step().unwrap();
        assert_eq!(
            trial.links().collect::<Vec<_>>(),
            control.links().collect::<Vec<_>>()
        );
        assert_eq!(
            trial.snapshot().lines().nth(2),
            control.snapshot().lines().nth(2)
        );
        assert!(trial
            .links()
            .all(|(a, b)| a.particle.0 % 2 == b.particle.0 % 2));
        if step == 5 {
            let file = tmp.0.join("checkpoint");
            fs::write(&file, trial.snapshot()).unwrap();
            assert!(Simulation::restore(&ordinary, &file).is_err());
            trial = Simulation::restore(&model, &file).unwrap();
        }
    }
}

#[test]
fn released_bulk_particle_can_bind_on_another_fiber() {
    use nerdss_rs::Endpoint;
    let root = Path::new("tests/fixtures/fiber/competition");
    let model = Model::load(root.join("transfer.inp"))
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut sim = Simulation::with_coordinates(&model, 17, root.join("transfer.txt")).unwrap();
    let b = Endpoint::new(2, 0);
    let out = Temp::new();
    let first = out.0.join("first");
    sim.run_to_with_cpp(1, &first).unwrap();
    assert_eq!(sim.partner(b), Some(Endpoint::new(0, 0)));
    let mut serial =
        Simulation::import_cpp_with_rng(&model, first.join("restart.dat"), first.join("rng_state"))
            .unwrap();
    for step in 2..=10 {
        serial.step().unwrap();
        sim.step().unwrap();
        assert_eq!(serial.snapshot(), sim.snapshot());
        let partner = match step {
            3 | 7 => Some(Endpoint::new(1, 0)),
            _ => None,
        };
        assert_eq!(sim.partner(b), partner, "step {step}");
        let file = out.0.join("saved");
        fs::write(&file, sim.snapshot()).unwrap();
        sim = Simulation::restore(&model, file).unwrap();
    }
}

#[test]
fn point_observe_labels_follow_release_and_recapture() {
    let root = Path::new("tests/fixtures/fiber/competition");
    let tmp = Temp::new();
    for name in ["A.mol", "B.mol", "R.mol"] {
        fs::copy(root.join(name), tmp.0.join(name)).unwrap();
    }
    for shared in [false, true] {
        let source = fs::read_to_string(root.join("transfer.inp"))
            .unwrap()
            .replace("R(r!1).B(b!1)", "R(r!1).B(b!1)\n    observeLabel = right")
            .replace(
                "A(a!1).B(b!1)",
                if shared {
                    "A(a!1).B(b!1)\n    observeLabel = right"
                } else {
                    "A(a!1).B(b!1)\n    observeLabel = left"
                },
            );
        fs::write(tmp.input(), source).unwrap();
        let model = Model::load(tmp.input())
            .unwrap()
            .with_serial_neighbors()
            .unwrap();
        let mut sim = Simulation::with_coordinates(&model, 17, root.join("transfer.txt")).unwrap();
        let dir = tmp.0.join(if shared { "shared" } else { "distinct" });
        sim.run_to_with_cpp(3, &dir).unwrap();
        let obs = fs::read_to_string(dir.join("observables_time.dat")).unwrap();
        let mut lines = obs.lines();
        let expected = if shared {
            assert_eq!(lines.next(), Some("Time (s),right"));
            vec!["0", "1", "0", "1"]
        } else {
            assert_eq!(lines.next(), Some("Time (s),left,right"));
            vec!["1,0", "0,0", "0,1"]
        };
        assert_eq!(
            lines
                .map(|r| r.split_once(',').unwrap().1)
                .collect::<Vec<_>>(),
            expected
        );
        let file = dir.join("restart.dat");
        let mut serial =
            Simulation::import_cpp_with_rng(&model, &file, dir.join("rng_state")).unwrap();
        serial.step().unwrap();
        sim.step().unwrap();
        assert_eq!(sim.snapshot(), serial.snapshot());
        let restart = fs::read_to_string(&file).unwrap();
        let wrong = restart.replace("\nright 1\n", "\nright 0\n");
        assert_ne!(wrong, restart);
        fs::write(&file, wrong).unwrap();
        assert!(Simulation::import_cpp(&model, &file, 17).is_err());
    }
}

#[test]
fn activating_a_resident_axial_rule_checks_lines_without_moving_points() {
    let tmp = Temp::new();
    let root = Path::new("tests/fixtures/fiber/competition");
    for name in ["A.mol", "R.mol", "B.mol"] {
        fs::copy(root.join(name), tmp.0.join(name)).unwrap();
    }
    fs::copy(root.join("transfer.inp"), tmp.input()).unwrap();
    let line = fs::read_to_string("tests/fixtures/fiber/model.inp").unwrap();
    let (_, body) = line.split_once("start reactions").unwrap();
    let add = tmp.0.join("activate");
    let binding = body.replace("onRate3Dka = 1\n", "onRate3Dka = 1e7\n");
    fs::write(&add, format!("start reactions{binding}")).unwrap();
    let base = Model::load(tmp.input()).unwrap();
    let current = Model::load_with_add(tmp.input(), &add).unwrap();
    let independent = Model::load_with_add(tmp.input(), &add)
        .unwrap()
        .with_independent_fibers()
        .unwrap();
    tmp.replace("short.inp", "end reactions", &binding);
    let full = Model::load(tmp.input()).unwrap();
    for (name, x, y) in [
        ("same", 2., 0.),
        ("far", 2., 32.),
        ("near", 1., 1.),
        ("split", 200., 1.),
    ] {
        let coords = tmp.0.join(format!("{name}.txt"));
        let rows = [("A", -x / 2., 0.), ("R", x / 2., y), ("B", 0., 160.)];
        let mut points = String::new();
        for (i, (kind, x, y)) in rows.into_iter().enumerate() {
            let j = i + 1;
            points.push_str(&format!(
                "ATOM  {j:5} COM    {kind} {j:5}    {x:8.3}{y:8.3}{:8.3}\n",
                0.
            ));
        }
        fs::write(&coords, points).unwrap();
        let mut parent = Simulation::with_coordinates(&base, 123, &coords).unwrap();
        let out = tmp.0.join(name);
        parent.run_to_with_cpp(0, &out).unwrap();
        let saved = out.join("restart.rsdat");
        let load =
            |m| Simulation::import_cpp_with_rng(m, out.join("restart.dat"), out.join("rng_state"));
        let different = y == 1.;
        if different {
            assert!(Simulation::restore(&current, &saved)
                .err()
                .unwrap()
                .contains("distinct fiber lines"));
            assert!(load(&current).is_err());
        }
        let model = if different { &independent } else { &current };
        let mut native = Simulation::restore(model, &saved).unwrap();
        let mut serial = load(model).unwrap();
        assert!(parent.typed_centers().eq(native.typed_centers()));
        let mut reference =
            Simulation::with_coordinates(if different { &base } else { &full }, 123, &coords)
                .unwrap();
        for _ in 0..8 {
            native.step().unwrap();
            serial.step().unwrap();
            reference.step().unwrap();
            assert!(native.links().eq(reference.links()));
            assert!(native.typed_centers().eq(reference.typed_centers()));
            assert!(native.snapshot() == serial.snapshot());
        }
    }
}

#[test]
fn forward_track_contact_has_no_release_draw_or_reverse_pool() {
    let dir = Temp::new();
    let root = Path::new("tests/fixtures/fiber");
    for name in ["A.mol", "R.mol"] {
        fs::copy(root.join(name), dir.0.join(name)).unwrap();
    }
    let text = fs::read_to_string(root.join("988.19.inp"))
        .unwrap()
        .replace("<->", "->")
        .replace("    offRatekb = 0.0\n", "");
    fs::write(dir.input(), &text).unwrap();
    let m = Model::load(dir.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&m, 17, root.join("contact.txt")).unwrap();
    let cut = dir.0.join("bound");
    sim.run_to_with_cpp(1, &cut).unwrap();
    assert_eq!(sim.links().count(), 1);
    let serial = fs::read_to_string(cut.join("restart.dat")).unwrap();
    assert!(serial.contains("#Reactions\n1 1 0 0 0 3\n"));
    assert!(serial.contains("\n1 0 -1\n") && serial.contains("\n0 0 -1\n"));
    let mut paired =
        Simulation::import_cpp_with_rng(&m, cut.join("restart.dat"), cut.join("rng_state"))
            .unwrap();
    let mut native = Simulation::restore(&m, cut.join("restart.rsdat")).unwrap();
    for _ in 1..5 {
        sim.step().unwrap();
        paired.step().unwrap();
        native.step().unwrap();
        assert_eq!(sim.links().count(), 1);
        assert_eq!(sim.snapshot(), paired.snapshot());
        assert_eq!(sim.snapshot(), native.snapshot());
    }
    let wrong = dir.0.join("wrong.dat");
    fs::write(&wrong, serial.replacen("\n1 0 -1\n", "\n1 0 0\n", 1)).unwrap();
    assert!(Simulation::import_cpp_with_rng(&m, wrong, cut.join("rng_state")).is_err());
}

#[test]
fn fiber_reacts_only_in_the_requested_state() {
    let dir = Temp::new();
    let root = Path::new("tests/fixtures/fiber");
    fs::copy(root.join("R.mol"), dir.0.join("R.mol")).unwrap();
    let a = fs::read_to_string(root.join("A.mol")).unwrap();
    fs::write(dir.0.join("A.mol"), format!("{a}\nstate = a~U~P\n")).unwrap();
    let original = fs::read_to_string(root.join("988.19.inp")).unwrap();
    fs::write(dir.input(), &original).unwrap();
    assert!(Model::load(dir.input())
        .unwrap_err()
        .contains("explicit state"));
    for state in ["U", "P"] {
        let text = original
            .replace("A : 1", &format!("A : 1(a~{state})"))
            .replace("A(a", "A(a~P");
        fs::write(dir.input(), text).unwrap();
        let m = Model::load(dir.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&m, 17, root.join("contact.txt")).unwrap();
        let cut = dir.0.join(state);
        sim.run_to_with_cpp(1, &cut).unwrap();
        let mut back =
            Simulation::import_cpp_with_rng(&m, cut.join("restart.dat"), cut.join("rng_state"))
                .unwrap();
        for _ in 1..5 {
            assert_eq!(sim.links().count(), usize::from(state == "P"));
            assert_eq!(sim.snapshot(), back.snapshot());
            back.step().unwrap();
            sim.step().unwrap();
        }
    }
}

#[test]
fn axial_site_separation_controls_placement_join_and_release() {
    let dir = Temp::new();
    let root = Path::new("tests/fixtures/fiber");
    fs::copy(root.join("R.mol"), dir.0.join("R.mol")).unwrap();
    let a = fs::read_to_string(root.join("A.mol"))
        .unwrap()
        .replace("a       0.0000", "a       0.2500");
    fs::write(dir.0.join("A.mol"), a).unwrap();
    let raw = fs::read_to_string(root.join("988.19.inp")).unwrap();
    fs::write(
        dir.input(),
        raw.replace("offRatekb = 0.0", "offRatekb = 1e9"),
    )
    .unwrap();
    let m = Model::load(dir.input()).unwrap();
    let coords = root.join("contact.txt");
    // Centers two nm apart put the displaced site inside the radius.
    assert!(Simulation::with_coordinates(&m, 17, &coords).is_err());
    let text = fs::read_to_string(coords).unwrap();
    let path = dir.0.join("approach.txt");
    fs::write(&path, text.replace("-1.000", "-1.251")).unwrap();
    let mut s = Simulation::with_coordinates(&m, 17, path).unwrap();
    assert!((s.nearby_sites(3.).unwrap()[0].distance - 2.001).abs() < 1e-14);
    s.step().unwrap();
    assert_eq!(s.links().count(), 1);
    let centers: Vec<_> = s.particle_centers().map(|(_, p)| p[0]).collect();
    assert!((centers[1] - centers[0] - 2.25).abs() < 1e-13);
    let cut = dir.0.join("cut");
    s.run_to_with_cpp(1, &cut).unwrap();
    let mut back =
        Simulation::import_cpp_with_rng(&m, cut.join("restart.dat"), cut.join("rng_state"))
            .unwrap();
    s.step().unwrap();
    back.step().unwrap();
    assert_eq!(s.links().count(), 0);
    assert!(s.nearby_sites(3.).unwrap()[0].distance >= 2.);
    assert_eq!(s.snapshot(), back.snapshot());
}
