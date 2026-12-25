//! P11. Reversible attachment to an explicitly diffusing membrane point.
#[path = "../../mpi/src/transport.rs"]
mod transport;
use nerdss_rs::{
    distributed::{space::Assemblies, Exchange},
    Endpoint, Model, ParticleId, Simulation,
};
use std::{
    io::{BufWriter, Write},
    path::Path,
};

type Result<T> = std::result::Result<T, String>;
const START: [[f64; 3]; 3] = [[-0.047, -0.016, -374.85], [50., 50., 0.], [0., 0., -376.]];

#[derive(Default)]
struct Trial {
    owners: [u64; 3],
    squared: [u64; 3],
    // Counts of bonds, formations and releases in four bits per step.
    events: [u64; 3],
}

impl Trial {
    fn record(
        &mut self,
        t: usize,
        points: impl Iterator<Item = (ParticleId, usize, [f64; 3])>,
        bonds: impl Iterator<Item = (Endpoint, Endpoint)>,
        formed: u64,
        released: u64,
    ) -> Result<()> {
        for (id, kind, p) in points {
            if kind >= 3 || id.0 != kind as u64 || !p.iter().all(|x| x.is_finite()) {
                return Err("unexpected member in localization trial".into());
            }
            if kind == 2 && (p[2] - START[2][2]).abs() > 1e-8 {
                return Err("membrane center moved off the plane".into());
            }
            self.owners[kind] += 1 << (4 * t);
            if t == 9 {
                self.squared[kind] = p
                    .iter()
                    .zip(START[kind])
                    .map(|(x, origin)| (x - origin).powi(2))
                    .sum::<f64>()
                    .to_bits();
            }
        }
        for (a, b) in bonds {
            if (a.min(b), a.max(b)) != (Endpoint::new(0, 1), Endpoint::new(2, 0)) {
                return Err("unexpected partner in localization trial".into());
            }
            self.events[0] += 1 << (4 * t);
        }
        self.events[1] += formed << (4 * t);
        self.events[2] += released << (4 * t);
        Ok(())
    }

    fn combined(&self, team: &mut dyn Exchange) -> Result<Self> {
        // Combine only the nine end-of-trial measurements. No simulation
        // decisions depend on this gather.
        let data: Vec<_> = self
            .owners
            .iter()
            .chain(&self.squared)
            .chain(&self.events)
            .flat_map(|v| v.to_le_bytes())
            .collect();
        let mut total = Self::default();
        for packet in team.gather(&data)? {
            if packet.len() != data.len() {
                return Err("incomplete localization sample".into());
            }
            let dst = total
                .owners
                .iter_mut()
                .chain(&mut total.squared)
                .chain(&mut total.events);
            for (v, bytes) in dst.zip(packet.as_chunks::<8>().0) {
                *v += u64::from_le_bytes(*bytes);
            }
        }
        Ok(total)
    }

    fn sample(self) -> Result<[u64; 4]> {
        if self.owners != [0x1111111111; 3] {
            return Err("incorrect particle ownership".into());
        }
        let mut mask = 0;
        let mut previous = 0;
        for t in 0..10 {
            let [bound, plus, minus] = self.events.map(|v| (v >> (4 * t)) & 15);
            if bound > 1 || plus + minus > 1 || previous + plus != bound + minus {
                return Err(format!("inconsistent bond event at step {}", t + 1));
            }
            previous = bound;
            mask |= bound << t;
        }
        let [a, b, m] = self.squared;
        Ok([mask, a, b, m])
    }
}

fn reference(model: &Model, seed: u32, coords: &Path) -> Result<[u64; 4]> {
    let mut sim = Simulation::with_coordinates(model, seed, coords)?;
    let mut result = Trial::default();
    for t in 0..10 {
        let first = sim.association_count();
        let before = sim.links().count() as u64;
        sim.step()?;
        let formed = sim.association_count() - first;
        let released = (before + formed)
            .checked_sub(sim.links().count() as u64)
            .ok_or("invalid serial bond total")?;
        result.record(t, sim.typed_centers(), sim.links(), formed, released)?;
    }
    result.sample()
}

fn distributed(
    team: &mut dyn Exchange,
    model: &Model,
    seed: u32,
    coords: &Path,
    scratch: &Path,
) -> Result<[u64; 4]> {
    let grid = match team.size() {
        1 => [1; 3],
        2 => [2, 1, 1],
        4 => [2, 2, 1],
        _ => return Err("expected one, two or four ranks".into()),
    };
    let first = (team.rank() == 0)
        .then(|| Simulation::with_coordinates(model, seed, coords))
        .transpose()?;
    let mut sim = Assemblies::from_simulation(model, grid, team, seed, first.as_ref())?;
    drop(first);
    let mut result = Trial::default();
    for t in 0..10 {
        let events = sim.step(team)?;
        result.record(
            t,
            sim.typed_centers(),
            sim.bonds(),
            events.associations,
            events.releases,
        )?;
        if t == 4 && team.size() == 4 {
            let dir = scratch.join(format!("trial-{seed}"));
            sim.save(team, &dir)?;
            sim = Assemblies::resume(model, &dir.join("manifest"), [1, 2, 2], team)?;
            if team.rank() == 0 {
                std::fs::remove_dir_all(dir).map_err(|e| e.to_string())?;
            }
        }
    }
    result.combined(team)?.sample()
}

fn experiment(team: &mut dyn Exchange) -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let dir = Path::new(&args[1]);
    let scratch = Path::new(&args[2]);
    let input = dir.join("model.inp");
    let coords = dir.join("coords.txt");
    let control = Model::load(&input)?;
    let mut parallel = Model::load(&input)?;
    if team.size() == 2 {
        parallel = parallel.with_workers(nerdss_rs_rayon::Pool::configured()?);
    }
    let mut out = BufWriter::new(std::io::stdout().lock());
    for seed in 41001..=57384 {
        let sample = distributed(team, &parallel, seed, &coords, scratch)
            .map_err(|e| format!("distributed seed {seed}: {e}"))?;
        if team.rank() == 0 {
            let serial = reference(&control, seed, &coords)
                .map_err(|e| format!("serial seed {seed}: {e}"))?;
            let fields = serial
                .iter()
                .chain(&sample)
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
