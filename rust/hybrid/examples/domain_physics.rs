//! P11. Serial controls live only on rank zero, outside the distributed step.
#[path = "../../mpi/src/transport.rs"]
mod transport;
use nerdss_rs::{
    distributed::{space::Dynamics, Exchange},
    Model, Simulation,
};
use std::{
    io::{BufWriter, Write},
    path::Path,
};
type Result<T> = std::result::Result<T, String>;

fn squared(id: u64, [x, y, z]: [f64; 3]) -> f64 {
    (x - if id == 0 { -100. } else { 100. }).powi(2) + y * y + z * z
}
fn control(model: &Model, folder: &Path, seed: u32) -> Result<[f64; 5]> {
    let mut free = Simulation::with_coordinates(model, seed, folder.join("far.txt"))?;
    let mut pair = Simulation::with_coordinates(model, seed, folder.join("contact.txt"))?;
    let mut row = [0.; 5];
    for t in 1..=10 {
        free.step()?;
        pair.step()?;
        let bound = (2 - pair.complex_count()) as f64;
        if t == 1 {
            row[1] = bound;
        }
        row[2] += bound;
        row[4] = bound;
    }
    if free.complex_count() != 2 {
        return Err("diffusion control bound".into());
    }
    row[0] = free
        .particle_centers()
        .map(|(id, p)| squared(id.0, p))
        .sum::<f64>()
        / 240.;
    row[3] = pair.association_count() as f64;
    Ok(row)
}

fn trial(
    team: &mut dyn Exchange,
    model: &Model,
    folder: &Path,
    scratch: &Path,
    seed: u32,
) -> Result<[f64; 5]> {
    let n = team.size();
    let mut row = [0.; 5];
    for (case, file) in ["far.txt", "contact.txt"].into_iter().enumerate() {
        let mut run = Dynamics::start(model, seed, Some(&folder.join(file)), [n, 1, 1], team)?;
        for t in 1..=10 {
            let e = run.advance(team)?;
            if case == 1 {
                let bound = run
                    .domain()
                    .owned()
                    .filter(|g| g.members().len() == 2)
                    .count() as f64;
                if t == 1 {
                    row[1] = bound;
                }
                row[2] += bound;
                row[3] += e.associations as f64;
                row[4] = bound;
            }
            if n == 4 && t == 5 {
                let dir = scratch.join(format!("{seed}-{case}"));
                run.save(team, &dir)?;
                run = Dynamics::resume(model, &dir.join("manifest"), [2, 2, 1], team)?;
                // Resume ends with collective halo refresh, after all readers finish.
                if team.rank() == 0 {
                    std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
                }
            }
        }
        if case == 0 {
            for g in run.domain().owned() {
                if g.members().len() != 1 {
                    return Err("unexpected capture in diffusion control".into());
                }
                row[0] += squared(g.id(), g.anchor());
            }
        }
    }
    let bytes: Vec<_> = row.into_iter().flat_map(f64::to_le_bytes).collect();
    let mut total = [0.; 5];
    for packet in team.gather(&bytes)? {
        if packet.len() != 40 {
            return Err("missing observables".into());
        }
        for (sum, f) in total.iter_mut().zip(packet.chunks_exact(8)) {
            *sum += f64::from_le_bytes(f.try_into().unwrap());
        }
    }
    total[0] /= 240.;
    Ok(total)
}

fn experiment(team: &mut dyn Exchange) -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let folder = Path::new(&args[1]);
    let scratch = Path::new(&args[2]);
    let path = folder.join("physics.inp");
    let serial = Model::load(&path)?;
    let mut model = Model::load(&path)?;
    if team.size() == 2 {
        model = model.with_workers(nerdss_rs_rayon::Pool::configured()?);
    }
    let mut table = BufWriter::new(std::io::stdout().lock());
    for seed in 1..=4096 {
        let distributed = trial(team, &model, folder, scratch, seed)?;
        if team.rank() == 0 {
            let serial = control(&serial, folder, seed)?;
            let values = serial
                .into_iter()
                .chain(distributed)
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join("\t");
            writeln!(table, "{seed}\t{values}").map_err(|e| e.to_string())?;
        }
    }
    table.flush().map_err(|e| e.to_string())
}
fn main() -> Result<()> {
    transport::run(true, |team| experiment(team))
}
