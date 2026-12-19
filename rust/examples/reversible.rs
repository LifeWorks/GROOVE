//! Single PBS shard for the reversible multi-anchor turnover control.
use nerdss_rs::{Model, Simulation};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
};

fn main() {
    let shard: u32 = env::args().nth(1).unwrap().parse().unwrap();
    let model = Model::load("model.inp")
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    for seed in (1 + shard..=64).step_by(4) {
        let mut sim = Simulation::with_coordinates(&model, seed, "start.txt").unwrap();
        let mut live = BTreeSet::from([0_u64]);
        let mut bound = BTreeMap::<u64, u64>::new();
        let mut cursor = 1;
        let (mut births, mut deaths, mut eligible, mut exposure, mut occupied) = (0, 0, 0, 0, 0);
        let (mut first, mut releases, mut duration, mut with_bonds, mut turnover, mut peak) =
            (0, 0, 0, 0, 0, 1);
        let mut simultaneous = [false; 3];
        let mut resume = None;
        let mut prev = sim.snapshot();
        for step in 1..=10000 {
            let linked: BTreeSet<_> = sim
                .links()
                .flat_map(|(a, b)| [a.particle.0, b.particle.0])
                .collect();
            let free: BTreeSet<_> = live
                .iter()
                .filter(|id| !linked.contains(id) && !bound.contains_key(id))
                .copied()
                .collect();
            eligible += free.len();
            sim.step()
                .unwrap_or_else(|e| panic!("seed {seed} step {step}: {e}"));
            let now: BTreeSet<_> = sim.particle_ids().map(|id| id.0).collect();
            let lost = live.difference(&now).count();
            assert!(live.difference(&now).all(|id| free.contains(id)));
            let added = now.difference(&live).count();
            assert!(now
                .difference(&live)
                .copied()
                .eq(cursor..cursor + added as u64));
            cursor += added as u64;
            births += added;
            deaths += lost;
            let prior = releases;
            let snapshot = sim.snapshot();
            assert!(snapshot.starts_with("NERDSS-RS 15 "));
            let mut rows = snapshot
                .lines()
                .skip(3 + sim.population() + sim.links().count());
            let mut anchors = 0;
            let mut sizes = BTreeMap::new();
            for id in sim.particle_ids() {
                *sizes.entry(sim.complex_id(id).unwrap()).or_insert(0) += 1;
                let n: usize = rows
                    .next()
                    .unwrap()
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .parse()
                    .unwrap();
                anchors += n;
                if n > 0 {
                    if first == 0 {
                        first = step;
                    }
                    bound.entry(id.0).or_insert(step);
                } else if let Some(start) = bound.remove(&id.0) {
                    if releases == 0 {
                        fs::write(format!("release-{seed}-{step}-before.rsdat"), &prev).unwrap();
                        fs::write(format!("release-{seed}-{step}-after.rsdat"), &snapshot).unwrap();
                    }
                    releases += 1;
                    duration += step - start;
                }
            }
            assert_eq!(anchors, sim.surface_bound());
            assert_eq!(sim.surface_free(), Some(9000 - anchors));
            occupied += bound.len();
            exposure += now.len();
            peak = peak.max(sizes.values().copied().max().unwrap_or(0));
            if !linked.is_empty() {
                with_bonds += 1;
                if added + lost > 0 {
                    if turnover == 0 {
                        fs::write(format!("event-{seed}-{step}-before.rsdat"), &prev).unwrap();
                        fs::write(format!("event-{seed}-{step}-after.rsdat"), &snapshot).unwrap();
                    }
                    turnover += 1;
                }
            }
            if added > 0 && lost > 0 {
                for (index, (name, eligible)) in [
                    ("linked", !linked.is_empty()),
                    ("release_edit", releases > prior),
                    ("trimer", sizes.values().any(|&v| v >= 3)),
                ]
                .into_iter()
                .enumerate()
                {
                    if eligible && !simultaneous[index] {
                        fs::write(format!("{name}-{seed}-{step}-before.rsdat"), &prev).unwrap();
                        fs::write(format!("{name}-{seed}-{step}-after.rsdat"), &snapshot).unwrap();
                        simultaneous[index] = true;
                    }
                }
            }
            if step == 5000 {
                fs::write("mid.rsdat", &snapshot).unwrap();
                resume = Some(Simulation::restore(&model, "mid.rsdat").unwrap());
            } else if let Some(other) = &mut resume {
                other.step().unwrap();
                assert!(other.snapshot() == snapshot, "divergence at {seed}/{step}");
            }
            prev = snapshot;
            live = now;
        }
        assert_eq!(live.len() + deaths, 1 + births);
        println!("{seed}\t{births}\t{deaths}\t{eligible}\t{first}\t{releases}\t{duration}\t{}\t{occupied}\t{exposure}\t{with_bonds}\t{turnover}\t{peak}",bound.len());
    }
}
