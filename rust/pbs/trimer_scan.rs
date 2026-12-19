// Built only by trimer_scan.pbs against its private diagnostic library.
use nerdss_rs::{Model, Simulation, TRIMER};
use std::{env, fs, sync::atomic::Ordering};

fn main() {
    let model = Model::load("model.inp")
        .unwrap()
        .with_serial_neighbors()
        .unwrap();
    let mut sim = Simulation::restore(&model, "block.rsdat").unwrap();
    let targets: Vec<u64> = env::args().skip(1).map(|s| s.parse().unwrap()).collect();
    for target in targets {
        while sim.iteration() + 1 < target {
            sim.step().unwrap();
        }
        assert_eq!(sim.iteration() + 1, target);
        let mut seen = [0usize; 2];
        for branch in 0..1024 {
            let mut next = sim.clone();
            if branch > 0 {
                next.fork_motion(branch);
            }
            TRIMER.store(0, Ordering::Relaxed);
            next.step().unwrap();
            let width = TRIMER.load(Ordering::Relaxed);
            if width == 0 {
                continue;
            }
            let index = usize::from(width == 31);
            seen[index] += 1;
            if seen[index] != 1 {
                continue;
            }
            let name = format!("{target}-{branch}-{width}");
            let mut before = sim.clone();
            if branch > 0 {
                before.fork_motion(branch);
            }
            fs::write(format!("{name}-before.rsdat"), before.snapshot()).unwrap();
            fs::write(format!("{name}-after.rsdat"), next.snapshot()).unwrap();
            let mut replay = Simulation::restore(&model, format!("{name}-before.rsdat")).unwrap();
            TRIMER.store(0, Ordering::Relaxed);
            replay.step().unwrap();
            assert_eq!(TRIMER.load(Ordering::Relaxed), width);
            assert!(next.snapshot() == replay.snapshot());
            println!("hit\t{target}\t{branch}\t{width}");
        }
        println!("sum\t{target}\t{}\t{}", seen[0], seen[1]);
        sim.step().unwrap();
    }
}
