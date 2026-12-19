//! PBS-only v15 turnover ensemble. Check every allocation and compare
//! birth and removal totals to their conditional expectations.
use nerdss_rs::{Model, Simulation};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
};

fn ids(items: impl IntoIterator<Item = u64>) -> String {
    items
        .into_iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

fn attached(sim: &Simulation<'_>) -> (BTreeSet<u64>, String) {
    let snapshot = sim.snapshot();
    assert!(snapshot.starts_with("NERDSS-RS 15 "));
    let rows = snapshot
        .lines()
        .skip(3 + sim.population() + sim.links().count());
    let mut occupied = BTreeSet::new();
    let mut links = 0;
    for (id, row) in sim.particle_ids().zip(rows) {
        let count = row
            .split_whitespace()
            .next()
            .unwrap()
            .parse::<usize>()
            .unwrap();
        if count != 0 {
            occupied.insert(id.0);
        }
        links += count;
    }
    assert_eq!(links, sim.surface_bound());
    assert_eq!(sim.surface_free(), Some(9000 - links));
    (occupied, snapshot)
}

fn main() {
    const STEPS: u64 = 4096;
    const SEEDS: u32 = 32;
    let model = Model::load("model.inp")
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    println!(
        "seed\tsteps\tbirths\teligible\tdeaths\tbound_steps\tmixed_steps\tcaptures\tconcurrent\tpeak\tend"
    );
    let (mut births, mut eligible, mut deaths, mut mixed) = (0, 0, 0, 0);
    let mut events = fs::File::create("concurrent.tsv").unwrap();
    writeln!(events, "seed\tstep\tnewly_bound\tborn\tremoved").unwrap();
    let mut distribution = BTreeMap::new();
    for seed in 1..=SEEDS {
        let mut sim = Simulation::with_coordinates(&model, seed, "start.txt").unwrap();
        let mut resume = None;
        let mut cursor = 1;
        let mut counts = [0u64; 7];
        let mut peak = 1;
        let (mut bound, mut previous) = attached(&sim);
        let mut live = BTreeSet::from([0u64]);
        for step in 1..=STEPS {
            let linked = sim
                .links()
                .flat_map(|(a, b)| [a.particle.0, b.particle.0])
                .collect::<BTreeSet<_>>();
            let free = live
                .iter()
                .copied()
                .filter(|id| !bound.contains(id) && !linked.contains(id))
                .collect::<BTreeSet<_>>();
            sim.step().unwrap();
            let now = sim.particle_ids().map(|id| id.0).collect::<BTreeSet<_>>();
            let (next, snapshot) = attached(&sim);
            let added = now.difference(&live).copied().collect::<Vec<_>>();
            let removed = live.difference(&now).copied().collect::<BTreeSet<_>>();
            assert!(removed.is_subset(&free));
            assert!(bound.is_subset(&next), "held contacts are irreversible");
            assert!(added
                .iter()
                .copied()
                .eq(cursor..cursor + added.len() as u64));
            cursor += added.len() as u64;
            let concurrent = next.len() > bound.len() && !removed.is_empty() && !added.is_empty();
            *distribution
                .entry((free.len(), added.len(), removed.len()))
                .or_insert(0_u64) += 1;
            if concurrent {
                fs::write(format!("{seed}-{step}-before.rsdat"), &previous).unwrap();
                fs::write(format!("{seed}-{step}-after.rsdat"), &snapshot).unwrap();
                writeln!(
                    events,
                    "{seed}\t{step}\t{}\t{}\t{}",
                    ids(next.difference(&bound).copied()),
                    ids(added.iter().copied()),
                    ids(removed.iter().copied())
                )
                .unwrap();
            }
            let changes = [
                added.len(),
                free.len(),
                removed.len(),
                usize::from(!next.is_empty()),
                usize::from(!next.is_empty() && !removed.is_empty() && !added.is_empty()),
                next.len() - bound.len(),
                usize::from(concurrent),
            ];
            for (total, n) in counts.iter_mut().zip(changes) {
                *total += n as u64;
            }
            peak = peak.max(now.len());
            live = now;
            bound = next;
            previous = snapshot;
            if step == STEPS / 2 {
                fs::write("mid.rsdat", &previous).unwrap();
                resume = Some(Simulation::restore(&model, "mid.rsdat").unwrap());
            } else if let Some(other) = &mut resume {
                other.step().unwrap();
                assert_eq!(previous, other.snapshot(), "seed {seed}, step {step}");
            }
        }
        let [b, n, d, a, x, c, concurrent] = counts;
        println!(
            "{seed}\t{STEPS}\t{b}\t{n}\t{d}\t{a}\t{x}\t{c}\t{concurrent}\t{peak}\t{}",
            live.len()
        );
        births += b;
        eligible += n;
        deaths += d;
        mixed += concurrent;
    }
    let mut file = fs::File::create("distribution.tsv").unwrap();
    writeln!(file, "eligible\tbirths\tdeaths\tsteps").unwrap();
    for ((eligible, births, deaths), count) in distribution {
        writeln!(file, "{eligible}\t{births}\t{deaths}\t{count}").unwrap();
    }
    let mean: f64 = f64::from(SEEDS) * STEPS as f64 * 0.6022 * 1e9 * 0.0001 * 3e-6;
    let p = -(-0.3_f64).exp_m1();
    assert!((births as f64 - mean).abs() < 6. * mean.sqrt());
    assert!(
        (deaths as f64 - eligible as f64 * p).abs() < 6. * (eligible as f64 * p * (1. - p)).sqrt()
    );
    assert!(mixed > 0);
}
