//! Run ten rigid updates on the same input using serial and regional streams.
use nerdss_rs::{
    distributed::{space::Assemblies, Exchange},
    Endpoint, Model, ParticleId, Simulation,
};
use std::{
    io::{BufWriter, Write},
    path::Path,
};

pub type Result<T> = std::result::Result<T, String>;

pub trait Trial<const K: usize>: Default {
    fn record<'a>(
        &mut self,
        t: usize,
        points: impl Iterator<Item = (ParticleId, usize, [f64; 3])>,
        states: impl Iterator<Item = (ParticleId, &'a [usize])>,
        bonds: impl Iterator<Item = (Endpoint, Endpoint)>,
        formed: u64,
        released: u64,
    ) -> Result<()>;

    fn combined(&self, team: &mut dyn Exchange) -> Result<Self>;
    fn sample(self) -> Result<[u64; K]>;
}

/// Each field has a single contributor or contains disjoint per-step counts.
/// Only the statistics at the end of a trial use this gather.
pub fn sum<const N: usize>(team: &mut dyn Exchange, fields: [u64; N]) -> Result<[u64; N]> {
    let data: Vec<_> = fields.into_iter().flat_map(u64::to_le_bytes).collect();
    let mut total = [0; N];
    for packet in team.gather(&data)? {
        if packet.len() != data.len() {
            return Err("incomplete rigid measurement".into());
        }
        for (v, bytes) in total.iter_mut().zip(packet.as_chunks::<8>().0) {
            *v += u64::from_le_bytes(*bytes);
        }
    }
    Ok(total)
}

fn reference<const K: usize, T: Trial<K>>(
    model: &Model,
    seed: u32,
    coords: &Path,
) -> Result<[u64; K]> {
    let mut sim = Simulation::with_coordinates(model, seed, coords)?;
    let mut result = T::default();
    for t in 0..10 {
        let first = sim.association_count();
        let before = sim.links().count() as u64;
        sim.step()?;
        let formed = sim.association_count() - first;
        let released = (before + formed)
            .checked_sub(sim.links().count() as u64)
            .ok_or("invalid serial bond total")?;
        result.record(
            t,
            sim.typed_centers(),
            sim.particle_states(),
            sim.links(),
            formed,
            released,
        )?;
    }
    result.sample()
}

fn distributed<const K: usize, T: Trial<K>>(
    team: &mut dyn Exchange,
    model: &Model,
    seed: u32,
    coords: &Path,
    scratch: &Path,
) -> Result<[u64; K]> {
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
    let mut result = T::default();
    for t in 0..10 {
        let events = sim.step(team)?;
        result.record(
            t,
            sim.typed_centers(),
            sim.particle_states(),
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

pub fn experiment<const K: usize, T: Trial<K>>(
    team: &mut dyn Exchange,
    seeds: std::ops::RangeInclusive<u32>,
) -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let dir = Path::new(&args[1]);
    let scratch = Path::new(&args[2]);
    let input = dir.join("model.inp");
    let coords = dir.join("coords.txt");
    let control = match args.get(3).map(String::as_str) {
        None => Model::load(&input)?,
        Some("--serial-neighbors") => Model::load(&input)?.with_serial_neighbors()?,
        _ => return Err("unknown serial comparison mode".into()),
    };
    let mut parallel = Model::load(&input)?;
    if team.size() == 2 {
        parallel = parallel.with_workers(nerdss_rs_rayon::Pool::configured()?);
    }
    let mut out = BufWriter::new(std::io::stdout().lock());
    if control.last_iteration() != 10 {
        return Err("expected exactly ten updates".into());
    }
    for seed in seeds {
        let sample = distributed::<K, T>(team, &parallel, seed, &coords, scratch)
            .map_err(|e| format!("distributed seed {seed}: {e}"))?;
        if team.rank() == 0 {
            let serial = reference::<K, T>(&control, seed, &coords)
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
