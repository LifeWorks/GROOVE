//! P11. Ten-step occupancy and final dimer motion on each paired seed.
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
type Sample = [f64; 6];

fn pose(row: &mut Sample, a: [f64; 3], b: [f64; 3]) -> Result<()> {
    let mut squared = 0.;
    for k in 0..3 {
        let d = b[k] - a[k];
        squared += d * d;
        row[2 + k] = d / 2.;
        row[5] += ((a[k] + b[k]) * 0.5).powi(2) / 54.;
    }
    if !squared.is_finite() || (squared.sqrt() - 2.).abs() >= 1e-9 {
        return Err("incorrect final bond length".into());
    }
    Ok(())
}

fn control(model: &Model, coords: &Path, seed: u32) -> Result<Sample> {
    let mut sim = Simulation::with_coordinates(model, seed, coords)?;
    let mut row = [0.; 6];
    for t in 0..10 {
        sim.step()?;
        if sim.complex_count() == 1 {
            row[0] += (1u32 << t) as f64;
        }
    }
    row[1] = sim.association_count() as f64;
    if sim.complex_count() == 1 {
        let mut centers = [[0.; 3]; 2];
        for (id, p) in sim.particle_centers() {
            centers[id.0 as usize] = p;
        }
        pose(&mut row, centers[0], centers[1])?;
    }
    Ok(row)
}

fn trial(
    team: &mut dyn Exchange,
    model: &Model,
    coords: &Path,
    scratch: &Path,
    seed: u32,
) -> Result<Sample> {
    let n = team.size();
    let mut sim = Dynamics::start(model, seed, Some(coords), [n, 1, 1], team)?;
    let mut row = [0.; 6];
    for t in 0..10 {
        row[1] += sim.advance(team)?.associations as f64;
        for g in sim.domain().owned() {
            if let [a, b] = g.members() {
                row[0] += (1u32 << t) as f64;
                if t == 9 {
                    pose(&mut row, a.position, b.position)?;
                }
            }
        }
        if n == 4 && t == 4 {
            let dir = scratch.join(format!("checkpoint-{seed}"));
            sim.save(team, &dir)?;
            sim = Dynamics::resume(model, &dir.join("manifest"), [2, 2, 1], team)?;
            if team.rank() == 0 {
                std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
            }
        }
    }
    let bytes: Vec<_> = row.into_iter().flat_map(f64::to_le_bytes).collect();
    let mut total = [0.; 6];
    for packet in team.gather(&bytes)? {
        if packet.len() != bytes.len() {
            return Err("missing dimer measurements".into());
        }
        for (sum, field) in total.iter_mut().zip(packet.as_chunks::<8>().0) {
            *sum += f64::from_le_bytes(*field);
        }
    }
    Ok(total)
}

fn experiment(team: &mut dyn Exchange) -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let folder = Path::new(&args[1]);
    let scratch = Path::new(&args[2]);
    let coords = folder.join("contact.txt");
    let serial = Model::load(folder.join("rotation.inp"))?;
    let mut distributed = Model::load(folder.join("rotation.inp"))?;
    if team.size() == 2 {
        distributed = distributed.with_workers(nerdss_rs_rayon::Pool::configured()?);
    }
    let mut table = BufWriter::new(std::io::stdout().lock());
    for seed in 10001..=18192 {
        let sample = trial(team, &distributed, &coords, scratch, seed)
            .map_err(|e| format!("distributed seed {seed}: {e}"))?;
        if team.rank() == 0 {
            let reference =
                control(&serial, &coords, seed).map_err(|e| format!("serial seed {seed}: {e}"))?;
            let fields = reference
                .into_iter()
                .chain(sample)
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join("\t");
            writeln!(table, "{seed}\t{fields}").map_err(|e| e.to_string())?;
        }
    }
    table.flush().map_err(|e| e.to_string())
}

fn main() -> Result<()> {
    transport::run(true, |team| experiment(team))
}
