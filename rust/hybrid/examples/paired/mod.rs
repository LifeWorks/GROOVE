//! Reference and distributed runs compared after every ten updates.
use nerdss_rs::{
    distributed::{space::Dynamics, Exchange},
    Model,
};
use std::{
    io::{BufWriter, Write},
    path::Path,
};

pub type Result<T> = std::result::Result<T, String>;

pub fn displacement(id: u64, [x, y, z]: [f64; 3]) -> u64 {
    let dx = x - if id == 0 { -0.5 } else { 0.5 };
    (dx * dx + y * y + z * z).to_bits()
}

pub fn repartition<'a>(
    sim: &mut Dynamics<'a>,
    team: &mut dyn Exchange,
    model: &'a Model,
    scratch: &Path,
    seed: u32,
) -> Result<()> {
    let n = team.size();
    let dir = scratch.join(format!("checkpoint-{seed}"));
    sim.save(team, &dir)?;
    *sim = Dynamics::resume(model, &dir.join("manifest"), [2, 2, 1], team)?;
    if team.rank() == 0 {
        // Delete the files from this single-use local comparison only.
        for i in 0..n {
            std::fs::remove_file(dir.join(format!("rank-{i}.bin"))).map_err(|e| e.to_string())?;
        }
        std::fs::remove_file(dir.join("manifest")).map_err(|e| e.to_string())?;
        std::fs::remove_dir(dir).map_err(|e| e.to_string())?;
    }

    Ok(())
}

type Control<const K: usize> = fn(&Model, &Path, u32) -> Result<[u64; K]>;
type Trial<const K: usize> = fn(&mut dyn Exchange, &Model, &Path, &Path, u32) -> Result<[u64; K]>;

pub fn experiment<const K: usize>(
    team: &mut dyn Exchange,
    names: [&str; 3],
    first: u32,
    control: Control<K>,
    trial: Trial<K>,
) -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let input = Path::new(&args[1]);
    let coords = input.join("coords.txt");
    let scratch = Path::new(&args[2]);
    let mut table = BufWriter::new(std::io::stdout().lock());
    for name in names {
        let file = input.join(format!("{name}.inp"));
        let serial = Model::load(&file)?;
        if serial.last_iteration() != 10 {
            return Err(format!("{name} requires ten updates starting at zero"));
        }
        let mut distributed = Model::load(&file)?;
        if team.size() == 2 {
            distributed = distributed.with_workers(nerdss_rs_rayon::Pool::configured()?);
        }
        for seed in first..first + 8192 {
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
