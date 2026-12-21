//! Merge one distributed output segment, retaining only one snapshot.
mod changes;
use super::{inputs, Result, Write};
use std::collections::BTreeMap;
const HEADER: &str = "step\tid\tkind\tx\ty\tz\tpartner";

type Frame = BTreeMap<u64, (usize, Option<u64>, String)>;

pub(super) fn run(mode: &str, args: &[String], out: &mut dyn Write) -> Result<()> {
    let [option, count, folder] = args else {
        return Err(format!("use {mode} --ranks N DIR").into());
    };
    let n = count.parse::<usize>()?;
    if option != "--ranks" || n == 0 {
        return Err("expected a positive rank count".into());
    }
    let files = |prefix: &str| {
        inputs(
            &(0..n)
                .map(|r| format!("{folder}/{prefix}-{r}.tsv"))
                .collect::<Vec<_>>(),
        )
    };
    let mut poses = files("particles")?;
    let mut events = files("events")?;
    let mut next = vec![];
    let mut site_states = None;
    let extended = format!("{HEADER}\tstate");
    for (p, e) in poses.iter_mut().zip(&mut events) {
        let state = match p.next()?.as_deref() {
            Some(HEADER) => false,
            Some(s) if s == extended => true,
            _ => return Err("invalid distributed particle header".into()),
        };
        if site_states
            .replace(state)
            .is_some_and(|previous| previous != state)
            || !e
                .next()?
                .is_some_and(|s| s.starts_with("step\tparticles\tdimers\t"))
        {
            return Err("invalid distributed table header".into());
        }
        next.push(p.next()?);
    }
    let stateful = site_states.unwrap_or(false);
    let mut log = if mode == "changes" {
        Some(changes::Changes::new(n, folder)?)
    } else {
        writeln!(out, "{}", if stateful { &extended } else { HEADER })?;
        None
    };
    let mut previous = None;
    let mut latest = None;
    loop {
        let mut step = None;
        let mut expected = vec![];
        let mut summaries = vec![];
        for e in &mut events {
            if let Some(row) = e.next()? {
                let mut fields = row.split('\t');
                let t = fields.next().ok_or("missing event step")?.parse::<u64>()?;
                if step.replace(t).is_some_and(|s| s != t) {
                    return Err("rank step mismatch".into());
                }
                expected.push(
                    fields
                        .next()
                        .ok_or("missing particle count")?
                        .parse::<usize>()?,
                );
                if log.is_some() {
                    summaries.push(changes::Counts::parse(fields)?);
                }
            }
        }
        let Some(t) = step else { break };
        if expected.len() != n || previous.is_some_and(|last| Some(last) != t.checked_sub(1)) {
            return Err("incomplete rank event sequence".into());
        }
        let mut frame = Frame::new();
        let mut counts = vec![0usize; n];
        for r in 0..n {
            while let Some(row) = &next[r] {
                let fields: Vec<_> = row.split('\t').collect();
                if fields.len() != 7 + usize::from(stateful)
                    || (stateful && fields[7].parse::<usize>().is_err())
                {
                    return Err("invalid particle row".into());
                }
                let at = fields[0].parse::<u64>()?;
                if at > t {
                    break;
                }
                let id = fields[1].parse::<u64>()?;
                let other = if fields[6] == "-" {
                    None
                } else {
                    Some(fields[6].parse::<u64>()?)
                };
                if at < t || frame.insert(id, (r, other, row.clone())).is_some() {
                    return Err("duplicate or out-of-order distributed particle".into());
                }
                counts[r] += 1;
                next[r] = poses[r].next()?;
            }
        }
        if !frame.is_empty() || expected.iter().all(|v| *v == 0) {
            if counts != expected || !frame.keys().copied().eq(0..frame.len() as u64) {
                return Err("incomplete distributed snapshot".into());
            }
            for (&id, (rank, partner, row)) in &frame {
                if let Some(p) = partner {
                    if id == *p
                        || !frame
                            .get(p)
                            .is_some_and(|(r, peer, _)| r == rank && *peer == Some(id))
                    {
                        return Err("missing reciprocal partner".into());
                    }
                }
                if log.is_none() {
                    writeln!(out, "{row}")?;
                }
            }
            latest = Some(t);
        } else if previous.is_none() {
            return Err("missing initial frame".into());
        }
        if let Some(changes) = &mut log {
            changes.step(t, &expected, &summaries, &frame, out)?;
        }
        previous = Some(t);
    }
    if previous.is_none() || latest != previous || next.iter().any(Option::is_some) {
        return Err("incomplete distributed output".into());
    }
    if let Some(changes) = log {
        changes.finish()?;
    }
    Ok(())
}
