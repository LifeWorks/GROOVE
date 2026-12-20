//! Replay naturally opened double rings. Never add a bond or change a rate.
use nerdss_rs::{Model, Simulation};
use std::{collections::BTreeSet, fs};
fn main() {
    let model = Model::load("model.inp")
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut s = Simulation::restore(&model, "start.rsdat").unwrap();
    let mut opened = BTreeSet::new();
    for t in s.iteration() + 1..=model.last_iteration() {
        let old: BTreeSet<_> = s.links().collect();
        let pre = s.clone();
        s.step().unwrap();
        let now: BTreeSet<_> = s.links().collect();
        if old == now {
            continue;
        }
        for &(a, b) in old.symmetric_difference(&now) {
            let added = now.contains(&(a, b));
            let rank = |sim: &Simulation<'_>| {
                let g = sim.complex_id(a.particle).unwrap();
                if Some(g) != sim.complex_id(b.particle) {
                    return None;
                }
                let inside = |p| sim.complex_id(p) == Some(g);
                let v = sim.particle_ids().filter(|&p| inside(p)).count();
                Some(sim.links().filter(|(x, _)| inside(x.particle)).count() + 1 - v)
            };
            let (Some(x), Some(y)) = (rank(&pre), rank(&s)) else {
                continue;
            };
            if x == y {
                continue;
            }
            let closing = added && opened.remove(&(a, b));
            if !added && x >= 2 {
                opened.insert((a, b));
            }
            let tag = if closing {
                "reclose"
            } else if added {
                "close"
            } else {
                "open"
            };
            println!(
                "{t} {tag} {} {} {} {} {x} {y}",
                a.particle.0, a.site, b.particle.0, b.site
            );
            fs::write("pre.rsdat", pre.snapshot()).unwrap();
            let mut replay = Simulation::restore(&model, "pre.rsdat").unwrap();
            replay.step().unwrap();
            assert!(replay.snapshot() == s.snapshot());
            fs::write("after.rsdat", s.snapshot()).unwrap();
            let mut r = Simulation::restore(&model, "after.rsdat").unwrap();
            let mut direct = s.clone();
            for _ in 0..(model.last_iteration() - t).min(4) {
                direct.step().unwrap();
                r.step().unwrap();
                assert!(r.snapshot() == direct.snapshot());
            }
            if closing {
                fs::copy("pre.rsdat", format!("{t}.rsdat")).unwrap();
            }
        }
    }
}
