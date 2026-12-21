//! Rotate responsibility for the ordered point population pass. Births,
//! removal and placement share one RNG and cannot be sampled independently.
use super::{
    checksum, put, read_member, seal, take, write_particle, Exchange, Model, Result, Simulation,
};
use crate::math::WORDS;

fn owner(step: u64, size: usize) -> usize {
    1 + ((step - 1) % (size - 1) as u64) as usize
}

fn answer(model: &Model, step: u64, request: &[u8]) -> Result<Vec<u8>> {
    let rules = model
        .rules
        .pair
        .as_ref()
        .ok_or("population pass needs point rules")?;
    let text = std::str::from_utf8(request).map_err(|_| "invalid point edit request")?;
    let mut s = Simulation::decode(model, text)?;
    if s.iteration.checked_add(1) != Some(step) || !rules.population.active() {
        return Err("wrong population step".into());
    }
    let original: Vec<_> = s.particle_ids().collect();
    let frozen = s.edit_points(rules)?;
    let mut out = b"NRPE\x01".to_vec();
    put(&mut out, checksum(request));
    put(&mut out, s.rng.next as u64);
    for word in s.rng.words {
        out.extend_from_slice(&word.to_le_bytes());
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
        write_particle(&mut out, p);
        put(&mut out, p.states[0] as u64);
    }
    seal(&mut out);
    Ok(out)
}

// Apply only to the writer's staged simulation. Existing coordinates,
// bonds and history stay on the writer until the motion pass commits.
fn apply(s: &mut Simulation<'_>, request_hash: u64, reply: &[u8]) -> Result<Vec<bool>> {
    let (body, hash) = reply.split_last_chunk::<8>().ok_or("missing edit reply")?;
    if checksum(body) != u64::from_le_bytes(*hash) {
        return Err("inconsistent edit reply".into());
    }
    let mut rows = body
        .strip_prefix(b"NRPE\x01")
        .ok_or("wrong population packet")?;
    if take(&mut rows)? != request_hash {
        return Err("stale population reply".into());
    }
    let cursor = take(&mut rows)?;
    if cursor > WORDS as u64 {
        return Err("invalid edit stream position".into());
    }
    s.rng.next = cursor as usize;
    for word in &mut s.rng.words {
        let (bytes, rest) = rows.split_first_chunk::<4>().ok_or("missing edit stream")?;
        *word = u32::from_le_bytes(*bytes);
        rows = rest;
    }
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
    s.compact_points(&removed)?;
    let children = take(&mut rows)?;
    if children > s.population() as u64 {
        return Err("more children than eligible parents".into());
    }
    let rules = s.model.rules.pair.as_ref().ok_or("expected point rules")?;
    for _ in 0..children {
        let mut p = read_member(s.model, &mut rows)?;
        p.states.push(take(&mut rows)? as usize);
        if p.id.0 != s.next_id
            || p.offsets != [[0.; 3]]
            || !p.inside(s.model.size)
            || !rules.population.births.iter().any(|r| p.matches(r.child))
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
    if !rows.is_empty() {
        return Err("trailing population reply".into());
    }
    Ok(frozen)
}

pub(super) fn dispatch(s: &mut Simulation<'_>, team: &mut dyn Exchange) -> Result<Vec<bool>> {
    let step = s.iteration + 1;
    let target = owner(step, team.size());
    let mut requests = vec![Vec::new(); team.size()];
    requests[target] = s.snapshot().into_bytes();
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
        eprintln!(
            "population_edits {step} {target} {births} {}",
            before + births - s.population()
        );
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
            let request = trial.snapshot();
            let bytes = request.as_bytes();
            let reply = answer(&model, step, bytes).unwrap();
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
