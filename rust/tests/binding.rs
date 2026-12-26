mod common;
use common::Temp;
use nerdss_rs::{Endpoint, Model, Simulation};
use std::{fs, path::Path};

const FIX: &str = "tests/fixtures/pair";
const REAL: &str = "../sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_3D/parms3d.inp";
fn case(name: &str) -> Temp {
    let dir = Temp::case("pair");
    fs::copy(
        Path::new(FIX).join("contact.txt"),
        dir.0.join("contact.txt"),
    )
    .unwrap();
    if name != "ordinary" {
        dir.replace("short.inp", "988.19", "1e7");
        dir.replace(
            "short.inp",
            "99.15",
            if name == "bound" { "0" } else { "1e9" },
        );
    }
    if name == "bound" {
        dir.replace("contact.txt", "-1.000", "-1.100");
    }
    dir
}

#[test]
fn seeded_cpp_traces_and_split_runs() {
    for name in ["ordinary", "cycle", "bound"] {
        let dir = case(name);
        let model = Model::load(dir.input()).unwrap();
        let start =
            || Simulation::with_coordinates(&model, 123, dir.0.join("contact.txt")).unwrap();
        let mut sim = start();
        let full = dir.0.join("full");
        sim.run_to(10, &full).unwrap();
        for (file, label) in [
            ("copy_numbers_time.dat", "counts"),
            ("trajectory.xyz", "frames"),
        ] {
            let reference = Path::new(FIX).join(format!("{name}-{label}.txt"));
            assert_eq!(
                fs::read_to_string(full.join(file)).unwrap(),
                fs::read_to_string(reference).unwrap(),
                "{name}"
            );
        }
        let mut split = start();
        for _ in 0..3 {
            split.step().unwrap();
        }
        let saved = split.snapshot();
        assert!(saved.starts_with("NERDSS-RS 4 "));
        if name == "ordinary" {
            assert_eq!(split.links().count(), 0);
            assert!(saved.lines().last().unwrap().starts_with("0 1 "));
        } else {
            assert_eq!(split.links().count(), 1);
        }
        let path = dir.0.join("mid");
        fs::write(&path, &saved).unwrap();
        let mut resumed = Simulation::restore(&model, &path).unwrap();
        assert_eq!(saved, resumed.snapshot());
        for _ in 3..10 {
            resumed.step().unwrap();
        }
        assert_eq!(sim.snapshot(), resumed.snapshot());
    }
}

#[test]
fn free_sink_target_is_a_valid_pair_declaration() {
    let d = case("ordinary");
    d.replace(
        "short.inp",
        "end reactions",
        "A(a) -> NULL\nrate=-1\nend reactions",
    );
    let m = Model::load(d.input()).unwrap();
    let mut s = Simulation::new(&m, 6).unwrap();
    let original = s.population();
    s.step().unwrap();
    assert_eq!(s.population(), original);
}

#[test]
fn unsupported_inputs_fail_before_output() {
    for (file, from, to) in [
        ("short.inp", "A(a!1).R(r!1)", "A(a!1).R(r!2)"),
        ("short.inp", "onRate3Dka", "onRate3DMacro"),
        ("short.inp", "[nan,nan,nan,nan,nan]", "[1,nan,nan,nan,nan]"),
        ("short.inp", "offRatekb", "other"),
        ("short.inp", "sigma = 2.0", "sigma = 0"),
        (
            "short.inp",
            "end reactions",
            "A(a) -> NULL\nrate=-2\nend reactions",
        ),
        ("A.mol", "[20.0,20.0,20.0]", "[10,20,20]"),
        ("R.mol", "[0.0,0.0,0.0]", "[0,0,1]"),
    ] {
        let d = case("ordinary");
        d.replace(file, from, to);
        let result = d.cmd().args(["-f", "short.inp"]).output().unwrap();
        assert!(!result.status.success(), "{from}");
        assert!(!d.0.join("DATA").exists());
    }
    let d = case("ordinary");
    let model = Model::load(d.input()).unwrap();
    let mut sim = Simulation::new(&model, 6).unwrap();
    assert!(sim
        .replace_links([(Endpoint::new(0, 0), Endpoint::new(1, 0))])
        .is_err());
    assert!(Simulation::import_cpp(&model, "missing", 1)
        .err()
        .unwrap()
        .contains("missing"));
    d.replace("contact.txt", "-1.000", "-0.500");
    assert!(Simulation::with_coordinates(&model, 123, d.0.join("contact.txt")).is_err());
}

#[test]
fn rejects_tampered_history_and_geometry_with_valid_checksum() {
    for name in ["ordinary", "bound"] {
        let dir = case(name);
        let model = Model::load(dir.input()).unwrap();
        let mut sim = Simulation::with_coordinates(&model, 123, dir.0.join("contact.txt")).unwrap();
        sim.step().unwrap();
        let saved = sim.snapshot();
        let mut rows: Vec<_> = saved.lines().skip(1).collect();
        let bad = |rows: &[&str]| {
            let body = rows.join("\n") + "\n";
            let sum = body.bytes().fold(0xcbf29ce484222325u64, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
            });
            let path = dir.0.join("bad");
            fs::write(&path, format!("NERDSS-RS 4 {sum:016x}\n{body}")).unwrap();
            assert!(Simulation::restore(&model, path).is_err());
        };
        if name == "ordinary" {
            assert_eq!(rows.pop(), Some("0 1 2 1"));
            for invalid in [
                "1 0 2 1",
                "0 99 2 1",
                "0 1 2 NaN",
                "0 1 1 1",
                "0 1 2 5",
                "0 1 100 1",
            ] {
                rows.push(invalid);
                bad(&rows);
                rows.pop();
            }
            rows.pop();
            rows.extend(["2", "0 1 2 1", "0 1 2 1"]);
            bad(&rows);
        } else {
            rows[2] = "0 0 -3 0 0 0 0 0 0";
            bad(&rows);
        }
    }
}

#[test]
fn competitors_cannot_reuse_a_site() {
    let dir = case("cycle");
    dir.replace("short.inp", "R : 1", "R : 2");
    let coords = dir.0.join("contact.txt");
    let text = fs::read_to_string(&coords).unwrap();
    fs::write(
        &coords,
        format!("{text}ATOM      3 COM    R     3      -3.000   0.000   0.000\n"),
    )
    .unwrap();
    let model = Model::load(dir.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&model, 123, coords).unwrap();
    sim.step().unwrap();
    assert_eq!(sim.links().count(), 1);
    // Site 2 is in the same cell as site 0. The lower-ID competitor
    // is in the next cell, so the serial reference visits it later.
    assert_eq!(sim.partner(Endpoint::new(0, 0)), Some(Endpoint::new(2, 0)));
    assert_eq!(sim.partner(Endpoint::new(1, 0)), None);
    assert_eq!(sim.complex_count(), 2);
    assert_eq!(sim.population(), 3);
    assert!(sim.snapshot().ends_with("\n0\n"));
}

#[test]
fn dense_box_respects_free_site_distance_and_walls() {
    let dir = case("ordinary");
    dir.replace("short.inp", "939.993", "5");
    dir.replace("short.inp", "988.19", "0");
    dir.replace("short.inp", ": 1", ": 4");
    let model = Model::load(dir.input()).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    for _ in 0..10 {
        sim.step().unwrap();
        assert_eq!(sim.population(), 8);
        assert_eq!(sim.links().count(), 0);
        let pairs = sim.nearby_sites(10.).unwrap();
        assert_eq!(pairs.len(), 28);
        for c in pairs {
            if c.a.particle.0 < 4 && c.b.particle.0 >= 4 {
                assert!(c.distance >= 2. - 1e-10);
            }
        }
        let path = dir.0.join("step");
        fs::write(&path, sim.snapshot()).unwrap();
        sim = Simulation::restore(&model, path).unwrap();
    }
}

#[test]
#[ignore = "PBS only, full 2000-point population"]
fn original_population_restart() {
    let dir = Temp::new();
    let model = Model::load(REAL).unwrap();
    let mut sim = Simulation::new(&model, 123).unwrap();
    for _ in 0..10 {
        sim.step().unwrap();
    }
    let path = dir.0.join("mid");
    fs::write(&path, sim.snapshot()).unwrap();
    let mut resumed = Simulation::restore(&model, path).unwrap();
    for _ in 10..25 {
        sim.step().unwrap();
        resumed.step().unwrap();
        assert_eq!(sim.population(), 2000);
        assert_eq!(sim.complex_count() + sim.links().count(), 2000);
    }
    assert_eq!(sim.snapshot(), resumed.snapshot());
    println!(
        "original rev_3D after {} steps, {} links",
        sim.iteration(),
        sim.links().count()
    );
}

#[test]
fn cpp_sweep_traces() {
    let root = Path::new("tests/fixtures/sweep");
    let mut differences = Vec::new();
    let cases = include_str!("fixtures/sweep/cases.txt");
    assert_eq!(cases.lines().count(), 8);
    for line in cases.lines() {
        let [name, seed, a, r, on, off]: [&str; 6] = line
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let d = Temp::case("pair");
        d.replace("short.inp", "A : 1", &format!("A : {a}"));
        d.replace("short.inp", "R : 1", &format!("R : {r}"));
        d.replace("short.inp", "988.19", on);
        d.replace("short.inp", "99.15", off);
        if name == "macro" {
            d.replace("short.inp", "onRate3Dka", "onRate3DMacro");
            d.replace("short.inp", "offRatekb", "offRateMacro");
        }
        let model = Model::load(d.input()).unwrap();
        let start = || {
            Simulation::with_coordinates(
                &model,
                seed.parse().unwrap(),
                root.join(format!("{name}.txt")),
            )
            .unwrap()
        };
        let mut full = start();
        let out = d.0.join("full");
        full.run_to(10, &out).unwrap();
        let xyz = fs::read_to_string(out.join("trajectory.xyz")).unwrap();
        let counts = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
        let rows: Vec<_> = xyz.split_inclusive('\n').collect();
        let width = 2 + 2 * full.population();
        assert_eq!(rows.len(), width * 11);
        let reference = fs::read_to_string(root.join(format!("{name}.trace"))).unwrap();
        assert_eq!(reference.lines().count(), 10);
        let mut sim = start();
        for (i, expected) in reference.lines().enumerate() {
            let step = i + 1;
            sim.step().unwrap();
            let frame = rows[step * width..(step + 1) * width].concat();
            let hash = digest(&frame);
            let state = sim.snapshot();
            let cursor = state
                .lines()
                .nth(1)
                .unwrap()
                .split_whitespace()
                .nth(3)
                .unwrap();
            let count = counts.lines().nth(step + 1).unwrap();
            let actual = format!("{step} {cursor} {count} {hash}");
            if actual != expected {
                differences.push(format!("{name} at step {step}: {actual} vs {expected}"));
                break;
            }
            let bound = sim.links().count();
            assert_eq!(sim.population(), sim.complex_count() + bound);
            assert_eq!(
                count.split_once(',').unwrap().1,
                format!(
                    "{},{},{bound}",
                    a.parse::<usize>().unwrap() - bound,
                    r.parse::<usize>().unwrap() - bound
                )
            );
            if step == 1 && name == "mixed" {
                assert_eq!(bound, 1);
                assert!(state.lines().last().unwrap().starts_with("1 3 6 "));
            }
            if step == 5 && name == "partial" {
                // C++ bindPairList contains [1,0] after the older bond survives.
                assert!(state.ends_with("1 0 3 0\n0 0 2 0\n0\n"));
            }
            if step == 1 || step == 5 {
                let path = d.0.join("split");
                fs::write(&path, &state).unwrap();
                sim = Simulation::restore(&model, path).unwrap();
                assert_eq!(state, sim.snapshot());
            }
        }
        if sim.iteration() == 10 {
            assert_eq!(full.snapshot(), sim.snapshot());
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn macro_model_and_invalid_conventions() {
    let m = Model::load("../run_code_tests/BimolecularTest3D/parms3d.inp").unwrap();
    assert!(m.uses_dynamic_pairs());
    assert_eq!(m.last_iteration(), 699999);
    for (on, off) in [
        ("606", "50"),
        ("300", "-1"),
        ("300", "NaN"),
        ("300", "50\n    offRatekb=0"),
        ("300\n    onRate3Dka=1", "50"),
    ] {
        let d = Temp::case("pair");
        d.replace(
            "short.inp",
            "onRate3Dka = 988.19",
            &format!("onRate3DMacro = {on}"),
        );
        d.replace(
            "short.inp",
            "offRatekb = 99.15",
            &format!("offRateMacro = {off}"),
        );
        assert!(Model::load(d.input()).is_err());
    }
}

fn digest(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    format!("{hash:016x}")
}

#[test]
#[ignore = "PBS only, 24 paired 500-step serial reference runs"]
fn paired_cpp_ensemble() {
    let d = Temp::case("pair");
    fs::copy("tests/fixtures/sweep/paired.inp", d.input()).unwrap();
    let model = Model::load(d.input()).unwrap();
    let records = include_str!("fixtures/sweep/paired-digests.txt");
    assert_eq!(records.lines().count(), 24);
    for (seed, record) in (1..=24).zip(records.lines()) {
        let mut sim = Simulation::new(&model, seed).unwrap();
        let path = d.0.join(format!("seed-{seed}"));
        sim.run_to(500, &path).unwrap();
        let mut observed = vec![seed.to_string()];
        for file in [
            "initial_crds.xyz",
            "final_coords.xyz",
            "copy_numbers_time.dat",
            "mono_dimer_time.dat",
        ] {
            observed.push(digest(&fs::read_to_string(path.join(file)).unwrap()));
        }
        // The C++ writer iterates unordered_map. Only row order within
        // the same time block is irrelevant.
        let raw = fs::read_to_string(path.join("histogram_complexes_time.dat")).unwrap();
        let mut normalized = String::new();
        for block in raw.strip_prefix("Time (s): ").unwrap().split("Time (s): ") {
            let mut lines = block.split_inclusive('\n');
            normalized.push_str("Time (s): ");
            normalized.push_str(lines.next().unwrap());
            let mut counts: Vec<_> = lines.collect();
            counts.sort_unstable();
            normalized.extend(counts);
        }
        observed.push(digest(&normalized));
        assert_eq!(observed.join(" "), record, "seed {seed}");
    }
}

#[test]
fn serial_single_rule_export_at_zero_and_after_binding() {
    let dir = case("bound");
    dir.replace("short.inp", "bindRadSameCom = 1.1", "bindRadSameCom = 1.25");
    let model = Model::load(dir.input()).unwrap();
    let mut sim = Simulation::with_coordinates(&model, 123, dir.0.join("contact.txt")).unwrap();
    for step in [0, 1, 8] {
        let out = dir.0.join(format!("at-{step}"));
        sim.run_to_with_cpp(step, &out).unwrap();
        let path = out.join("restart.dat");
        assert!(fs::read_to_string(&path)
            .unwrap()
            .contains("\n1 0 0 1.25 1\n"));
        let other = Simulation::import_cpp_with_rng(&model, &path, out.join("rng_state")).unwrap();
        assert_eq!(other.snapshot(), sim.snapshot());
        assert_eq!(other.links().count(), usize::from(step != 0));
    }
}

#[test]
fn supplied_decimal_contact_is_invariant_under_translation() {
    // A 1.2 by 1.6 triangle has a 2 nm hypotenuse. At z=-100 the
    // subtraction of the decimal coordinates rounds it down by a few ulps.
    let dir = case("ordinary");
    dir.replace(
        "R.mol",
        "D       = [20.0,20.0,20.0]",
        "D = [0.778,0.778,0]\nisLipid = true",
    );
    dir.replace(
        "A.mol",
        "D       = [20.0,20.0,20.0]",
        "D = [1.331,1.331,1.331]",
    );
    let mut previous = "939.993,939.993,939.993".to_string();
    for half in [20., 100.] {
        let size = format!("200,200,{}", 2. * half);
        dir.replace("short.inp", &previous, &size);
        previous = size;
        let model = Model::load(dir.input()).unwrap();
        let file = dir.0.join("contact.txt");
        for dx in [0.6, 0.599] {
            let data = format!(
                "ATOM      1 COM    A     1    {:8.3}{:8.3}{:8.3}\nATOM      2 COM    R     2    {:8.3}{:8.3}{:8.3}\n",
                -dx, 0., 1.6-half, 0.6, 0., -half
            );
            fs::write(&file, data).unwrap();
            let result = Simulation::with_coordinates(&model, 20001, &file);
            if dx < 0.6 {
                assert!(matches!(result, Err(e) if e.contains("overlapping free pair")));
            } else {
                let sim = result.unwrap();
                assert_eq!(
                    sim.particle_centers().map(|(_, p)| p).collect::<Vec<_>>(),
                    [[-dx, 0., 1.6 - half], [0.6, 0., -half]]
                );
            }
        }
    }
}
