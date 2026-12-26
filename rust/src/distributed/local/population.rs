//! Rotate responsibility for the ordered point population pass. Births,
//! removal and placement share one RNG and cannot be sampled independently.
use super::{checksum, put, seal, take, Exchange, Model, Particle, ParticleId, Result, Simulation};
use crate::{
    complex::Complexes,
    math::{Rng, WORDS},
    Endpoint,
};

fn owner(step: u64, size: usize) -> usize {
    1 + ((step - 1) % (size - 1) as u64) as usize
}

// The population pass reads the live points and their bonds. Encounter
// weights, event counters and output state remain on the writer.
fn write_point(out: &mut Vec<u8>, p: &Particle) {
    for x in [p.id.0, p.kind as u64, p.states[0] as u64] {
        put(out, x);
    }
    for x in p.center {
        put(out, x.to_bits());
    }
}

fn read_point(model: &Model, rows: &mut &[u8]) -> Result<Particle> {
    let id = ParticleId(take(rows)?);
    let kind = take(rows)? as usize;
    let state = take(rows)? as usize;
    let template = model.templates.get(kind).ok_or("unknown population type")?;
    if template.sites.len() != 1 || state >= template.sites[0].states.len().max(1) {
        return Err("invalid population state".into());
    }
    let mut center = [0.; 3];
    for x in &mut center {
        *x = f64::from_bits(take(rows)?);
        if !x.is_finite() {
            return Err("invalid population position".into());
        }
    }
    Ok(Particle {
        id,
        kind,
        center,
        offsets: vec![[0.; 3]],
        states: vec![state],
    })
}

fn read_words(rows: &mut &[u8]) -> Result<[u32; WORDS]> {
    let mut words = [0; WORDS];
    for word in &mut words {
        let (bytes, rest) = rows.split_first_chunk::<4>().ok_or("missing edit stream")?;
        *word = u32::from_le_bytes(*bytes);
        *rows = rest;
    }
    Ok(words)
}

fn request(s: &Simulation<'_>) -> Vec<u8> {
    let ordered = !s.sites.point_slots.order.is_empty();
    let mut out = if ordered { b"NRPQ\x02" } else { b"NRPQ\x01" }.to_vec();
    for x in [
        s.model.fingerprint,
        s.iteration,
        s.next_id,
        s.population() as u64,
        s.rng.next as u64,
    ] {
        put(&mut out, x);
    }
    for word in s.rng.words {
        out.extend_from_slice(&word.to_le_bytes());
    }
    for p in &s.particles {
        write_point(&mut out, p);
    }
    for &slot in &s.sites.point_slots.order {
        put(&mut out, slot as u64);
    }
    for &(a, b) in &s.complexes.dynamic_bonds {
        put(&mut out, a.particle.0);
        put(&mut out, b.particle.0);
    }
    seal(&mut out);
    out
}

fn staged<'a>(model: &'a Model, step: u64, packet: &[u8]) -> Result<Simulation<'a>> {
    let (body, hash) = packet
        .split_last_chunk::<8>()
        .ok_or("missing population request")?;
    if checksum(body) != u64::from_le_bytes(*hash) {
        return Err("inconsistent population request".into());
    }
    let (mut rows, ordered) = match body {
        [b'N', b'R', b'P', b'Q', 1, rest @ ..] => (rest, false),
        [b'N', b'R', b'P', b'Q', 2, rest @ ..] if model.serial_point_deletions() => (rest, true),
        _ => return Err("wrong population request".into()),
    };
    if take(&mut rows)? != model.fingerprint || take(&mut rows)?.checked_add(1) != Some(step) {
        return Err("wrong population step or model".into());
    }
    let next_id = take(&mut rows)?;
    let count = take(&mut rows)?;
    let next = take(&mut rows)?;
    if next > WORDS as u64 {
        return Err("invalid population stream position".into());
    }
    let rng = Rng {
        next: next as usize,
        words: read_words(&mut rows)?,
    };
    let mut particles = Vec::new();
    for _ in 0..count {
        let p = read_point(model, &mut rows)?;
        if p.id.0 >= next_id || particles.last().is_some_and(|q: &Particle| q.id >= p.id) {
            return Err("invalid population order".into());
        }
        particles.push(p);
    }
    let mut sites = crate::assembly::SiteState::default();
    if ordered {
        let mut order = Vec::new();
        for _ in 0..count {
            order.push(take(&mut rows)? as usize);
        }
        sites.point_slots.restore(order)?;
    }
    let mut bonds = Vec::new();
    while !rows.is_empty() {
        let a = Endpoint::new(take(&mut rows)?, 0);
        let b = Endpoint::new(take(&mut rows)?, 0);
        bonds.push((a, b));
    }
    let complexes = Complexes::build(model, &particles, bonds)?;
    Ok(Simulation {
        model,
        iteration: step - 1,
        rng,
        next_id,
        particles,
        complexes,
        associations: Default::default(),
        sites,
        history: Default::default(),
        time_origin: None,
        bond_changes: vec![],
        removal_order: vec![],
    })
}

fn answer(model: &Model, step: u64, request: &[u8]) -> Result<Vec<u8>> {
    let rules = model
        .rules
        .pair
        .as_ref()
        .ok_or("population pass needs point rules")?;
    if !rules.population.active() {
        return Err("point population channels required".into());
    }
    let mut s = staged(model, step, request)?;
    // The owner returns deltas in label order. Cumulative counts stay
    // on the writer, including coupled events from earlier steps.
    s.sites.switches = model.initial_switches();
    for value in s.sites.switches.values_mut() {
        *value = 0;
    }
    let previous = s.rng.words;
    let original: Vec<_> = s.particle_ids().collect();
    let frozen = s.edit_points(rules)?;
    let mut out = edit_tag(&s).to_vec();
    put(&mut out, checksum(request));
    put(&mut out, s.rng.next as u64);
    // With no refill the cursor alone describes the new stream.
    out.push(u8::from(s.rng.words != previous));
    if s.rng.words != previous {
        for word in s.rng.words {
            out.extend_from_slice(&word.to_le_bytes());
        }
    }
    let mut kept = 0;
    for id in original {
        if s.particles.get(kept).is_some_and(|p| p.id == id) {
            out.push(if frozen[kept] { 2 } else { 1 });
            kept += 1;
        } else {
            out.push(0);
        }
    }
    put(&mut out, (s.population() - kept) as u64);
    for p in &s.particles[kept..] {
        write_point(&mut out, p);
    }
    if s.model.serial_point_deletions() {
        put(&mut out, s.sites.point_slots.retired.len() as u64);
        for &slot in &s.sites.point_slots.retired {
            put(&mut out, slot as u64);
        }
    }
    for &delta in s.sites.switches.values() {
        put(&mut out, delta as u64);
    }
    seal(&mut out);
    Ok(out)
}

fn edit_tag(s: &Simulation<'_>) -> &'static [u8] {
    if s.model.serial_point_deletions() {
        b"NRPE\x04"
    } else if s.sites.switches.is_empty() {
        b"NRPE\x02"
    } else {
        b"NRPE\x03"
    }
}

// Apply only to the writer's staged simulation. Existing coordinates,
// bonds and history stay on the writer until the motion pass commits.
fn apply(s: &mut Simulation<'_>, request_hash: u64, reply: &[u8]) -> Result<Vec<bool>> {
    let (body, hash) = reply.split_last_chunk::<8>().ok_or("missing edit reply")?;
    if checksum(body) != u64::from_le_bytes(*hash) {
        return Err("inconsistent edit reply".into());
    }
    let mut rows = body
        .strip_prefix(edit_tag(s))
        .ok_or("wrong population packet")?;
    if take(&mut rows)? != request_hash {
        return Err("stale population reply".into());
    }
    let cursor = take(&mut rows)?;
    if cursor > WORDS as u64 {
        return Err("invalid edit stream position".into());
    }
    let (refilled, rest) = rows.split_first().ok_or("missing population stream flag")?;
    rows = rest;
    match refilled {
        0 if cursor >= s.rng.next as u64 => (),
        1 => s.rng.words = read_words(&mut rows)?,
        _ => return Err("invalid population stream update".into()),
    }
    s.rng.next = cursor as usize;
    let flags = rows
        .split_off(..s.population())
        .ok_or("missing edit decisions")?;
    let mut removed = Vec::with_capacity(s.population());
    let mut frozen = Vec::with_capacity(s.population());
    for (p, &flag) in s.particles.iter().zip(flags) {
        if flag > 2 || (flag != 1 && s.complexes.linked(p.id)) {
            return Err("invalid point population decision".into());
        }
        removed.push(flag == 0);
        if flag != 0 {
            frozen.push(flag == 2);
        }
    }
    if s.model.serial_point_deletions() && removed.contains(&true) {
        return Err("serial point deletion must keep slots through motion".into());
    }
    s.compact_points(&removed)?;
    let children = take(&mut rows)?;
    if children > s.population() as u64 {
        return Err("more children than eligible parents".into());
    }
    let rules = s.model.rules.pair.as_ref().ok_or("expected point rules")?;
    for _ in 0..children {
        let p = read_point(s.model, &mut rows)?;
        if p.id.0 != s.next_id
            || p.offsets != [[0.; 3]]
            || !p.inside(s.model.size)
            || !(rules.population.births.iter().any(|r| p.matches(r.child))
                || rules
                    .population
                    .sources
                    .iter()
                    .any(|&(pat, _)| p.matches(pat)))
        {
            return Err("unexpected child in edit reply".into());
        }
        s.next_id = s
            .next_id
            .checked_add(1)
            .ok_or("particle ID limit reached")?;
        s.particles.push(p);
        frozen.push(true);
    }
    if s.model.serial_point_deletions() {
        let mut selected = std::collections::BTreeSet::new();
        for _ in 0..take(&mut rows)? {
            let i = take(&mut rows)? as usize;
            let p = s
                .particles
                .get(i)
                .ok_or("unknown point selected for deletion")?;
            if s.complexes.linked(p.id)
                || !selected.insert(i)
                || !rules
                    .population
                    .deaths
                    .iter()
                    .any(|(pat, _)| p.matches(*pat))
            {
                return Err("invalid selected serial point deletion".into());
            }
            s.sites.point_slots.retired.push(i);
        }
    }
    for value in s.sites.switches.values_mut() {
        *value = value
            .checked_add(take(&mut rows)? as i64)
            .ok_or("population observable limit reached")?;
    }
    if !rows.is_empty() {
        return Err("trailing population reply".into());
    }
    Ok(frozen)
}

pub(super) fn dispatch(s: &mut Simulation<'_>, team: &mut dyn Exchange) -> Result<Vec<bool>> {
    let step = s.iteration + 1;
    let target = owner(step, team.size());
    let mut requests = vec![Vec::new(); team.size()];
    requests[target] = request(s);
    let bytes = requests[target].len();
    let hash = checksum(&requests[target]);
    if !team.scatter_work(requests)?.is_empty() {
        return Err("misrouted population request".into());
    }
    let replies = team.collect_work(Vec::new())?;
    if replies.len() != team.size()
        || replies
            .iter()
            .enumerate()
            .any(|(i, p)| p.is_empty() == (i == target))
    {
        return Err("wrong population decision owner".into());
    }
    let (before, next) = (s.population(), s.next_id);
    let frozen = apply(s, hash, &replies[target])?;
    if std::env::var("NERDSS_MPI_PROFILE").as_deref() == Ok("1") {
        let births = (s.next_id - next) as usize;
        eprintln!("population_bytes {step} {bytes} {}", replies[target].len());
        // Serial deletions stay in the array until motion. Only free
        // selections have run at this point, before catalytic release.
        let deaths = before + births - s.population() + s.sites.point_slots.retired.len();
        eprintln!("population_edits {step} {target} {births} {deaths}");
    }
    Ok(frozen)
}

pub(super) fn serve(m: &Model, step: u64, team: &mut dyn Exchange) -> Result<()> {
    let packet = team.scatter_work(Vec::new())?;
    let result = if owner(step, team.size()) == team.rank() {
        answer(m, step, &packet)?
    } else if packet.is_empty() {
        vec![]
    } else {
        return Err("wrong population request destination".into());
    };
    if !team.collect_work(result)?.is_empty() {
        return Err("unexpected population response".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotating_deletions_preserve_the_live_bond_and_next_visit_order() {
        let dir = std::env::temp_dir().join(format!("nerdss-retire-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("model.inp");
        let input = include_str!("../../../tests/fixtures/turnover/bound_parent.inp")
            .replace(
                "    A : 1\n    R : 1\n    RNA : 0",
                "    RNA : 1\n    A : 1\n    R : 1",
            )
            .replace(
                "A(a!*).R(r!*) -> A(a!*).R(r!*) + RNA(a)",
                "RNA(a) -> NULL\n    observeLabel = sinks",
            );
        std::fs::write(&file, input).unwrap();
        let model =
            Model::load_with_template_dir(&file, "../sample_inputs/VALIDATE_SUITE/clock_model")
                .unwrap()
                .with_serial_neighbors()
                .unwrap();
        let rules = model.rules.pair.as_ref().unwrap();
        let mut reference =
            Simulation::with_coordinates(&model, 123, "tests/fixtures/turnover/bound_parent.txt")
                .unwrap();
        let mut trial = reference.clone();
        assert_eq!(trial.sites.switches["sinks"], 1);
        for step in 1..=6 {
            let packet = request(&trial);
            assert_eq!(&packet[..4], b"NRPQ");
            assert_eq!(packet[4], if step == 1 { 1 } else { 2 });
            let reply = answer(&model, step, &packet).unwrap();
            assert!(reply.starts_with(b"NRPE\x04"));
            let frozen = apply(&mut trial, checksum(&packet), &reply).unwrap();
            assert_eq!(
                trial.sites.point_slots.retired.len(),
                usize::from(step == 1)
            );
            assert_eq!(trial.sites.switches["sinks"], 0);
            trial
                .move_pairs(rules, frozen, Simulation::nearby_sites, None)
                .unwrap();
            reference.step().unwrap();
            assert_eq!(trial.snapshot(), reference.snapshot());
            assert_eq!(trial.sites.point_slots.order, [1, 0]);
            assert!(trial.sites.point_slots.retired.is_empty());
            assert_eq!(trial.links().count(), 1);
        }
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn rotating_edits_preserve_native_stream_and_survivor_order() {
        let dir = std::env::temp_dir().join(format!("nerdss-rotation-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("model.inp");
        let input = include_str!("../../../tests/fixtures/turnover/bound_parent.inp")
            .replace("end reactions", "RNA(a) -> NULL\nrate = 1e9\nend reactions");
        std::fs::write(&file, input).unwrap();
        let model =
            Model::load_with_template_dir(&file, "../sample_inputs/VALIDATE_SUITE/clock_model")
                .unwrap();
        let rules = model.rules.pair.as_ref().unwrap();
        let mut reference =
            Simulation::with_coordinates(&model, 123, "tests/fixtures/turnover/bound_parent.txt")
                .unwrap();
        let mut trial = reference.clone();
        for step in 1..=10 {
            let packet = request(&trial);
            let bytes = packet.as_slice();
            assert!(bytes.len() < trial.snapshot().len());
            let reply = answer(&model, step, bytes).unwrap();
            let mut refill = trial.clone();
            refill.rng.next = WORDS;
            let packet = request(&refill);
            let full = answer(&model, step, &packet).unwrap();
            let mut direct = refill.clone();
            direct.edit_points(rules).unwrap();
            apply(&mut refill, checksum(&packet), &full).unwrap();
            assert_eq!(refill.snapshot(), direct.snapshot());
            if step > 1 {
                assert!(full.len() >= WORDS * 4);
            }
            assert!(answer(&model, step + 1, bytes).is_err());
            assert!(apply(&mut trial.clone(), checksum(bytes) ^ 1, &reply).is_err());
            let frozen = apply(&mut trial, checksum(bytes), &reply).unwrap();
            trial
                .move_pairs(rules, frozen, Simulation::nearby_sites, None)
                .unwrap();
            reference.step().unwrap();
            assert_eq!(trial.snapshot(), reference.snapshot());
            assert_eq!(owner(step, 4), (step as usize - 1) % 3 + 1);
        }
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
