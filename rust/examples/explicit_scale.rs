//! Measure one step and verify a resumed second step without emitting large trajectories.
//! Run with rust/pbs/explicit_scale.pbs on a compute node.
use nerdss_rs::{Model, Simulation};
use std::{env, fs, path::Path, time::Instant};

fn main() {
    let file = env::args_os()
        .nth(1)
        .expect("supply an explicit plane model");
    let model = Model::load(file).unwrap();
    let start = Instant::now();
    let mut sim = Simulation::new(&model, 123).unwrap();
    let count = sim.population();
    println!("particles={count} initialize={:?}", start.elapsed());
    let step = Instant::now();
    sim.step().unwrap();
    println!("step={:?} links={}", step.elapsed(), sim.links().count());
    let path = Path::new("first.rsdat");
    fs::write(path, sim.snapshot()).unwrap();
    sim.step().unwrap();
    let expected = sim.snapshot();
    drop(sim);
    let mut resumed = Simulation::restore(&model, path).unwrap();
    resumed.step().unwrap();
    assert_eq!(resumed.population(), count);
    assert!(resumed.snapshot() == expected, "split run diverged");
    println!(
        "resume=ok links={} elapsed={:?}",
        resumed.links().count(),
        start.elapsed()
    );
}
