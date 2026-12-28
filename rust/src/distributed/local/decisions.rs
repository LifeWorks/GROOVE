//! Compute point encounter probabilities in a single collective round per
//! nonempty step. The writer interleaves selection and motion as in serial.
use super::{put, seal, take, Exchange, Model, Partition, Result, Simulation};
use crate::{
    binding::{Batch, Evaluation, Job},
    checksum, Encounter,
};
use std::cell::RefCell;
pub(super) mod contests;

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
    let mut data = b"NRDC\x04".to_vec();
    for n in [model.fingerprint, step, rank as u64] {
        put(&mut data, n);
    }
    data
}
fn task(model: &Model, step: u64, rank: usize, jobs: &[Job]) -> Vec<u8> {
    let mut data = header(model, step, rank);
    put(&mut data, jobs.len() as u64);
    for &(rule, c, prior) in jobs {
        for n in [
            rule as u64,
            c.a.particle.0,
            c.b.particle.0,
            c.distance.to_bits(),
            u64::from(prior.is_some()),
        ] {
            put(&mut data, n);
        }
        if let Some(e) = prior {
            for x in [e.distance(), e.probability(), e.weight()] {
                put(&mut data, x.to_bits());
            }
        }
    }
    seal(&mut data);
    data
}
fn answer(model: &Model, step: u64, rank: usize, packet: &[u8]) -> Result<Vec<u8>> {
    let mut rows = checked(packet)?
        .strip_prefix(header(model, step, rank).as_slice())
        .ok_or("wrong batch destination")?;
    let count = take(&mut rows)?;
    let mut reply = header(model, step, rank);
    put(&mut reply, checksum(packet));
    for _ in 0..count {
        let rule = take(&mut rows)?;
        let a = take(&mut rows)?;
        let b = take(&mut rows)?;
        let d = f64::from_bits(take(&mut rows)?);
        if a >= b || !d.is_finite() || d < 0. {
            return Err("invalid point contact".into());
        }
        let Some(k) = model
            .rules
            .pair
            .as_ref()
            .and_then(|r| r.entries.get(rule as usize))
            .map(|r| &r.kernel)
        else {
            return Err("unknown point reaction".into());
        };
        let prior = match take(&mut rows)? {
            0 => None,
            1 => {
                let mut read = || take(&mut rows).map(f64::from_bits);
                let old = Encounter::transferred(k, read()?, read()?, read()?)?;
                if old.probability() == 1. {
                    return Err("invalid previous encounter".into());
                }
                Some(old)
            }
            _ => return Err("invalid history flag".into()),
        };
        match k.selection_encounter(d, prior) {
            Ok(Some(event)) => {
                put(&mut reply, 1);
                put(&mut reply, event.probability().to_bits());
                put(&mut reply, event.weight().to_bits());
            }
            Ok(None) => put(&mut reply, 0),
            Err(_) => put(&mut reply, 2),
        }
    }
    if !rows.is_empty() {
        return Err("trailing contact request".into());
    }
    seal(&mut reply);
    Ok(reply)
}
fn decode(
    m: &Model,
    step: u64,
    rank: usize,
    reply: &[u8],
    request_hash: u64,
    jobs: &[Job],
) -> Result<Vec<Evaluation>> {
    let mut rows = checked(reply)?
        .strip_prefix(header(m, step, rank).as_slice())
        .ok_or("wrong batch sender")?;
    if take(&mut rows)? != request_hash {
        return Err("mismatched batch".into());
    }
    let mut out = Vec::with_capacity(jobs.len());
    for &(rule, c, _) in jobs {
        let k = &m.rules.pair.as_ref().unwrap().entries[rule].kernel;
        out.push(match take(&mut rows)? {
            0 => Evaluation::Ready(None),
            1 => Evaluation::Ready(Some(Encounter::transferred(
                k,
                c.distance,
                f64::from_bits(take(&mut rows)?),
                f64::from_bits(take(&mut rows)?),
            )?)),
            2 => Evaluation::Deferred,
            _ => return Err("bad decision state".into()),
        });
    }
    if !rows.is_empty() {
        return Err("trailing contact reply".into());
    }
    Ok(out)
}

pub(super) fn serve(m: &Model, step: u64, team: &mut dyn Exchange) -> Result<()> {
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
    Ok(())
}

pub(super) fn dispatch(
    s: &mut Simulation<'_>,
    team: &mut dyn Exchange,
    domain: Partition,
    competing: bool,
    edits: bool,
    contests: bool,
) -> Result<()> {
    let m = s.model;
    let pair = m.rules.pair.as_ref().ok_or("expected pair model")?;
    let step = s.iteration + 1;
    let mut trial = s.clone();
    let frozen = if edits {
        Some(super::population::dispatch(&mut trial, team)?)
    } else {
        None
    };
    let team = RefCell::new(team);
    let mut decide = |jobs: &[Job]| {
        let mut world = team.borrow_mut();
        let n = domain.ranks;
        if jobs.is_empty() {
            if world.scatter_work(vec![vec![0]; n])? != [0] {
                return Err("bad decision terminator".into());
            }
            return Ok(Vec::new());
        }
        let parts = Partition::new(jobs.len(), jobs.len().min(n - 1))?;
        let chunks = (0..parts.ranks).map(|rank| &jobs[parts.owned(rank).unwrap()]);
        let mut packets = vec![vec![]; n];
        for (i, chunk) in chunks.clone().enumerate() {
            packets[i + 1] = task(m, step, i + 1, chunk);
        }
        // Keep only the request identities while the transport owns the buffers.
        let hashes: Vec<_> = packets.iter().map(|p| checksum(p)).collect();
        if !world.scatter_work(packets)?.is_empty() {
            return Err("misrouted decision".into());
        }
        let replies = world.collect_work(Vec::new())?;
        if replies.len() != n
            || replies
                .iter()
                .enumerate()
                .any(|(rank, r)| r.is_empty() != (rank == 0 || rank > chunks.len()))
        {
            return Err("missing or unexpected decision sender".into());
        }
        let mut values = Vec::with_capacity(jobs.len());
        for (i, chunk) in chunks.enumerate() {
            values.extend(decode(
                m,
                step,
                i + 1,
                &replies[i + 1],
                hashes[i + 1],
                chunk,
            )?);
        }
        if std::env::var("NERDSS_MPI_PROFILE").as_deref() == Ok("1") {
            let metric = if competing {
                "candidate_contacts"
            } else {
                "isolated_contacts"
            };
            eprintln!("{metric} {step} {}", jobs.len());
            eprintln!(
                "reweighted_contacts {step} {}",
                jobs.iter().filter(|j| j.2.is_some()).count()
            );
            eprintln!("contact_batches {step} 1");
        }
        Ok(values)
    };
    let search = |state: &Simulation<'_>, cutoff, busy: &[bool]| {
        state.routed_contacts(cutoff, domain, *team.borrow_mut(), Some(busy))
    };
    let mut resolve =
        |slot, rows: &[(f64, f64)]| contests::dispatch(m, step, *team.borrow_mut(), slot, rows);
    let batch = Some(Batch {
        resolve: if contests { Some(&mut resolve) } else { None },
        competing,
        evaluate: &mut decide,
    });
    if let Some(frozen) = frozen {
        trial.move_pairs(pair, frozen, search, batch)?;
    } else {
        trial.step_pair_by(pair, search, batch)?;
    }
    if contests
        && team
            .borrow_mut()
            .scatter_work(vec![vec![0]; domain.ranks])?
            != [0]
    {
        return Err("bad contest terminator".into());
    }
    *s = trial;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn batched_fresh_and_weighted_probabilities_reject_misrouting() {
        let m = Model::load("tests/fixtures/pair/short.inp").unwrap();
        let s = Simulation::with_coordinates(&m, 123, "tests/fixtures/pair/contact.txt").unwrap();
        let k = &m.rules.pair.as_ref().unwrap().entries[0].kernel;
        let c = s.nearby_sites(k.cutoff()).unwrap()[0];
        let prior = k.encounter(c.distance, None).unwrap();
        let jobs = [(0, c, None), (0, c, prior)];
        let req = task(&m, 7, 2, &jobs);
        let mut reply = answer(&m, 7, 2, &req).unwrap();
        let values = decode(&m, 7, 2, &reply, checksum(&req), &jobs).unwrap();
        for ((_, c, old), v) in jobs.into_iter().zip(values) {
            let expected = k.encounter(c.distance, old).unwrap().unwrap();
            let Evaluation::Ready(Some(v)) = v else {
                panic!("missing probability")
            };
            assert_eq!(
                (v.weight(), v.probability()),
                (expected.weight(), expected.probability())
            );
        }
        assert!(answer(&m, 6, 2, &req).is_err());
        assert!(answer(&m, 7, 1, &req).is_err());
        assert!(decode(
            &m,
            7,
            2,
            &reply,
            checksum(&task(&m, 7, 2, &jobs[..1])),
            &jobs
        )
        .is_err());
        reply.pop();
        assert!(decode(&m, 7, 2, &reply, checksum(&req), &jobs).is_err());
    }

    #[test]
    fn competing_candidates_preserve_selection_and_releases() {
        for (name, xyz, first) in [
            ("chain", "chain", 4),
            ("competition/release", "competition/contact", 2),
        ] {
            let m = Model::load(format!("tests/fixtures/fiber/{name}.inp")).unwrap();
            let rules = m.rules.pair.as_ref().unwrap();
            let mut serial =
                Simulation::with_coordinates(&m, 1, format!("tests/fixtures/fiber/{xyz}.txt"))
                    .unwrap();
            let mut distributed = serial.clone();
            for step in 1..=32 {
                let mut evaluate = |jobs: &[Job]| {
                    if step == 1 {
                        assert_eq!(jobs.len(), first);
                    }
                    let req = task(&m, step, 1, jobs);
                    let reply = answer(&m, step, 1, &req)?;
                    let mut values = decode(&m, step, 1, &reply, checksum(&req), jobs)?;
                    // Cover the writer fallback without changing the draws.
                    if step % 3 == 0 {
                        if let Some(slot) = values.first_mut() {
                            *slot = Evaluation::Deferred;
                        }
                    }
                    Ok(values)
                };
                distributed
                    .step_pair_by(
                        rules,
                        |s, cutoff, _| s.nearby_sites(cutoff),
                        Some(Batch {
                            resolve: Some(&mut |_, rows| Ok(contests::winner(rows))),
                            competing: true,
                            evaluate: &mut evaluate,
                        }),
                    )
                    .unwrap();
                serial.step().unwrap();
                assert_eq!(distributed.snapshot(), serial.snapshot(), "{name} {step}");
            }
        }
    }
}
