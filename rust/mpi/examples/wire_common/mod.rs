//! Controlled translations and reversible pair operations for live MPI checks.
use nerdss_rs::{
    distributed::Exchange,
    legacy_wire::{Complex, Message, Neighborhood, RankNeighborhood},
};
use std::collections::HashSet;
type Result<T> = std::result::Result<T, String>;

pub(super) fn translate(view: &mut Neighborhood, dx: f64) -> Result<()> {
    let mut records = view.records().clone();
    for mol in &mut records.molecules {
        mol.center[0] += dx;
        for site in &mut mol.sites {
            site.position[0] += dx;
        }
    }
    for group in &mut records.complexes {
        group.center[0] += dx;
        group.temporary_center[0] += dx;
    }
    view.apply(&records)
}

pub(super) fn canonical(view: &Neighborhood) -> Result<Vec<u8>> {
    let mut sorted = view.records().clone();
    sorted.molecules.sort_by_key(|m| m.id);
    sorted.complexes.sort_by_key(|g| g.id);
    sorted.encode()
}

// Controlled products at a partition boundary. Retain the exact joined
// records to exercise the return path including species and sender fields.
fn release(pair: &Message) -> Message {
    let mut free = Message {
        molecules: pair.molecules.clone(),
        complexes: vec![],
    };
    for m in &mut free.molecules {
        let id = if m.id == 0 { 0 } else { 1_000_203 };
        m.complex_index = id;
        m.complex_id = id;
        m.sites[0].bound = false;
        m.sites[0].partner_id = -1;
        m.sites[0].partner_index = -1;
        m.sites[0].partner_site = -1;
        m.sites[0].back_reaction = -1;
        m.sites[0].index = m.kind;
        m.free = vec![0];
        m.bound.clear();
        m.partners.clear();
        free.complexes.push(Complex {
            id,
            members: vec![m.id],
            center: m.center,
            temporary_center: m.center,
            mass: m.mass,
            ..Default::default()
        });
    }
    free
}

pub(super) fn cycle(
    initial: RankNeighborhood,
    reference: &Neighborhood,
    step: usize,
    left: f64,
    width: f64,
    world: &mut dyn Exchange,
) -> Result<RankNeighborhood> {
    let n = world.size();
    let mut pair = reference.clone();
    pair.retain_complexes(|g| g.id == 0)?;
    let joined = pair.records();
    let free = release(joined);
    let local = |m: &nerdss_rs::legacy_wire::Molecule| {
        (left..left + width / n as f64).contains(&m.center[0])
    };
    let producer = initial.owned.molecules().iter().any(|m| m.id == 0);
    let events = |event: &Message| {
        if producer {
            vec![event.clone()]
        } else {
            vec![]
        }
    };
    let split = initial.react_and_redistribute(&events(&free), 8 * n, width, world)?;
    let mut expected = reference.clone();
    expected.apply(&free)?;
    let mut counts = vec![];
    for (before, after, primary) in [
        (&initial.owned, &split.owned, true),
        (&initial.ghosts, &split.ghosts, false),
    ] {
        let mut oracle = expected.clone();
        let here = before
            .complexes()
            .iter()
            .map(|g| g.id)
            .collect::<HashSet<_>>();
        let near = initial
            .owned
            .complexes()
            .iter()
            .chain(initial.ghosts.complexes())
            .any(|g| g.id == 0);
        oracle.retain_complexes(|g| {
            if let Some(m) = free.molecules.iter().find(|m| m.complex_index == g.id) {
                near && local(m) == primary
            } else {
                here.contains(&g.id)
            }
        })?;
        if canonical(after)? != canonical(&oracle)? {
            return Err(format!(
                "split differs at step {step} rank {}",
                world.rank()
            ));
        }
        counts.push(
            after
                .molecules()
                .iter()
                .filter(|m| m.id == 0 || m.id == 203)
                .count() as u8,
        );
    }
    let restored = split.react_and_redistribute(&events(joined), 8 * n, width, world)?;
    if canonical(&initial.owned)? != canonical(&restored.owned)?
        || canonical(&initial.ghosts)? != canonical(&restored.ghosts)?
    {
        return Err(format!("join differs at step {step} rank {}", world.rank()));
    }
    let rows = world.gather(&[
        producer as u8,
        counts[0],
        counts[1],
        split.owned.molecules().len() as u8,
    ])?;
    if world.rank() == 0 {
        if rows.iter().filter(|v| v[1] == 1 && v[2] == 1).count() != 2 {
            return Err("expected two separate monomer owners".into());
        }
        for (rank, v) in rows.iter().enumerate() {
            println!(
                "event\t{n}\t{step}\t{rank}\t{}\t{}\t{}\t{}",
                v[0], v[1], v[2], v[3]
            );
        }
    }
    Ok(restored)
}
