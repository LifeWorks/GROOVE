//! Paired P11 measurements for two simultaneous competing rigid regions.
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
// AB and AC occupancies at each step, total associations and the final
// squared displacement for each stable ID, in that order.
type Sample = [u64; 27];

fn bond(counts: &mut [u64], (a, b): (Endpoint, Endpoint)) -> Result<()> {
    let (i, j) = (a.particle.0, b.particle.0);
    if i.min(j) >= 2 || !(2..6).contains(&i.max(j)) {
        return Err("unexpected competition bond".into());
    }
    counts[usize::from(i.max(j) >= 4)] += 1;
    Ok(())
}

fn displacement(id: ParticleId, p: [f64; 3]) -> u64 {
    let offsets = [[0., 0., 0.], [0., 10., 0.], [6., 8., 0.]];
    let a = if id.0.is_multiple_of(2) { -75. } else { 75. };
    let center = offsets[id.0 as usize / 2];
    let mut squared = 0.;
    for i in 0..3 {
        let x = center[i] + [a, -1., a][i];
        squared += (p[i] - x).powi(2);
    }
    squared.to_bits()
}

fn control(model: &Model, coords: &Path, seed: u32) -> Result<Sample> {
    let mut sim = Simulation::with_coordinates(model, seed, coords)?;
    let mut sample = [0; 27];
    for i in 0..10 {
        sim.step()?;
        for pair in sim.links() {
            bond(&mut sample[2 * i..], pair)?;
        }
    }
    sample[20] = sim.association_count();
    for (id, p) in sim.particle_centers() {
        sample[21 + id.0 as usize] = displacement(id, p);
    }
    Ok(sample)
}

fn distributed(
    team: &mut dyn Exchange,
    model: &Model,
    coords: &Path,
    scratch: &Path,
    seed: u32,
) -> Result<[u64; 42]> {
    let n = team.size();
    let shape = match n {
        1 => [1; 3],
        2 => [2, 1, 1],
        4 => [2, 2, 1],
        _ => return Err("expected one, two or four ranks".into()),
    };
    let first = (team.rank() == 0)
        .then(|| Simulation::with_coordinates(model, seed, coords))
        .transpose()?;
    let mut sim = Assemblies::from_simulation(model, shape, team, seed, first.as_ref())?;
    drop(first);
    let mut local = [0u64; 42];
    for i in 0..10 {
        let e = sim.step(team)?;
        for pair in sim.bonds() {
            bond(&mut local[2 * i..], pair)?;
        }
        local[20] += e.associations;
        local[27 + i] = e.regions;
        if i == 0 {
            local[37] = u64::from(e.regions > 0);
        }
        local[38] += e.cross;
        local[39] += e.migrated_linked;
        local[40] += e.releases;
        if team.rank() == 0 {
            local[41] += e.replays;
        }
        if n == 4 && i == 4 {
            let dir = scratch.join(format!("rigid-{seed}"));
            sim.save(team, &dir)?;
            sim = Assemblies::resume(model, &dir.join("manifest"), [1, 2, 2], team)?;
            // Resume has completed its ID and routing exchanges. Only the
            // reader of the manifest on rank zero retires the temporary run.
            if team.rank() == 0 {
                std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
            }
        }
    }
    for (id, p) in sim.centers() {
        local[21 + id.0 as usize] = displacement(id, p);
    }
    // Fixed-size observations only after the trajectory has finished.
    let mut totals = [0u64; 42];
    let bytes: Vec<_> = local.iter().flat_map(|n| n.to_le_bytes()).collect();
    for message in team.gather(&bytes)? {
        if message.len() != bytes.len() {
            return Err("missing rigid sample".into());
        }
        for (sum, data) in totals.iter_mut().zip(message.as_chunks::<8>().0) {
            *sum += u64::from_le_bytes(*data);
        }
    }
    if totals[27] != 2
        || totals[37] != n.min(2) as u64
        || totals[18] + totals[19] + totals[40] != totals[20]
    {
        return Err(format!(
            "region or event accounting failed for seed {seed}: {totals:?}"
        ));
    }
    Ok(totals)
}

fn experiment(team: &mut dyn Exchange) -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let dir = Path::new(&args[1]);
    let input = dir.join("rigid.inp");
    let coords = dir.join("coords");
    let scratch = Path::new(&args[2]);
    let serial = Model::load(&input)?;
    if team.size() == 1 {
        let mut file =
            std::fs::File::create(dir.join("original-starts.tsv")).map_err(|e| e.to_string())?;
        for seed in 20001..=28192 {
            let status = match Simulation::with_coordinates(&serial, seed, dir.join("original")) {
                Ok(_) => "valid",
                Err(s) if s == "overlapping free sites in supplied coordinates" => "overlap",
                Err(s) => return Err(s),
            };
            writeln!(file, "{seed}\t{status}").map_err(|e| e.to_string())?;
        }
    }
    let mut parallel = Model::load(&input)?;
    if team.size() == 2 {
        parallel = parallel.with_workers(nerdss_rs_rayon::Pool::configured()?);
    }
    let mut out = BufWriter::new(std::io::stdout().lock());
    let mut events = [0u64; 5];
    for seed in 20001..=28192 {
        let sample = distributed(team, &parallel, &coords, scratch, seed)
            .map_err(|e| format!("distributed seed {seed}: {e}"))?;
        if team.rank() == 0 {
            let reference =
                control(&serial, &coords, seed).map_err(|e| format!("serial seed {seed}: {e}"))?;
            let fields = reference
                .iter()
                .chain(&sample[..37])
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join("\t");
            writeln!(out, "{seed}\t{fields}").map_err(|e| e.to_string())?;
            for (total, x) in events.iter_mut().zip(&sample[37..]) {
                *total += x;
            }
        }
    }
    out.flush().map_err(|e| e.to_string())?;
    if team.rank() == 0 {
        eprintln!(
            "ranks {} first_owner_sum {} cross {} linked {} release {} replays {}",
            team.size(),
            events[0],
            events[1],
            events[2],
            events[3],
            events[4]
        );
        if team.size() == 4 && events[1..=3].contains(&0) {
            return Err("incomplete cross-owner event coverage".into());
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    transport::run(true, |team| experiment(team))
}
