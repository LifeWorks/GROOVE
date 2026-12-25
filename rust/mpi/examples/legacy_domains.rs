//! Each Rust slab exchanges its live primary set with a separate C++ peer.
#[path = "wire_common/diffusion.rs"]
mod diffusion;
#[path = "../src/transport.rs"]
mod transport;
mod wire_common;
use nerdss_rs::{
    distributed::Exchange,
    legacy_wire::{Message, Neighborhood, PairedSlabs},
};
use std::collections::HashSet;
use wire_common::{canonical, cycle, translate};

const SLAB: f64 = 4096.;
type Result<T> = std::result::Result<T, String>;

fn fixture(width: f64) -> Result<Neighborhood> {
    let mut initial = Neighborhood::default();
    for wire in [
        &include_bytes!("../../tests/fixtures/mpi_wire/wire-1-Left-20.bin")[..],
        &include_bytes!("../../tests/fixtures/mpi_wire/wire-0-Right-20.bin")[..],
    ] {
        initial.apply(&Message::decode(wire)?)?;
    }
    let mut data = initial.records().clone();
    data.apply_cpp_class_fields();
    initial.apply(&data)?;
    let midpoint = initial
        .molecules()
        .iter()
        .filter(|m| m.complex_index == 0)
        .map(|m| m.center[0])
        .sum::<f64>()
        * 0.5;
    translate(&mut initial, (SLAB - width) * 0.5 - midpoint)?;
    Ok(initial)
}

// This reference runs only in the experiment. The application sends
// primary records only and uses the geometric result from each peer.
fn update_reference(oracle: &mut Neighborhood, n: usize, dx: f64) -> Result<()> {
    let mut data = oracle.records().clone();
    for group in &mut data.complexes {
        let root = oracle
            .molecules()
            .iter()
            .filter(|m| m.complex_index == group.id)
            .min_by_key(|m| m.id)
            .ok_or("missing root")?;
        let slab = (root.center[0] / SLAB + (n as f64) * 0.5).floor() as usize;
        group.owner = (slab + n) as i32;
    }
    oracle.apply(&data)?;
    translate(oracle, dx)
}

fn experiment(team: &mut dyn Exchange) -> Result<()> {
    let mut world = PairedSlabs::new(team)?;
    let (rank, n) = (world.rank(), world.size());
    if !(2..=4).contains(&n) {
        return Err("expected two to four pairs".into());
    }
    let width = SLAB * n as f64;
    let left = rank as f64 * SLAB - width / 2.;
    let cell = SLAB / 8.;
    let mut reference = fixture(width)?;
    let source = if rank == 0 {
        reference.clone()
    } else {
        Neighborhood::default()
    };
    let mut state = source.redistribute(8 * n, width, &mut world)?;
    for step in 1..=4 * (n - 1) {
        let previous: HashSet<_> = state.owned.complexes().iter().map(|g| g.id).collect();
        let moved = world.exchange_poses(&state)?;
        let dx = if step <= 2 * (n - 1) {
            SLAB / 2.
        } else {
            -SLAB / 2.
        };
        update_reference(&mut reference, n, dx)?;
        let mut peer = reference.clone();
        peer.retain_complexes(|g| previous.contains(&g.id))?;
        if canonical(&moved)? != canonical(&peer)? {
            return Err(format!("pose difference at step {step}, rank {rank}"));
        }
        let next = moved.redistribute(8 * n, width, &mut world)?;
        let mut owners = HashSet::new();
        let mut replicas = HashSet::new();
        for g in reference.complexes() {
            let members = reference
                .molecules()
                .iter()
                .filter(|m| m.complex_index == g.id);
            let x = members
                .clone()
                .min_by_key(|m| m.id)
                .ok_or("missing root")?
                .center[0];
            if (left..left + SLAB).contains(&x) {
                owners.insert(g.id);
            } else if members
                .into_iter()
                .any(|m| (left - cell..left + SLAB + cell).contains(&m.center[0]))
            {
                replicas.insert(g.id);
            }
        }
        for (actual, ids) in [(&next.owned, &owners), (&next.ghosts, &replicas)] {
            let mut expected = reference.clone();
            expected.retain_complexes(|g| ids.contains(&g.id))?;
            if canonical(actual)? != canonical(&expected)? {
                return Err(format!("slab difference at step {step}, rank {rank}"));
            }
        }
        let row = [
            state.owned.molecules().len(),
            next.owned.molecules().len(),
            next.owned.complexes().len(),
            next.ghosts.complexes().len(),
            owners.difference(&previous).count(),
            usize::from(owners.contains(&0)),
            usize::from(replicas.contains(&0)),
        ]
        .map(|v| v as u8);
        let rows = world.gather(&row)?;
        if rank == 0 {
            for (r, values) in rows.iter().enumerate() {
                let values = values
                    .iter()
                    .map(u8::to_string)
                    .collect::<Vec<_>>()
                    .join("\t");
                println!("owner\t{n}\t{step}\t{r}\t{values}");
            }
        }
        state = if step % 2 == 1 {
            cycle(next, &reference, step, left, width, &mut world)?
        } else {
            next
        };
    }
    Ok(())
}

fn main() -> Result<()> {
    if std::env::args().nth(1).as_deref() == Some("diffusion") {
        transport::run(false, |team| diffusion::run(team))
    } else {
        transport::run(false, |team| experiment(team))
    }
}
