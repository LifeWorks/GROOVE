//! P11 free surface displacement. Keep the two sample times separate.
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
type Sample = [f64; 4];

fn observe(row: &mut Sample, step: usize, p: [f64; 3]) -> Result<()> {
    if p[2] != -100. {
        return Err("free R left the plane".into());
    }
    if step == 5 {
        row[..2].copy_from_slice(&p[..2]);
    } else if step == 10 {
        row[2..].copy_from_slice(&p[..2]);
    }
    Ok(())
}

fn control(model: &Model, coords: &Path, seed: u32) -> Result<Sample> {
    let mut run = Simulation::with_coordinates(model, seed, coords)?;
    let mut row = [0.; 4];
    for t in 1..=10 {
        run.step()?;
        if run.complex_count() != 2 || run.association_count() != 0 {
            return Err("capture in serial free control".into());
        }
        let p = run
            .particle_centers()
            .find(|(id, _)| id.0 == 1)
            .ok_or("missing R in serial control")?
            .1;
        observe(&mut row, t, p)?;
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
    let mut row = [0.; 4];
    let mut run = Dynamics::start(model, seed, Some(coords), [n, 1, 1], team)?;
    let mut ownership = 0u64;
    for t in 1..=10 {
        if run.advance(team)?.associations != 0 {
            return Err("distributed free control reacted".into());
        }
        for g in run.domain().owned() {
            let [p] = g.members() else {
                return Err("unexpected dimer".into());
            };
            if p.id == 1 {
                ownership += 1 << (4 * (t - 1));
                observe(&mut row, t, p.position)?;
            }
        }
        if n == 4 && t == 5 {
            let dir = scratch.join(format!("sample-{seed}"));
            run.save(team, &dir)?;
            run = Dynamics::resume(model, &dir.join("manifest"), [2, 1, 2], team)?;
            if team.rank() == 0 {
                std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
            }
        }
    }
    let mut total = [0.; 4];
    let mut visits = 0;
    let mut packet = ownership.to_le_bytes().to_vec();
    packet.extend(row.into_iter().flat_map(f64::to_le_bytes));
    for data in team.gather(&packet)? {
        if data.len() != packet.len() {
            return Err("incomplete lateral observations".into());
        }
        visits += u64::from_le_bytes(data[..8].try_into().unwrap());
        for (sum, word) in total.iter_mut().zip(data[8..].as_chunks::<8>().0) {
            *sum += f64::from_le_bytes(*word);
        }
    }
    if visits != 0x0011_1111_1111 {
        return Err("expected one R owner per update".into());
    }
    Ok(total)
}

fn experiment(team: &mut dyn Exchange) -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let dir = Path::new(&args[1]);
    let scratch = Path::new(&args[2]);
    let input = dir.join("planes.inp");
    let coords = dir.join("far.txt");
    let serial = Model::load(&input)?;
    let mut model = Model::load(&input)?;
    if team.size() == 2 {
        model = model.with_workers(nerdss_rs_rayon::Pool::configured()?);
    }
    let mut table = BufWriter::new(std::io::stdout().lock());
    for seed in 100001..=165536 {
        let sample = trial(team, &model, &coords, scratch, seed)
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
