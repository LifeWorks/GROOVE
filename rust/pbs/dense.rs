//! Compiled in the private PBS source tree alongside the diagnostic counters.
use nerdss_rs::{Model, Simulation, FLAGS};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    sync::atomic::Ordering::Relaxed,
};

fn main() {
    let seed: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let model = Model::load("model.inp")
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut s = Simulation::with_coordinates(&model, seed, "start.txt").unwrap();
    let mut saved = BTreeSet::new();
    let mut next = 1;
    let mut stats = BTreeMap::new();
    let mut maximum = 0;
    for t in 1..=model.last_iteration() {
        let pre = s.clone();
        let ids: BTreeSet<_> = pre.particle_ids().collect();
        let old: BTreeSet<_> = pre.links().collect();
        let anchored: BTreeSet<_> = pre.multi_anchor_endpoints().map(|p| p.particle).collect();
        FLAGS.store(0, Relaxed);
        s.step()
            .unwrap_or_else(|e| panic!("seed {seed} step {t} {e}"));
        let flags = FLAGS.load(Relaxed);
        maximum = maximum.max(s.population());
        let now: BTreeSet<_> = s.particle_ids().collect();
        let births = now.difference(&ids).count() as u64;
        let deaths = ids.difference(&now).count();
        assert!(now.difference(&ids).map(|i| i.0).eq(next..next + births));
        next += births;
        assert!(ids.difference(&now).all(|i| !anchored.contains(i)
            && !old
                .iter()
                .any(|(a, b)| a.particle == *i || b.particle == *i)));
        let edges: BTreeSet<_> = s.links().collect();
        let mut loops = 0;
        let mut opened = false;
        if old.len() + pre.complex_count() >= pre.population() + 2 {
            let mut components = BTreeMap::new();
            for &(a, _) in &old {
                let group = pre.complex_id(a.particle).unwrap();
                components
                    .entry(group)
                    .or_insert((0usize, BTreeSet::new()))
                    .0 += 1;
            }
            for &(a, b) in &old {
                let group = pre.complex_id(a.particle).unwrap();
                components
                    .get_mut(&group)
                    .unwrap()
                    .1
                    .extend([a.particle, b.particle]);
            }
            for (n, vertices) in components.values() {
                if *n <= vertices.len() {
                    continue;
                }
                loops = loops.max(n + 1 - vertices.len());
                for &(a, b) in old.difference(&edges) {
                    if !vertices.contains(&a.particle) {
                        continue;
                    }
                    let mut reach = BTreeSet::from([a.particle]);
                    loop {
                        let before = reach.len();
                        for &(u, v) in old.intersection(&edges) {
                            if reach.contains(&u.particle) || reach.contains(&v.particle) {
                                reach.extend([u.particle, v.particle]);
                            }
                        }
                        if before == reach.len() {
                            break;
                        }
                    }
                    opened |= reach.contains(&b.particle);
                }
            }
        }
        if flags & 1 != 0 {
            assert!(old == edges);
            assert!(pre.multi_anchor_endpoints().eq(s.multi_anchor_endpoints()));
        }
        let key = (births > 0, deaths > 0, flags, loops, opened);
        *stats.entry(key).or_insert(0usize) += 1;
        let special = (flags & 7 != 0 || loops >= 2) && saved.insert(key);
        if special || t % 1000 == 0 {
            fs::write("before.rsdat", pre.snapshot()).unwrap();
            let mut r = Simulation::restore(&model, "before.rsdat").unwrap();
            assert!(pre.snapshot() == r.snapshot());
            FLAGS.store(0, Relaxed);
            r.step().unwrap();
            assert_eq!(FLAGS.load(Relaxed), flags);
            assert!(r.snapshot() == s.snapshot());
            fs::write("after.rsdat", s.snapshot()).unwrap();
            assert!(
                Simulation::restore(&model, "after.rsdat")
                    .unwrap()
                    .snapshot()
                    == s.snapshot()
            );
            if special {
                for side in ["before", "after"] {
                    fs::copy(format!("{side}.rsdat"), format!("{t}-{side}.rsdat")).unwrap();
                }
                println!(
                    "hit {seed} {t} {births} {deaths} {flags} {loops} {}",
                    opened as u8
                );
            }
        }
    }
    for ((birth, death, flags, loops, opened), n) in stats {
        println!(
            "bin {seed} {} {} {flags} {loops} {} {n}",
            birth as u8, death as u8, opened as u8
        );
    }
    println!("end {seed} {} {next} {maximum}", s.iteration());
}
