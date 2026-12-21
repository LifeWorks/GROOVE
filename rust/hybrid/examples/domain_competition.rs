//! P11 competing point rules. Store all ten occupancy triples per seed.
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
type Sample = [u64; 31];

fn control(model: &Model, coords: &Path, seed: u32) -> Result<Sample> {
    let mut sim = Simulation::with_coordinates(model, seed, coords)?;
    let mut row = [0; 31];
    for step in 0..10 {
        sim.step()?;
        for (a, b) in sim.links() {
            // IDs 0 and 1 are A, IDs 2 and 3 are R.
            let kind = usize::from(a.particle.0 >= 2) + usize::from(b.particle.0 >= 2);
            row[3 * step + kind] += 1;
        }
    }
    row[30] = sim.association_count();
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
    let mut local = [0u64; 31];
    for step in 0..10 {
        local[30] += sim.advance(team)?.associations;
        for group in sim.domain().owned() {
            if let [a, b] = group.members() {
                local[3 * step + a.kind + b.kind] += 1;
            }
        }
        if n == 4 && step == 4 {
            let dir = scratch.join(format!("checkpoint-{seed}"));
            sim.save(team, &dir)?;
            sim = Dynamics::resume(model, &dir.join("manifest"), [2, 2, 1], team)?;
            if team.rank() == 0 {
                // All ranks have read this disposable local checkpoint.
                std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
            }
        }
    }
    // A single fixed-size observation per rank after the ten updates.
    let mut total = [0u64; 31];
    let bytes: Vec<_> = local.into_iter().flat_map(u64::to_le_bytes).collect();
    for packet in team.gather(&bytes)? {
        if packet.len() != bytes.len() {
            return Err("missing competition measurements".into());
        }
        for (sum, field) in total.iter_mut().zip(packet.chunks_exact(8)) {
            *sum += u64::from_le_bytes(field.try_into().unwrap());
        }
    }
    Ok(total)
}

fn experiment(team: &mut dyn Exchange) -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let input = Path::new(&args[1]).join("distributed_competition.inp");
    let coords = input.with_extension("txt");
    let scratch = Path::new(&args[2]);
    let serial = Model::load(&input)?;
    let mut distributed = Model::load(&input)?;
    if team.size() == 2 {
        distributed = distributed.with_workers(nerdss_rs_rayon::Pool::configured()?);
    }
    let mut table = BufWriter::new(std::io::stdout().lock());
    for seed in 1..=8192 {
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
