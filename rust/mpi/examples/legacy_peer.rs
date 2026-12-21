//! Exchange active neighborhood records with the original C++ class methods.
#[path = "../src/transport.rs"]
mod transport;
use nerdss_rs::{
    distributed::Exchange,
    legacy_wire::{Message, Neighborhood},
};

fn run(team: &mut dyn Exchange) -> Result<(), String> {
    if team.rank() != 0 || team.size() < 2 {
        return Err("start one Rust rank followed by C++ peers".into());
    }
    let mut source = Neighborhood::default();
    for bytes in [
        &include_bytes!("../../tests/fixtures/mpi_wire/wire-1-Left-20.bin")[..],
        &include_bytes!("../../tests/fixtures/mpi_wire/wire-0-Right-20.bin")[..],
    ] {
        source.apply(&Message::decode(bytes)?)?;
    }
    let mut local = vec![source; team.size()];
    let mut received = local.clone();
    for step in 1..=4 {
        let mut outgoing = vec![];
        let mut expected_bytes = vec![vec![]; team.size()];
        for (rank, view) in local.iter_mut().enumerate().skip(1) {
            let mut records = view.records().clone();
            if step == 2 {
                records.molecules.reverse();
                records.complexes.reverse();
            }
            if step == 3 {
                records.molecules.retain(|m| m.id == 0 || m.id == 203);
                records.complexes.retain(|g| g.id == 0);
            }
            outgoing.push((rank, records.encode()?));
            // The original C++ reader updates class-wide counters as each
            // record arrives. Its reply repeats the last values on every row.
            let count = records.molecules.last().unwrap().molecule_count;
            let last = records.complexes.last().unwrap().clone();
            let dx = (rank * step) as f64 * 0.25;
            for m in &mut records.molecules {
                if m.molecule_count != count {
                    eprintln!(
                        "molecule {} class count {} -> {count}",
                        m.id, m.molecule_count
                    );
                }
                m.molecule_count = count;
                m.center[0] += dx;
                for site in &mut m.sites {
                    site.position[0] += dx;
                }
            }
            for g in &mut records.complexes {
                if g.complex_count != last.complex_count {
                    eprintln!(
                        "complex {} class count {} -> {}",
                        g.id, g.complex_count, last.complex_count
                    );
                }
                g.complex_count = last.complex_count;
                g.molecule_types = last.molecule_types;
                g.complex_types = last.complex_types;
                g.observations.clone_from(&last.observations);
                g.center[0] += dx;
                g.temporary_center[0] += dx;
                g.owner = rank as i32;
            }
            expected_bytes[rank] = records.encode()?;
            view.apply(&records)?;
        }
        if !team.neighbors(outgoing)?.is_empty() {
            return Err("unexpected producer".into());
        }
        let replies = team.neighbors(vec![])?;
        if replies.len() != team.size() - 1 {
            return Err("missing C++ response".into());
        }
        for (rank, bytes) in replies {
            let changed = Message::decode(&bytes)?;
            let expected = local[rank].records();
            let view = &mut received[rank];
            view.apply(&changed)?;
            if bytes != expected_bytes[rank]
                || view.records() != expected
                || changed.molecules.len() != if step == 3 { 2 } else { 63 }
                || changed.complexes.iter().any(|g| g.owner != rank as i32)
            {
                let sent = Message::decode(&expected_bytes[rank])?;
                if let Some(pair) = sent
                    .molecules
                    .iter()
                    .zip(&changed.molecules)
                    .find(|(a, b)| a != b)
                {
                    eprintln!("molecule {pair:?}");
                }
                if let Some(pair) = sent
                    .complexes
                    .iter()
                    .zip(&changed.complexes)
                    .find(|(a, b)| a != b)
                {
                    eprintln!("complex {pair:?}");
                }
                return Err(format!("C++ record difference at rank {rank} step {step}"));
            }
            println!(
                "{}\t{rank}\t{step}\t{}\t{}\t{}",
                team.size(),
                changed.molecules.len(),
                changed.complexes.len(),
                bytes.len()
            );
        }
    }
    Ok(())
}
fn main() -> Result<(), String> {
    transport::run(false, |team| run(team))
}
