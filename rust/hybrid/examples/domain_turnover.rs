//! Ten population snapshots and the two original displacements for P11.
mod paired;
#[path = "../../mpi/src/transport.rs"]
mod transport;

use nerdss_rs::{
    distributed::{space::Dynamics, Exchange},
    Endpoint, Model, Simulation,
};
use paired::{displacement, Result};
use std::path::Path;

type Sample = [u64; 12];

// Each of the twelve possible IDs uses one presence bit followed by
// partner ID plus one. An absent partner leaves the four high bits clear.
fn record(frame: &mut u64, id: u64, partner: Option<u64>) -> Result<()> {
    if id >= 12 || partner.is_some_and(|p| p >= 12 || p == id) {
        return Err("unexpected population or partner".into());
    }
    if *frame & (1 << (5 * id)) != 0 {
        return Err("duplicate participant".into());
    }
    *frame |= (1 | partner.map_or(0, |p| (p + 1) << 1)) << (5 * id);
    Ok(())
}

fn control(model: &Model, coords: &Path, seed: u32) -> Result<Sample> {
    let mut sim = Simulation::with_coordinates(model, seed, coords)?;
    let mut row = [0; 12];
    for frame in &mut row[..10] {
        sim.step()?;
        for (id, _) in sim.particle_states() {
            let peer = sim.partner(Endpoint::new(id.0, 0));
            record(frame, id.0, peer.map(|p| p.particle.0))?;
        }
    }
    for (id, point) in sim.particle_centers() {
        if id.0 < 2 {
            row[10 + id.0 as usize] = displacement(id.0, point);
        }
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
    let mut local = [0; 12];
    for step in 0..10 {
        sim.advance(team)?;
        for g in sim.domain().owned() {
            match g.members() {
                [a] => record(&mut local[step], a.id, None)?,
                [a, b] => {
                    record(&mut local[step], a.id, Some(b.id))?;
                    record(&mut local[step], b.id, Some(a.id))?;
                }
                _ => return Err("unexpected complex".into()),
            }
            if step == 9 {
                for p in g.members().iter().filter(|p| p.id < 2) {
                    local[10 + p.id as usize] = displacement(p.id, p.position);
                }
            }
        }
        if n == 4 && step == 4 {
            paired::repartition(&mut sim, team, model, scratch, seed)?;
        }
    }

    let mut total = [0; 12];
    let bytes: Vec<_> = local.into_iter().flat_map(u64::to_le_bytes).collect();
    for packet in team.gather(&bytes)? {
        if packet.len() != bytes.len() {
            return Err("missing population observations".into());
        }
        for (a, b) in total.iter_mut().zip(packet.as_chunks::<8>().0) {
            let part = u64::from_le_bytes(*b);
            if *a & part != 0 {
                return Err("duplicate particle owner".into());
            }
            *a |= part;
        }
    }
    Ok(total)
}

fn main() -> Result<()> {
    transport::run(true, |team| {
        paired::experiment(team, ["Free", "Bound", "Mixed"], 20001, control, trial)
    })
}
