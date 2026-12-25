//! Compare free slab motion at fixed rank count across new processes.
use super::{fixture, wire_common::canonical, Result, SLAB};
use nerdss_rs::{
    distributed::Exchange,
    legacy_wire::{Member, Message, Neighborhood, PairedSlabs, SlabDiffusion},
};
use std::{collections::HashSet, fs, path::Path};

const DT: f64 = 0.125;

fn contacts(n: usize, rigid: bool) -> Result<Neighborhood> {
    let mut initial = fixture(SLAB)?;
    if std::env::var("SLAB_PAIR_ONLY").as_deref() == Ok("1") {
        initial.retain_complexes(|g| g.id == 0)?;
    }
    let mut data = initial.records().clone();
    let mut groups: Vec<_> = (0..data.complexes.len()).collect();
    groups.sort_unstable_by_key(|&k| data.complexes[k].id);
    for (i, k) in groups.into_iter().enumerate() {
        let members = &initial.topology().members[k];
        let mut indices = Vec::new();
        for member in members {
            let Member::Present(slot) = *member else {
                return Err("incomplete input".into());
            };
            indices.push(slot);
        }
        let first = indices
            .iter()
            .map(|&s| &data.molecules[s])
            .min_by_key(|m| m.id)
            .ok_or("missing molecule")?;
        let plane = (1 + (i / 2) % (n - 1)) as f64 - n as f64 * 0.5;
        let side = if i % 2 == 0 { -0.125 } else { 0.125 };
        let dx = plane * SLAB + side - first.center[0];
        let group = &mut data.complexes[k];
        group.center[0] += dx;
        group.temporary_center[0] += dx;
        if rigid {
            group.rotation = match (group.id, i % 3) {
                (0, _) => [0.5, 0.125, 0.25],
                (_, 0) => [0.; 3],
                (_, 1) => [0., 0., 0.25],
                _ => [0.125, 0.25, 0.5],
            };
        }
        if i % 3 == 0 {
            group.diffusion[1] = 0.;
        }
        for slot in indices {
            let mol = &mut data.molecules[slot];
            mol.center[0] += dx;
            for site in &mut mol.sites {
                site.position[0] += dx;
            }
        }
    }
    let mut view = Neighborhood::default();
    view.apply(&data)?;
    Ok(view)
}

fn project(moved: &Neighborhood, rank: usize, writer: usize) -> Result<Neighborhood> {
    let mut data = moved.records().clone();
    for group in &mut data.complexes {
        if group.owner != writer as i32 {
            return Err("unexpected writer in translation result".into());
        }
        group.owner = rank as i32;
    }
    let mut view = Neighborhood::default();
    view.apply(&data)?;
    Ok(view)
}

pub(super) fn run(team: &mut dyn Exchange) -> Result<()> {
    let args: Vec<_> = std::env::args().skip(2).collect();
    let [mode, start, stop, folder, input] = args.as_slice() else {
        return Err("expected mode, start, stop, output and input".into());
    };
    let start = start.parse::<usize>().map_err(|_| "invalid start")?;
    let stop = stop.parse::<usize>().map_err(|_| "invalid stop")?;
    let mut world = PairedSlabs::new(team)?;
    let (rank, n) = (world.rank(), world.size());
    if !(2..=4).contains(&n) || start >= stop || !matches!(mode.as_str(), "rust" | "cpp" | "mixed")
    {
        return Err("invalid diffusion run".into());
    }
    let width = SLAB * n as f64;
    let rigid = std::env::var("SLAB_RIGID").as_deref() == Ok("1");
    let mut stream = SlabDiffusion::new(123 + rank as u32);
    let mut source = Neighborhood::default();
    if start == 0 {
        if rank == 0 {
            source = contacts(n, rigid)?;
        }
    } else {
        let path = |ext: &str| Path::new(input).join(format!("{start}-{rank}.{ext}"));
        let read = |ext: &str| fs::read(path(ext)).map_err(|e| e.to_string());
        source.apply(&Message::decode(&read("primary")?)?)?;
        stream = SlabDiffusion::from_gsl(&read("gsl")?)?;
    }
    let mut state = source.redistribute(8 * n, width, &mut world)?;
    for step in start..=stop {
        let mut arrivals = 0;
        let mut pair = false;
        let mut producer = "cut";
        if step > start {
            let old: HashSet<_> = state.owned.complexes().iter().map(|g| g.id).collect();
            let peer = mode == "cpp" || (mode == "mixed" && step % 2 == 1);
            let moved = if peer {
                producer = "cpp";
                let poses = if rigid {
                    world.exchange_rigid_motion(&state, &mut stream, DT)?
                } else {
                    world.exchange_translations(&state, &mut stream, DT)?
                };
                project(&poses, rank, n + rank)?
            } else {
                producer = "rust";
                let poses = if rigid {
                    stream.rigid_motion(&state, DT, rank)?
                } else {
                    stream.translate(&state, DT, rank)?
                };
                project(&poses, rank, rank)?
            };
            state = moved.redistribute(8 * n, width, &mut world)?;
            for group in state.owned.complexes() {
                if !old.contains(&group.id) {
                    arrivals += 1;
                    pair |= group.id == 0;
                }
            }
        }
        let path = |ext: &str| Path::new(folder).join(format!("{step}-{rank}.{ext}"));
        for (ext, bytes) in [
            ("primary", canonical(&state.owned)?),
            ("halo", canonical(&state.ghosts)?),
            ("gsl", stream.gsl_state()),
        ] {
            fs::write(path(ext), bytes).map_err(|e| e.to_string())?;
        }
        if rigid && state.owned.complexes().iter().any(|g| g.id == 0) {
            let mut pair: Vec<_> = state
                .owned
                .molecules()
                .iter()
                .filter(|m| m.complex_index == 0)
                .collect();
            pair.sort_unstable_by_key(|m| m.id);
            let [left, right] = pair.as_slice() else {
                return Err("expected a complete dimer on one owner".into());
            };
            let [x, y, z]: [f64; 3] = std::array::from_fn(|a| right.center[a] - left.center[a]);
            fs::write(path("axis"), format!("{x}\t{y}\t{z}")).map_err(|e| e.to_string())?;
        }
        let row = format!(
            "{n}\t{step}\t{rank}\t{producer}\t{}\t{}\t{}\t{arrivals}\t{}\t{}",
            state.owned.molecules().len(),
            state.owned.complexes().len(),
            state.ghosts.complexes().len(),
            usize::from(pair),
            usize::from(state.owned.complexes().iter().any(|g| g.id == 0))
        );
        fs::write(path("tsv"), row).map_err(|e| e.to_string())?;
    }
    Ok(())
}
