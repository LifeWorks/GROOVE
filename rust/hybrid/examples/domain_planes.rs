//! P11. Free and bound displacement on the plane and across dimensions.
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
type Sample = [f64; 5];

fn observe(row: &mut Sample, model: &Model, id: u64, p: [f64; 3], free_final: bool) -> Result<()> {
    let soluble = id == 0 && model.is_mixed();
    if !soluble && p[2] != -100. {
        return Err("point left the plane".into());
    }
    if free_final {
        let (x, d) = if id == 0 { (-50., 1.331) } else { (50., 0.778) };
        let n = if soluble { 3. } else { 2. };
        let dz = if soluble { p[2] } else { 0. };
        row[id as usize] = ((p[0] - x).powi(2) + p[1].powi(2) + dz.powi(2)) / (2. * n * d);
    }
    Ok(())
}

fn bound(row: &mut Sample, t: usize, a: [f64; 3], b: [f64; 3]) {
    row[2] += (1u32 << t) as f64;
    if t == 9 {
        row[4] = ((a[0] + b[0]).powi(2) + (a[1] + b[1]).powi(2)) * 0.25;
    }
}

fn control(model: &Model, folder: &Path, seed: u32) -> Result<Sample> {
    let mut row = [0.; 5];
    for (free, file) in [(true, "far.txt"), (false, "contact.txt")] {
        let mut sim = Simulation::with_coordinates(model, seed, folder.join(file))?;
        for t in 0..10 {
            sim.step()?;
            let mut centers = [[0.; 3]; 2];
            for (id, p) in sim.particle_centers() {
                observe(&mut row, model, id.0, p, free && t == 9)?;
                centers[id.0 as usize] = p;
            }
            if sim.complex_count() == 1 {
                if free {
                    return Err("free control formed a dimer".into());
                }
                bound(&mut row, t, centers[0], centers[1]);
            }
        }
        if !free {
            row[3] = sim.association_count() as f64;
        }
    }
    Ok(row)
}

fn trial(
    team: &mut dyn Exchange,
    model: &Model,
    folder: &Path,
    scratch: &Path,
    seed: u32,
) -> Result<Sample> {
    let n = team.size();
    let mut row = [0.; 5];
    for (free, file) in [(true, "far.txt"), (false, "contact.txt")] {
        let mut sim = Dynamics::start(model, seed, Some(&folder.join(file)), [n, 1, 1], team)?;
        for t in 0..10 {
            row[3] += sim.advance(team)?.associations as f64;
            for group in sim.domain().owned() {
                for p in group.members() {
                    observe(&mut row, model, p.id, p.position, free && t == 9)?;
                }
                if let [a, b] = group.members() {
                    if free {
                        return Err("free distributed control formed a dimer".into());
                    }
                    bound(&mut row, t, a.position, b.position);
                }
            }
            if n == 4 && t == 4 {
                let dir = scratch.join(format!("restart-{seed}-{file}"));
                sim.save(team, &dir)?;
                sim = Dynamics::resume(model, &dir.join("manifest"), [2, 1, 2], team)?;
                if team.rank() == 0 {
                    std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
                }
            }
        }
    }
    let bytes: Vec<_> = row.into_iter().flat_map(f64::to_le_bytes).collect();
    let mut total = [0.; 5];
    for packet in team.gather(&bytes)? {
        if packet.len() != bytes.len() {
            return Err("missing plane measurements".into());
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
    let serial = Model::load(folder.join("planes.inp"))?;
    let mut model = Model::load(folder.join("planes.inp"))?;
    if team.size() == 2 {
        model = model.with_workers(nerdss_rs_rayon::Pool::configured()?);
    }
    let mut table = BufWriter::new(std::io::stdout().lock());
    for seed in 20001..=28192 {
        let distributed = trial(team, &model, folder, scratch, seed)
            .map_err(|e| format!("distributed seed {seed}: {e}"))?;
        if team.rank() == 0 {
            let serial =
                control(&serial, folder, seed).map_err(|e| format!("serial seed {seed}: {e}"))?;
            let fields = serial
                .into_iter()
                .chain(distributed)
                .map(|v| v.to_string())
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
