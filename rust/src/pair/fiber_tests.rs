use super::fiber::PairKernel1D;
use crate::{checksum, Model, Simulation};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 5e-12 * b.abs().max(1.), "{a} vs {b}");
}

#[test]
fn fiber_cpp_kernel() {
    let mut negative = 0;
    let rows = include_str!("../../tests/fixtures/fiber/kernel.tsv")
        .lines()
        .skip(1);
    let old = include_str!("../../tests/fixtures/fiber/original.tsv")
        .lines()
        .skip(1);
    assert_eq!(rows.clone().count(), 192);
    assert_eq!(old.clone().count(), 192);
    for (new, old) in rows.zip(old) {
        let v: Vec<f64> = new.split_whitespace().map(|s| s.parse().unwrap()).collect();
        let [d, dt, sigma, ka, a, b, p, q, r] = v.try_into().unwrap();
        let k = PairKernel1D::new(d, dt, sigma, ka).unwrap();
        close(k.association(a).unwrap(), p);
        close(k.association(b).unwrap(), q);
        close(k.density_ratio(a, b, 1. - p).unwrap(), r);
        let (input, before) = old.rsplit_once('\t').unwrap();
        assert_eq!(input, new.rsplit_once('\t').unwrap().0);
        if sigma > 0. {
            assert_eq!(new, old);
        }
        if before.parse::<f64>().unwrap() < 0. {
            negative += 1;
        }
        assert!(r > 0.);
    }
    assert_eq!(negative, 13);
}

#[test]
fn fiber_full_line_survival() {
    // Integrate the two signed half-lines independently of passocF.
    // The image subtracted from the direct Gaussian is even in x.
    let k = PairKernel1D::new(0.25, 1., 0., 4.).unwrap();
    for a in [0., 0.125, 1., 2.] {
        let integrand = |x: f64| {
            let direct = (-(x - a).powi(2)).exp();
            let other = (-(x + a).powi(2)).exp();
            let factor = k.density_ratio(a, x, 1.).unwrap();
            (direct * (2. * factor - 1.) + other) / std::f64::consts::PI.sqrt()
        };
        let n = 4096;
        let h = 10. / n as f64;
        let total = (0..=n)
            .map(|i| {
                let weight = if i == 0 || i == n {
                    1.
                } else if i % 2 == 0 {
                    2.
                } else {
                    4.
                };
                weight * integrand(i as f64 * h)
            })
            .sum::<f64>()
            * h
            / 3.;
        assert!((total + k.association(a).unwrap() - 1.).abs() < 1e-10);
    }
}

#[test]
fn fiber_trajectory() {
    let rows: Vec<_> = include_str!("../../tests/fixtures/fiber/trajectory.tsv")
        .lines()
        .skip(1)
        .collect();
    assert_eq!(rows.len(), 752);
    let mut failures = vec![];
    for trace in rows.chunk_by(|a, b| {
        a.split_whitespace()
            .take(2)
            .eq(b.split_whitespace().take(2))
    }) {
        let mut key = trace[0].split_whitespace();
        let rate = key.next().unwrap();
        let seed = key.next().unwrap().parse().unwrap();
        let file = if rate == "1" { "model" } else { rate };
        let model = Model::load(format!("tests/fixtures/fiber/{file}.inp")).unwrap();
        let mut sim =
            Simulation::with_coordinates(&model, seed, "tests/fixtures/fiber/contact.txt").unwrap();
        let mut old = None;
        let mut restored = None;
        let mut prev_step = 0;
        for line in trace {
            let v: Vec<_> = line.split_whitespace().collect();
            let num = |i: usize| v[i].parse::<f64>().unwrap();
            let step = v[2].parse::<u64>().unwrap();
            if v[7] != "-" {
                let k = PairKernel1D::new(40., 0.1, 2., num(8)).unwrap();
                if step != prev_step + 1 {
                    old = None;
                }
                let e = k.encounter(num(7), old).unwrap().unwrap();
                close(e.weight(), num(9));
                close(k.association(num(7)).unwrap(), num(10));
                old = Some(e);
                prev_step = step;
            }
            sim.step().unwrap();
            if step == 1 {
                let path =
                    std::env::temp_dir().join(format!("nerdss-fiber-{}.rsdat", std::process::id()));
                let text = sim.snapshot();
                assert!(text.starts_with("NERDSS-RS 4 "));
                std::fs::write(&path, &text).unwrap();
                restored = Some(Simulation::restore(&model, &path).unwrap());
                std::fs::remove_file(path).unwrap();
            } else {
                restored.as_mut().unwrap().step().unwrap();
            }
            assert_eq!(restored.as_ref().unwrap().snapshot(), sim.snapshot());
            assert_eq!(step, sim.iteration());
            let x = sim.particles[0].center;
            let y = sim.particles[1].center;
            assert_eq!(x[1..], [0.; 2]);
            assert_eq!(y[1..], [0.; 2]);
            let digest = checksum(&sim.rng.gsl_bytes()[..4996]);
            if (x[0] - num(3)).abs() > 5.01e-7
                || (y[0] - num(4)).abs() > 5.01e-7
                || sim.links().count() != v[11].parse::<usize>().unwrap()
                || digest != v[6].parse::<u64>().unwrap()
            {
                failures.push(format!(
                    "{line} actual {x:?} {y:?} cursor {} hash {digest}",
                    sim.rng.next
                ));
                break;
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn fiber_simultaneous_release_does_not_nudge_into_neighbor() {
    let model = Model::load("tests/fixtures/fiber/chain.inp").unwrap();
    let mut sim =
        Simulation::with_coordinates(&model, 1, "tests/fixtures/fiber/chain.txt").unwrap();
    sim.step().unwrap();
    assert_eq!(sim.links().count(), 2);
    sim.step().unwrap();
    assert_eq!(sim.links().count(), 0);
    sim.validate_pairs().unwrap();
    // The outer A moves away from R. The inner A is already tangent to
    // another R on its left and must stay at the exact pre-release x.
    let x: Vec<_> = sim.particles.iter().map(|p| p.center[0]).collect();
    assert_eq!(x, [-3. - 1e-9, 1., -1., 3.]);
    for i in 0..2 {
        for j in 2..4 {
            assert!((x[i] - x[j]).abs() >= 2.);
        }
    }
    for _ in 2..model.last_iteration() {
        sim.step().unwrap();
        sim.validate_pairs().unwrap();
    }
}

#[test]
fn fiber_bulk_sweep_defers_to_the_3d_partner() {
    let root = std::path::Path::new("tests/fixtures/fiber/bulk-A");
    let model = Model::load(root.join("release.inp")).unwrap();
    let mut sim = Simulation::with_coordinates(&model, 17, root.join("contact.txt")).unwrap();
    sim.step().unwrap();
    assert_eq!(sim.rng.next, 38);
    for (p, coords) in sim
        .particles
        .iter()
        .zip([[0.583626, 0., 0.], [0.759264, -1.311797, 3.729507]])
    {
        for (actual, reference) in p.center.into_iter().zip(coords) {
            assert!((actual - reference).abs() <= 5.01e-7);
        }
    }
}

#[test]
fn fiber_bulk_keeps_the_transverse_axes_fixed_while_bound() {
    for kind in ["A", "R"] {
        let root = std::path::PathBuf::from(format!("tests/fixtures/fiber/bulk-{kind}"));
        let model = Model::load(root.join("release.inp")).unwrap();
        assert!(!model.is_planar());
        let mut bound = 0;
        let mut detached = 0;
        for seed in [1, 17, 123, 832] {
            let mut sim =
                Simulation::with_coordinates(&model, seed, root.join("contact.txt")).unwrap();
            for _ in 0..64 {
                let before = sim.links().count();
                sim.step().unwrap();
                let after = sim.links().count();
                if after > 0 {
                    bound += 1;
                }
                if before > after {
                    detached += 1;
                }
                let fiber = usize::from(kind == "R");
                assert_eq!(sim.particles[fiber].center[1..], [0., 0.]);
                sim.validate_pairs().unwrap();
            }
        }
        assert!(bound > 0 && detached > 0);
    }
}

#[test]
fn saturated_axial_threshold_only_applies_to_a_live_selection() {
    let k = PairKernel1D::new(40., 0.1, 2., 988.19 / (16. * std::f64::consts::PI)).unwrap();
    let old = k.weighted(3.0123028957341793, 1.7338242924415181).unwrap();
    let r = 2.5787083348437436;
    assert!(k.encounter(r, Some(old)).is_err());
    let now = super::Kernel::Fiber(k)
        .selection_encounter(r, Some(old))
        .unwrap()
        .unwrap();
    close(now.weight(), 2.868773540835638);
    assert_eq!(now.probability(), 1.);
    assert!(k.weighted(r, now.weight()).is_err());
    assert!(k.advance(r, Some(now), true).is_err());
}
