//! Shared reader and layout checks for the P11 point-pair studies.
use nerdss_rs::{
    distributed::{space::Dynamics, Exchange},
    Model, Simulation,
};
use std::{
    io::{BufWriter, Write},
    path::Path,
};

pub type Result<T> = std::result::Result<T, String>;
pub type Sample<const N: usize = 5> = [f64; N];

pub trait Study<const N: usize = 5> {
    fn observe(
        &self,
        row: &mut Sample<N>,
        model: &Model,
        id: u64,
        p: [f64; 3],
        free_final: bool,
    ) -> Result<()>;
    fn record_final(&self, row: &mut Sample<N>, a: [f64; 3], b: [f64; 3]);

    fn bound(&self, row: &mut Sample<N>, t: usize, a: [f64; 3], b: [f64; 3]) {
        row[2] += (1u32 << t) as f64;
        if t == 9 {
            self.record_final(row, a, b);
        }
    }
}

fn control<const N: usize>(
    study: &impl Study<N>,
    model: &Model,
    folder: &Path,
    seed: u32,
) -> Result<Sample<N>> {
    let mut row = [0.; N];
    for (free, file) in [(true, "far.txt"), (false, "contact.txt")] {
        let mut sim = Simulation::with_coordinates(model, seed, folder.join(file))?;
        for t in 0..10 {
            sim.step()?;
            let mut centers = [[0.; 3]; 2];
            for (id, p) in sim.particle_centers() {
                study.observe(&mut row, model, id.0, p, free && t == 9)?;
                centers[id.0 as usize] = p;
            }
            if sim.complex_count() == 1 {
                if free {
                    return Err("free control formed a dimer".into());
                }
                study.bound(&mut row, t, centers[0], centers[1]);
            }
        }
        if !free {
            row[3] = sim.association_count() as f64;
        }
    }
    Ok(row)
}

fn trial<const N: usize>(
    study: &impl Study<N>,
    team: &mut dyn Exchange,
    model: &Model,
    folder: &Path,
    scratch: &Path,
    seed: u32,
) -> Result<Sample<N>> {
    let n = team.size();
    let mut row = [0.; N];
    for (free, file) in [(true, "far.txt"), (false, "contact.txt")] {
        let mut sim = Dynamics::start(model, seed, Some(&folder.join(file)), [n, 1, 1], team)?;
        for t in 0..10 {
            row[3] += sim.advance(team)?.associations as f64;
            for group in sim.domain().owned() {
                for p in group.members() {
                    study.observe(&mut row, model, p.id, p.position, free && t == 9)?;
                }
                if let [a, b] = group.members() {
                    if free {
                        return Err("free distributed control formed a dimer".into());
                    }
                    study.bound(&mut row, t, a.position, b.position);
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
    let mut total = [0.; N];
    for packet in team.gather(&bytes)? {
        if packet.len() != bytes.len() {
            return Err("missing pair measurements".into());
        }
        for (sum, field) in total.iter_mut().zip(packet.as_chunks::<8>().0) {
            *sum += f64::from_le_bytes(*field);
        }
    }
    Ok(total)
}

pub fn experiment<const N: usize>(
    team: &mut dyn Exchange,
    study: &impl Study<N>,
    model_file: &str,
    seeds: std::ops::RangeInclusive<u32>,
) -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let folder = Path::new(&args[1]);
    let scratch = Path::new(&args[2]);
    let serial = Model::load(folder.join(model_file))?;
    let mut model = Model::load(folder.join(model_file))?;
    if team.size() == 2 {
        model = model.with_workers(nerdss_rs_rayon::Pool::configured()?);
    }
    let mut table = BufWriter::new(std::io::stdout().lock());
    for seed in seeds {
        let distributed = trial(study, team, &model, folder, scratch, seed)
            .map_err(|e| format!("distributed seed {seed}: {e}"))?;
        if team.rank() == 0 {
            let serial = control(study, &serial, folder, seed)
                .map_err(|e| format!("serial seed {seed}: {e}"))?;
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
