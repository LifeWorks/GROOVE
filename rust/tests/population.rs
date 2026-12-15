mod common;
use common::Temp;
use nerdss_rs::{Endpoint, Model, Simulation};
use std::{fs, path::Path};

const BASE: &str = "tests/fixtures/population";
const SELF: &str = "tests/fixtures/symmetric";

fn prepare(name: &str) -> Temp {
    let tmp = Temp::case(if name.starts_with("identical") {
        "symmetric"
    } else {
        "pair"
    });
    if name != "identical" {
        fs::copy(Path::new(BASE).join(format!("{name}.inp")), tmp.input()).unwrap();
    }
    tmp
}

fn check_trace(name: &str) {
    let tmp = prepare(name);
    let model = Model::load(tmp.input()).unwrap();
    let seed = if name == "identical_macro" { 1 } else { 123 };
    let start = || {
        match name {
            "many" | "identical_compete" => Simulation::with_coordinates(
                &model,
                seed,
                Path::new(BASE).join(format!("{name}.txt")),
            ),
            "identical" | "identical_macro" => {
                Simulation::with_coordinates(&model, seed, Path::new(SELF).join("contact.txt"))
            }
            _ => Simulation::new(&model, seed),
        }
        .unwrap()
    };
    let out = tmp.0.join("continuous");
    let mut full = start();
    full.run_to(model.last_iteration(), &out).unwrap();
    let xyz = fs::read_to_string(out.join("trajectory.xyz")).unwrap();
    let counts = fs::read_to_string(out.join("copy_numbers_time.dat")).unwrap();
    let dimers = fs::read_to_string(out.join("mono_dimer_time.dat")).unwrap();
    let rows: Vec<_> = xyz.split_inclusive('\n').collect();
    let width = 2 + 2 * full.population();
    let steps = model.last_iteration() as usize + 1;
    assert_eq!(rows.len(), steps * width);
    assert_eq!(counts.lines().count(), steps + 1);
    let reference = fs::read_to_string(Path::new(BASE).join(format!("{name}.trace"))).unwrap();
    let mut expected = reference.lines();
    let mut split = start();
    for step in 0..steps {
        if step > 0 {
            split.step().unwrap();
        }
        let saved = split.snapshot();
        let count = counts.lines().nth(step + 1).unwrap();
        let frame = rows[step * width..(step + 1) * width].concat();
        if name != "thin" || step == 0 {
            let hash = frame.bytes().fold(0xcbf29ce484222325u64, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
            });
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
            assert_eq!(
                format!("{step} {cursor} {count} {hash:016x}"),
                expected.next().unwrap(),
                "{name} step {step}"
            );
        }
        let bound = split.links().count();
        assert_eq!(split.population(), full.population());
        assert_eq!(split.complex_count() + bound, split.population());
        if name.starts_with("identical") {
            let free = split.population() - 2 * bound;
            assert_eq!(count.split_once(',').unwrap().1, format!("{free},{bound}"));
            let record = dimers.lines().nth(step + 1).unwrap();
            assert_eq!(
                record.split_whitespace().skip(1).collect::<Vec<_>>(),
                [free.to_string(), bound.to_string()]
            );
            if name == "identical_compete" && step == 1 {
                assert_eq!(
                    split.partner(Endpoint::new(0, 0)),
                    Some(Endpoint::new(2, 0))
                );
            }
        } else {
            let free = split.population() / 2 - bound;
            assert_eq!(
                count.split_once(',').unwrap().1,
                format!("{free},{free},{bound}")
            );
        }
        if name == "thin" {
            for pair in split.nearby_sites(2.).unwrap() {
                if pair.a.particle.0 < 16
                    && pair.b.particle.0 >= 16
                    && split.partner(pair.a).is_none()
                    && split.partner(pair.b).is_none()
                {
                    assert!(pair.distance >= 2. - 2e-10, "overlap at {step}: {pair:?}");
                }
            }
        }
        if step == 1 || step == steps / 2 {
            let path = tmp.0.join("split.rsdat");
            fs::write(&path, &saved).unwrap();
            split = Simulation::restore(&model, path).unwrap();
            assert_eq!(split.snapshot(), saved);
        }
    }
    assert!(expected.next().is_none());
    assert_eq!(split.snapshot(), full.snapshot());
}

#[test]
fn symmetric_cpp_traces() {
    for name in ["identical", "identical_macro", "identical_compete"] {
        check_trace(name);
    }
}

#[test]
fn crowded_placement_and_many_releases() {
    check_trace("crowded");
    check_trace("many");
}

#[test]
fn thin_box_preserves_separation_instead_of_missed_cpp_pair() {
    let mut coords = include_str!("fixtures/population/thin-overlap.txt")
        .lines()
        .map(|row| {
            let mut fields = row.split_whitespace();
            let id = fields.next().unwrap().parse::<usize>().unwrap();
            let p: [f64; 3] = std::array::from_fn(|_| fields.next().unwrap().parse().unwrap());
            (id, p)
        });
    let (i, a) = coords.next().unwrap();
    let (j, b) = coords.next().unwrap();
    assert_eq!((i, j), (7, 31));
    assert!(a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f64>() < 4.);
    check_trace("thin");
}

#[test]
#[ignore = "PBS only, all 2000 positions and RNG cursor at every step"]
fn full_population_cpp_trace() {
    check_trace("population");
}

#[test]
fn malformed_symmetric_models_fail_before_output() {
    for (old, new) in [
        ("A(a!1).A(a!1)", "A(a!1).A(a!2)"),
        ("A(a) + A(a)", "A(a) + A(b)"),
        ("A(a) + A(a)", "A(a) + R(r)"),
        ("494.095", "1e308"),
        ("onRate3Dka = 494.095", "onRate3DMacro = 304"),
    ] {
        let tmp = prepare("identical");
        fs::copy("tests/fixtures/pair/R.mol", tmp.0.join("R.mol")).unwrap();
        tmp.replace("short.inp", old, new);
        if new.contains("Macro") {
            tmp.replace("short.inp", "offRatekb", "offRateMacro");
        }
        assert!(
            !tmp.cmd()
                .args(["-f", "short.inp"])
                .output()
                .unwrap()
                .status
                .success(),
            "{new}"
        );
        assert!(!tmp.0.join("DATA").exists());
    }
}

#[test]
fn impossible_placement_has_a_limit() {
    let tmp = prepare("identical");
    tmp.replace("short.inp", "939.993", "1");
    let model = Model::load(tmp.input()).unwrap();
    assert!(Simulation::new(&model, 1)
        .err()
        .unwrap()
        .contains("50 passes"));
}

#[test]
fn partial_coordinates_pin_only_supplied_points() {
    let tmp = prepare("identical");
    let model = Model::load(tmp.input()).unwrap();
    let centers = |sim: &Simulation<'_>| {
        sim.snapshot()
            .lines()
            .skip(3)
            .take(2)
            .map(|line| {
                let mut fields = line.split_whitespace().skip(2);
                std::array::from_fn::<_, 3, _>(|_| fields.next().unwrap().parse::<f64>().unwrap())
            })
            .collect::<Vec<_>>()
    };
    let original = centers(&Simulation::new(&model, 123).unwrap());
    let [x, y, z] = original[1];
    let file = tmp.0.join("partial.txt");
    fs::write(
        &file,
        format!("ATOM      1 COM    A     1    {x:8.3}{y:8.3}{z:8.3}\n"),
    )
    .unwrap();
    let sim = Simulation::with_coordinates(&model, 123, file).unwrap();
    let placed = centers(&sim);
    assert_eq!(placed[0], original[1].map(|v| (v * 1000.).round() / 1000.));
    assert_ne!(placed[1], original[1]);
    assert!(!sim.has_site_overlap(2.).unwrap());
}
