//! Ordered hand-off for isolated, optionally reweighted bulk pairs. The next
//! uniform depends on whether the current endpoint diffuses, so keep the
//! hand-off synchronous. Shared endpoints stay with the writer.
use super::{put, seal, take, Exchange, Model, Partition, Result, Simulation};
use crate::{checksum, pair::Kernel, Contact, Encounter};
use std::cell::RefCell;

fn checked(data: &[u8]) -> Result<&[u8]> {
    let (body, hash) = data
        .split_last_chunk::<8>()
        .ok_or("short decision packet")?;
    if checksum(body) != u64::from_le_bytes(*hash) {
        return Err("bad decision checksum".into());
    }
    Ok(body)
}
fn header(model: &Model, step: u64, rank: usize) -> Vec<u8> {
    let mut data = b"NRDC\x02".to_vec();
    for n in [model.fingerprint, step, rank as u64] {
        put(&mut data, n);
    }
    data
}
fn task(
    model: &Model,
    step: u64,
    rank: usize,
    rule: usize,
    c: Contact,
    draw: f64,
    prior: Option<Encounter>,
) -> Vec<u8> {
    let mut data = header(model, step, rank);
    for n in [
        rule as u64,
        c.a.particle.0,
        c.b.particle.0,
        c.distance.to_bits(),
        draw.to_bits(),
    ] {
        put(&mut data, n);
    }
    if let Some(e) = prior {
        for x in [e.distance(), e.probability(), e.weight()] {
            put(&mut data, x.to_bits());
        }
    }
    seal(&mut data);
    data
}
fn answer(model: &Model, step: u64, rank: usize, packet: &[u8]) -> Result<Vec<u8>> {
    let mut rows = checked(packet)?
        .strip_prefix(header(model, step, rank).as_slice())
        .ok_or("wrong decision destination")?;
    let rule = take(&mut rows)?;
    let a = take(&mut rows)?;
    let b = take(&mut rows)?;
    let d = f64::from_bits(take(&mut rows)?);
    let draw = f64::from_bits(take(&mut rows)?);
    if a >= b || !(0. ..=1.).contains(&draw) {
        return Err("invalid isolated contact".into());
    }
    let rule = model
        .rules
        .pair
        .as_ref()
        .and_then(|r| r.entries.get(rule as usize))
        .ok_or("unknown contact rule")?;
    let Kernel::Bulk(k) = rule.kernel else {
        return Err("expected bulk kernel".into());
    };
    let prior = if rows.is_empty() {
        None
    } else {
        let mut read = || take(&mut rows).map(f64::from_bits);
        let old = Encounter::transferred_bulk(k, read()?, read()?, read()?)?;
        if !rows.is_empty() || old.probability() == 1. {
            return Err("invalid previous bulk encounter".into());
        }
        Some(old)
    };
    let mut reply = packet.to_vec();
    if let Some(event) = k.encounter(d, prior)? {
        let probability = event.probability();
        let mut scan = crate::selection::Selection::first(model.force_assoc);
        scan.consider((), probability, if probability == 1. { 0. } else { draw });
        put(&mut reply, if scan.picked.is_some() { 2 } else { 1 });
        put(&mut reply, probability.to_bits());
        put(&mut reply, event.weight().to_bits());
    } else {
        put(&mut reply, 0);
    }
    seal(&mut reply);
    Ok(reply)
}

fn decode(
    reply: &[u8],
    request: &[u8],
    kernel: &Kernel,
    d: f64,
) -> Result<(Option<Encounter>, bool)> {
    let mut rows = checked(reply)?
        .strip_prefix(request)
        .ok_or("mismatched contact reply")?;
    let state = take(&mut rows)?;
    let event = match state {
        0 => None,
        1 | 2 => {
            let Kernel::Bulk(k) = kernel else {
                return Err("expected bulk reply".into());
            };
            Some(Encounter::transferred_bulk(
                *k,
                d,
                f64::from_bits(take(&mut rows)?),
                f64::from_bits(take(&mut rows)?),
            )?)
        }
        _ => return Err("bad decision state".into()),
    };
    if !rows.is_empty() {
        return Err("trailing contact reply".into());
    }
    Ok((event, state == 2))
}

// Empty means another rank owns this decision. A single zero ends the step.
pub(super) fn serve(m: &Model, step: u64, team: &mut dyn Exchange) -> Result<()> {
    loop {
        let data = team.scatter_work(Vec::new())?;
        if data == [0] {
            return Ok(());
        }
        let response = if data.is_empty() {
            Vec::new()
        } else {
            answer(m, step, team.rank(), &data)?
        };
        if !team.collect_work(response)?.is_empty() {
            return Err("unexpected decision replies".into());
        }
    }
}

pub(super) fn dispatch(
    s: &mut Simulation<'_>,
    team: &mut dyn Exchange,
    domain: Partition,
) -> Result<()> {
    let m = s.model;
    let pair = m.rules.pair.as_ref().ok_or("expected pair model")?;
    let step = s.iteration + 1;
    let mut trial = s.clone();
    let team = RefCell::new(team);
    let mut count = 0;
    let mut repeated = 0;
    let mut decide = |rule: usize, c: Contact, draw: f64, prior: Option<Encounter>| {
        let mut world = team.borrow_mut();
        let dest = 1 + count % (domain.ranks - 1);
        count += 1;
        let request = task(m, step, dest, rule, c, draw, prior);
        repeated += usize::from(prior.is_some());
        let mut packets = vec![vec![]; domain.ranks];
        packets[dest] = request.clone();
        if !world.scatter_work(packets)?.is_empty() {
            return Err("misrouted decision".into());
        }
        let replies = world.collect_work(Vec::new())?;
        if replies.len() != domain.ranks
            || replies
                .iter()
                .enumerate()
                .any(|(r, p)| r != dest && !p.is_empty())
        {
            return Err("unexpected decision sender".into());
        }
        decode(
            &replies[dest],
            &request,
            &pair.entries[rule].kernel,
            c.distance,
        )
    };
    trial.step_pair_by(
        pair,
        |state, cutoff| state.routed_contacts(cutoff, domain, *team.borrow_mut()),
        Some(&mut decide),
    )?;
    if team
        .into_inner()
        .scatter_work(vec![vec![0]; domain.ranks])?
        != [0]
    {
        return Err("bad decision terminator".into());
    }
    if count > 0 && std::env::var("NERDSS_MPI_PROFILE").as_deref() == Ok("1") {
        eprintln!("isolated_contacts {step} {count}");
        if repeated > 0 {
            eprintln!("reweighted_contacts {step} {repeated}");
        }
    }
    *s = trial;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_encounter_decisions_use_the_same_probability_and_validate_route() {
        let mut m = Model::load("tests/fixtures/pair/short.inp").unwrap();
        for force in [false, true] {
            m.force_assoc = force;
            let s =
                Simulation::with_coordinates(&m, 123, "tests/fixtures/pair/contact.txt").unwrap();
            let kernel = &m.rules.pair.as_ref().unwrap().entries[0].kernel;
            let c = s.nearby_sites(kernel.cutoff()).unwrap()[0];
            let expected = kernel.encounter(c.distance, None).unwrap().unwrap();
            for draw in [0., expected.probability(), 1.] {
                let weighted = task(&m, 7, 2, 0, c, draw, Some(expected));
                let reply = answer(&m, 7, 2, &weighted).unwrap();
                let actual = decode(&reply, &weighted, kernel, c.distance)
                    .unwrap()
                    .0
                    .unwrap();
                let serial = kernel
                    .encounter(c.distance, Some(expected))
                    .unwrap()
                    .unwrap();
                assert_eq!(
                    (actual.probability(), actual.weight()),
                    (serial.probability(), serial.weight())
                );
                let job = task(&m, 7, 2, 0, c, draw, None);
                let mut reply = answer(&m, 7, 2, &job).unwrap();
                let (event, chosen) = decode(&reply, &job, kernel, c.distance).unwrap();
                assert_eq!(event.unwrap().probability(), expected.probability());
                assert_eq!(chosen, force || draw < expected.probability());
                assert!(answer(&m, 7, 1, &job).is_err());
                assert!(answer(&m, 6, 2, &job).is_err());
                reply.pop();
                assert!(decode(&reply, &job, kernel, c.distance).is_err());
            }
        }
    }
}
