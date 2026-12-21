//! Partition one ordered draw list. A later worker's hit is provisional
//! until every earlier part of the list has returned.
use super::{checked, checksum, header, put, seal, take, Exchange, Model, Partition, Result};

pub(super) fn winner(rows: &[(f64, f64)]) -> Option<usize> {
    rows.iter().position(|&(p, draw)| p == 1. || draw < p)
}

fn task(model: &Model, step: u64, rank: usize, slot: usize, rows: &[(f64, f64)]) -> Vec<u8> {
    let mut data = header(model, step, rank);
    data[..4].copy_from_slice(b"NRCT");
    put(&mut data, slot as u64);
    for &(p, draw) in rows {
        put(&mut data, p.to_bits());
        put(&mut data, draw.to_bits());
    }
    seal(&mut data);
    data
}

fn answer(model: &Model, step: u64, rank: usize, data: &[u8]) -> Result<Vec<u8>> {
    let mut tag = header(model, step, rank);
    tag[..4].copy_from_slice(b"NRCT");
    let mut body = checked(data)?
        .strip_prefix(tag.as_slice())
        .ok_or("wrong contest recipient")?;
    let _slot = take(&mut body)?;
    let mut rows = Vec::new();
    while !body.is_empty() {
        let p = f64::from_bits(take(&mut body)?);
        let draw = f64::from_bits(take(&mut body)?);
        if !p.is_finite() || !draw.is_finite() {
            return Err("invalid contest inputs".into());
        }
        rows.push((p, draw));
    }
    let mut reply = Vec::new();
    put(&mut reply, checksum(data));
    put(&mut reply, winner(&rows).map_or(0, |i| i as u64 + 1));
    seal(&mut reply);
    Ok(reply)
}

pub(in crate::distributed::local) fn serve(
    model: &Model,
    step: u64,
    team: &mut dyn Exchange,
) -> Result<()> {
    loop {
        let data = team.scatter_work(Vec::new())?;
        if data == [0] {
            return Ok(());
        }
        let reply = if data.is_empty() {
            Vec::new()
        } else {
            answer(model, step, team.rank(), &data)?
        };
        if !team.collect_work(reply)?.is_empty() {
            return Err("unexpected contest reply on worker".into());
        }
    }
}

fn reduce(replies: &[Vec<u8>], hashes: &[u64], parts: Partition) -> Result<Option<usize>> {
    if replies.len() != hashes.len() || !replies[0].is_empty() {
        return Err("wrong contest worker count".into());
    }
    let mut first = None;
    for (rank, data) in replies.iter().enumerate().skip(1) {
        let Some(range) = parts.owned(rank - 1) else {
            if !data.is_empty() {
                return Err("reply from idle contest worker".into());
            }
            continue;
        };
        let mut body = checked(data)?;
        if take(&mut body)? != hashes[rank] {
            return Err("unexpected contest sender".into());
        }
        let choice = take(&mut body)?;
        if !body.is_empty() || choice > range.len() as u64 {
            return Err("invalid contest choice".into());
        }
        if choice > 0 && first.is_none() {
            first = Some(range.start + choice as usize - 1);
        }
    }
    Ok(first)
}

pub(super) fn dispatch(
    model: &Model,
    step: u64,
    team: &mut dyn Exchange,
    slot: usize,
    rows: &[(f64, f64)],
) -> Result<Option<usize>> {
    let parts = Partition::new(rows.len(), rows.len().min(team.size() - 1))?;
    let mut tasks = vec![Vec::new(); team.size()];
    for i in 0..parts.ranks {
        let slice = &rows[parts.owned(i).unwrap()];
        tasks[i + 1] = task(model, step, i + 1, slot, slice);
    }
    let hashes: Vec<_> = tasks.iter().map(|t| checksum(t)).collect();
    if !team.scatter_work(tasks)?.is_empty() {
        return Err("writer received contest work".into());
    }
    let replies = team.collect_work(Vec::new())?;
    let choice = reduce(&replies, &hashes, parts)?;
    if std::env::var("NERDSS_MPI_PROFILE").as_deref() == Ok("1") {
        eprintln!(
            "contest {step} {slot} {} {} {}",
            rows.len(),
            parts.ranks,
            choice.map_or(0, |i| i + 1)
        );
    }
    Ok(choice)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn earliest_hit_wins_across_worker_partitions() {
        let model = Model::load("tests/fixtures/pair/short.inp").unwrap();
        for rows in [
            [(0., 0.), (0.2, 0.2), (1., 1.)],
            [(0.3, 0.1), (0.8, 0.2), (1., 0.)],
            [(0., 0.), (0.3, 0.3), (0.1, 0.6)],
        ] {
            for workers in 1..=3 {
                let parts = Partition::new(rows.len(), workers).unwrap();
                let mut replies = vec![Vec::new(); 5];
                let mut hashes = vec![0; 5];
                for i in 0..workers {
                    let chunk = &rows[parts.owned(i).unwrap()];
                    let packet = task(&model, 12, i + 1, 17, chunk);
                    hashes[i + 1] = checksum(&packet);
                    replies[i + 1] = answer(&model, 12, i + 1, &packet).unwrap();
                }
                assert_eq!(reduce(&replies, &hashes, parts).unwrap(), winner(&rows));
                replies.swap(1, 2);
                assert!(reduce(&replies, &hashes, parts).is_err());
            }
        }
    }
}
