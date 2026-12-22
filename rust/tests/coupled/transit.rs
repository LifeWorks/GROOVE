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
fn transit_requires_matching_positions_and_retains_the_selected_site() {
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
    assert!(Model::load(tmp.input()).is_err());
}
