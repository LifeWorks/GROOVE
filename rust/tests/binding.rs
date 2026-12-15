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
        assert!(saved.starts_with("NERDSS-RS 3 "));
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
            "A(a) -> NULL\nrate=1\nend reactions",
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
        .contains("history"));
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
            fs::write(&path, format!("NERDSS-RS 3 {sum:016x}\n{body}")).unwrap();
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
    assert_eq!(sim.partner(Endpoint::new(0, 0)), Some(Endpoint::new(1, 0)));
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
