//! In-process timings on a PBS compute node. See rust/pbs/threads.pbs.
use nerdss_rs::{Model, Simulation};
use nerdss_rs_rayon::Pool;
use std::{env, fs, io::Write, sync::Arc, time::Instant};

fn main() -> Result<(), String> {
    let mode = env::args()
        .nth(1)
        .ok_or("expected serial or a thread count")?;
    let mut model = Model::load("large.inp")?;
    if mode != "serial" {
        let width = mode.parse().map_err(|_| "bad thread count")?;
        model = model.with_workers(Arc::new(Pool::new(width)?));
    }
    let mut sim = Simulation::new(&model, 123)?;
    let mut out = std::io::BufWriter::new(fs::File::create(format!("{mode}.pairs")).unwrap());
    // Warm both paths. Measure five consecutive blocks, excluding all output.
    for block in 0..=5 {
        let start = Instant::now();
        for _ in 0..8 {
            sim.step()?;
        }
        let motion = start.elapsed().as_secs_f64();
        let start = Instant::now();
        let pairs = sim.nearby_sites(40.)?;
        let search = start.elapsed().as_secs_f64();
        if block > 0 {
            println!(
                "{mode}\t{block}\t{}\t{}\t{motion:.9}\t{search:.9}",
                sim.population(),
                pairs.len()
            );
        }
        out.write_all(&(pairs.len() as u64).to_le_bytes()).unwrap();
        for pair in pairs {
            for x in [
                pair.a.particle.0,
                pair.a.site as u64,
                pair.b.particle.0,
                pair.b.site as u64,
                pair.distance.to_bits(),
            ] {
                out.write_all(&x.to_le_bytes()).unwrap();
            }
        }
    }
    out.flush().unwrap();
    fs::write(format!("{mode}.rsdat"), sim.snapshot()).unwrap();
    Ok(())
}
