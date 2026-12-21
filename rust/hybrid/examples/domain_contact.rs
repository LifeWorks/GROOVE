//! P11 single-site state and bond paths. Bit zero records step one.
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

// State and dimer masks followed by the two squared displacements.
type Sample = [u64; 4];

fn displacement(id: u64, [x, y, z]: [f64; 3]) -> u64 {
    let dx = x - if id == 0 { -0.5 } else { 0.5 };
    (dx * dx + y * y + z * z).to_bits()
}

fn control(model: &Model, coords: &Path, seed: u32) -> Result<Sample> {
    let mut sim = Simulation::with_coordinates(model, seed, coords)?;
    let mut row = [0; 4];
    for step in 0..10 {
        sim.step()?;
        let (_, state) = sim
            .particle_states()
            .find(|(id, _)| id.0 == 0)
            .ok_or("missing A")?;
        row[0] |= (state[0] as u64) << step;
        row[1] |= (sim.links().count() as u64) << step;
    }
    for (id, point) in sim.particle_centers() {
        row[2 + id.0 as usize] = displacement(id.0, point);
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
    let mut local = [0u64; 6];
    for step in 0..10 {
        sim.advance(team)?;
        for g in sim.domain().owned() {
            if g.id() == 0 {
                local[0] |= (g.states()[0] as u64) << step;
                local[1] |= u64::from(g.members().len() == 2) << step;
            }
            for p in g.members() {
                local[4 + p.id as usize] |= 1 << step;
                if step == 9 {
                    local[2 + p.id as usize] = displacement(p.id, p.position);
                }
            }
        }
        if n == 4 && step == 4 {
            let dir = scratch.join(format!("checkpoint-{seed}"));
            sim.save(team, &dir)?;
            sim = Dynamics::resume(model, &dir.join("manifest"), [2, 2, 1], team)?;
            if team.rank() == 0 {
                // Delete the files from this single-use local comparison only.
                for i in 0..n {
                    std::fs::remove_file(dir.join(format!("rank-{i}.bin")))
                        .map_err(|e| e.to_string())?;
                }
                std::fs::remove_file(dir.join("manifest")).map_err(|e| e.to_string())?;
                std::fs::remove_dir(dir).map_err(|e| e.to_string())?;
            }
        }
    }
    let bytes: Vec<_> = local.into_iter().flat_map(u64::to_le_bytes).collect();
    let mut total = [0u64; 6];
    for packet in team.gather(&bytes)? {
        if packet.len() != bytes.len() {
            return Err("missing contact measurements".into());
        }
        for (sum, field) in total.iter_mut().zip(packet.as_chunks::<8>().0) {
            let value = u64::from_le_bytes(*field);
            if *sum & value != 0 {
                return Err("multiple owners of one observation".into());
            }
            *sum |= value;
        }
    }
    if total[4..] != [1023, 1023] {
        return Err("missing participant".into());
    }
    Ok([total[0], total[1], total[2], total[3]])
}

fn experiment(team: &mut dyn Exchange) -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let input = Path::new(&args[1]);
    let coords = input.join("coords.txt");
    let scratch = Path::new(&args[2]);
    let mut table = BufWriter::new(std::io::stdout().lock());
    for name in ["L", "H", "Bond"] {
        let file = input.join(format!("{name}.inp"));
        let serial = Model::load(&file)?;
        if serial.last_iteration() != 10 {
            return Err(format!("{name} requires ten updates starting at zero"));
        }
        let mut distributed = Model::load(&file)?;
        if team.size() == 2 {
            distributed = distributed.with_workers(nerdss_rs_rayon::Pool::configured()?);
        }
        for seed in 10001..=18192 {
            let sample = trial(team, &distributed, &coords, scratch, seed)
                .map_err(|e| format!("{name} distributed seed {seed}: {e}"))?;
            if team.rank() == 0 {
                let reference = control(&serial, &coords, seed)
                    .map_err(|e| format!("{name} serial seed {seed}: {e}"))?;
                let fields = reference
                    .into_iter()
                    .chain(sample)
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join("\t");
                writeln!(table, "{name}\t{seed}\t{fields}").map_err(|e| e.to_string())?;
            }
        }
    }
    table.flush().map_err(|e| e.to_string())
}

fn main() -> Result<()> {
    transport::run(true, |team| experiment(team))
}
