//! P11 paired compartment trials. The serial reference runs on rank zero.
#[path = "../../mpi/src/transport.rs"]
mod transport;
use nerdss_rs::{
    distributed::{space::Assemblies, Exchange},
    Model, ParticleId, Simulation,
};
use std::{
    io::{BufWriter, Write},
    path::Path,
};

type Result<T> = std::result::Result<T, String>;
const OTHER: [usize; 6] = [0, 5, 4, 3, 2, 1];
const START: [[f64; 3]; 6] = [
    [0., 0., 23.5],
    [23.5, 0., 0.],
    [0., 24.5, 0.],
    [0., 0., -24.5],
    [0., -23.5, 0.],
    [-24.5, 0., 0.],
];

// One bit per step for the side of each ID relative to its start.
// Ownership and transfers use a nibble per step to detect duplicates
// even when two processes report the same result.
#[derive(Default)]
struct Trial {
    away: [u64; 6],
    squared: [u64; 6],
    owners: [u64; 6],
    outward: [u64; 6],
    returning: [u64; 6],
}

impl Trial {
    fn record(
        &mut self,
        step: usize,
        points: impl Iterator<Item = (ParticleId, usize, [f64; 3])>,
    ) -> Result<()> {
        for (id, kind, p) in points {
            let i = id.0 as usize;
            if i >= 6 || !(i == kind || OTHER[i] == kind) {
                return Err("wrong template or particle".into());
            }
            let r2: f64 = p.iter().map(|v| v * v).sum();
            if !r2.is_finite()
                || if matches!(kind, 0 | 1 | 4) {
                    r2 > 576.
                } else {
                    r2 < 576.
                }
            {
                return Err("particle on the wrong side".into());
            }
            self.owners[i] += 1 << (4 * step);
            self.away[i] += u64::from(i != kind) << step;
            if step == 9 {
                self.squared[i] = p
                    .iter()
                    .zip(START[i])
                    .map(|(a, b)| (a - b).powi(2))
                    .sum::<f64>()
                    .to_bits();
            }
        }
        Ok(())
    }

    fn reduce(&self, team: &mut dyn Exchange) -> Result<Self> {
        let data: Vec<u8> = self
            .away
            .iter()
            .chain(&self.squared)
            .chain(&self.owners)
            .chain(&self.outward)
            .chain(&self.returning)
            .flat_map(|x| x.to_le_bytes())
            .collect();
        let mut total = Self::default();
        for packet in team.gather(&data)? {
            if packet.len() != data.len() {
                return Err("incomplete transfer sample".into());
            }
            let values = total
                .away
                .iter_mut()
                .chain(&mut total.squared)
                .chain(&mut total.owners)
                .chain(&mut total.outward)
                .chain(&mut total.returning);
            for (x, chunk) in values.zip(packet.as_chunks::<8>().0) {
                *x += u64::from_le_bytes(*chunk);
            }
        }
        Ok(total)
    }

    fn check(&self, distributed: bool) -> Result<()> {
        for (i, &away) in self.away.iter().enumerate() {
            if self.owners[i] != 0x1111111111 {
                return Err(format!("inconsistent owners for {i}"));
            }
            if distributed {
                for t in 0..10 {
                    let next = (away >> t) & 1;
                    let prev = ((away << 1) >> t) & 1;
                    if (self.outward[i] >> (4 * t)) & 15 != u64::from(prev < next)
                        || (self.returning[i] >> (4 * t)) & 15 != u64::from(prev > next)
                    {
                        return Err(format!("transfer mismatch at step {} for {i}", t + 1));
                    }
                }
            }
        }
        Ok(())
    }
}

fn reference(model: &Model, seed: u32, coords: &Path) -> Result<Trial> {
    let mut run = Simulation::with_coordinates(model, seed, coords)?;
    let mut trial = Trial::default();
    for t in 0..10 {
        run.step()?;
        if run.complex_count() != 6 {
            return Err("unexpected serial bond".into());
        }
        trial.record(t, run.typed_centers())?;
    }
    trial.check(false)?;
    Ok(trial)
}

fn distributed(
    team: &mut dyn Exchange,
    model: &Model,
    seed: u32,
    coords: &Path,
    scratch: &Path,
) -> Result<Trial> {
    let grid = match team.size() {
        1 => [1; 3],
        2 => [2, 1, 1],
        4 => [2, 2, 1],
        _ => return Err("expected one, two or four ranks".into()),
    };
    let first = (team.rank() == 0)
        .then(|| Simulation::with_coordinates(model, seed, coords))
        .transpose()?;
    let mut run = Assemblies::from_simulation(model, grid, team, seed, first.as_ref())?;
    drop(first);
    let mut trial = Trial::default();
    for t in 0..10 {
        run.step(team)?;
        if run.bonds().next().is_some() {
            return Err("unexpected distributed bond".into());
        }
        trial.record(t, run.typed_centers())?;
        for &(id, from, to) in run.transfers() {
            let i = id.0 as usize;
            if i >= 6 || from == to {
                return Err("invalid transfer".into());
            }
            if (from, to) == (i, OTHER[i]) {
                trial.outward[i] += 1 << (4 * t);
            } else if (from, to) == (OTHER[i], i) {
                trial.returning[i] += 1 << (4 * t);
            } else {
                return Err("unrelated transfer".into());
            }
        }
        if t == 4 && team.size() == 4 {
            let dir = scratch.join(format!("sample-{seed}"));
            run.save(team, &dir)?;
            run = Assemblies::resume(model, &dir.join("manifest"), [1, 2, 2], team)?;
            if team.rank() == 0 {
                std::fs::remove_dir_all(dir).map_err(|e| e.to_string())?;
            }
        }
    }
    let total = trial.reduce(team)?;
    total.check(true)?;
    Ok(total)
}

fn experiment(team: &mut dyn Exchange) -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let dir = Path::new(&args[1]);
    let input = dir.join("model.inp");
    let coords = dir.join("cross.txt");
    let scratch = Path::new(&args[2]);
    let serial = Model::load(&input)?;
    let mut parallel = Model::load(&input)?;
    if team.size() == 2 {
        parallel = parallel.with_workers(nerdss_rs_rayon::Pool::configured()?);
    }
    let mut out = BufWriter::new(std::io::stdout().lock());
    for seed in 31001..=39192 {
        let sample = distributed(team, &parallel, seed, &coords, scratch)
            .map_err(|e| format!("distributed seed {seed}: {e}"))?;
        if team.rank() == 0 {
            let control = reference(&serial, seed, &coords)
                .map_err(|e| format!("serial seed {seed}: {e}"))?;
            let fields = control
                .away
                .iter()
                .chain(&control.squared)
                .chain(&sample.away)
                .chain(&sample.squared)
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join("\t");
            writeln!(out, "{seed}\t{fields}").map_err(|e| e.to_string())?;
        }
    }
    out.flush().map_err(|e| e.to_string())
}

fn main() -> Result<()> {
    transport::run(true, |team| experiment(team))
}
