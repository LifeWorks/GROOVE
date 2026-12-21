//! Replay two compatible C++ sends, then translate the captured scene
//! rigidly across every slab boundary in both directions.
#[path = "../src/transport.rs"]
mod transport;
use nerdss_rs::{
    distributed::Exchange,
    legacy_wire::{Complex, Message, Neighborhood, RankNeighborhood},
};
use std::{collections::HashSet, process::ExitCode};

type Result<T> = std::result::Result<T, String>;

fn translate(view: &mut Neighborhood, dx: f64) -> Result<()> {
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

fn canonical(view: &Neighborhood) -> Result<Vec<u8>> {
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

fn cycle(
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

fn run(world: &mut dyn Exchange) -> Result<()> {
    let (rank, n) = (world.rank(), world.size());
    if n < 2 {
        return Err("use at least two ranks".into());
    }
    let mut reference = Neighborhood::default();
    for bytes in [
        &include_bytes!("../../tests/fixtures/mpi_wire/wire-1-Left-20.bin")[..],
        &include_bytes!("../../tests/fixtures/mpi_wire/wire-0-Right-20.bin")[..],
    ] {
        reference.apply(&Message::decode(bytes)?)?;
    }
    let mut owned = if rank == 0 {
        reference.clone()
    } else {
        Neighborhood::default()
    };
    const SLAB: f64 = 4096.;
    let width = SLAB * n as f64;
    let left = rank as f64 * SLAB - width / 2.;
    let cell = SLAB / 8.;
    let mut targets: Vec<_> = (1..2 * n)
        .map(|k| k as f64 * SLAB / 2. - width / 2.)
        .collect();
    targets.extend_from_within(..);
    targets[2 * n - 1..].reverse();
    for (step, target) in std::iter::once(None)
        .chain(targets.into_iter().map(Some))
        .enumerate()
    {
        if let Some(x) = target {
            let midpoint = reference
                .molecules()
                .iter()
                .filter(|m| m.complex_index == 0)
                .map(|m| m.center[0])
                .sum::<f64>()
                * 0.5;
            translate(&mut reference, x - midpoint)?;
            translate(&mut owned, x - midpoint)?;
        }
        let previous: HashSet<_> = owned.complexes().iter().map(|g| g.id).collect();
        let next = owned.redistribute(8 * n, width, world)?;
        // Independent geometric oracle in nm, without using Partition or the sender.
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
                return Err(format!("rank {rank} step {step}: records differ"));
            }
        }
        let stats = [
            owners.len(),
            replicas.len(),
            owners.difference(&previous).count(),
            usize::from(owners.contains(&0)),
            usize::from(replicas.contains(&0)),
            next.owned.molecules().len(),
        ];
        let row = stats.map(|v| v as u8);
        let rows = world.gather(&row)?;
        if rank == 0 {
            for (r, counts) in rows.iter().enumerate() {
                println!(
                    "wire\t{n}\t{step}\t{r}\t{}\t{}\t{}\t{}\t{}\t{}",
                    counts[0], counts[1], counts[2], counts[3], counts[4], counts[5]
                );
            }
        }
        let boundary = step.min(4 * n - 1 - step);
        owned = if boundary > 0 && boundary % 2 == 0 {
            cycle(next, &reference, step, left, width, world)?.owned
        } else {
            next.owned
        };
    }
    Ok(())
}

fn main() -> ExitCode {
    if let Err(e) = transport::run(false, |world| run(world)) {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
