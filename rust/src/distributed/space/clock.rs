//! An optional elapsed-time origin is sent once at startup. Its presence
//! changes neither reaction trials nor the ordinary step protocol.
use super::{put, take, Result};
use crate::{
    simulation::{check_origin, TimeOrigin},
    Model,
};
use std::str::SplitWhitespace;

pub(super) fn append(data: &mut Vec<u8>, origin: TimeOrigin) {
    if let Some((step, seconds)) = origin {
        data.extend_from_slice(b"NRTIME01");
        put(data, step);
        put(data, seconds.to_bits());
    }
}

pub(super) fn decode(model: &Model, step: u64, data: &[u8]) -> Result<TimeOrigin> {
    if data.is_empty() {
        return Ok(None);
    }
    let mut fields = data
        .strip_prefix(b"NRTIME01")
        .ok_or("unexpected origin metadata")?;
    let start = take(&mut fields)?;
    let seconds = f64::from_bits(take(&mut fields)?);
    if !fields.is_empty() {
        return Err("extra origin metadata".into());
    }
    check_origin(model, step, start, seconds)
}

pub(super) fn save(manifest: &mut String, origin: TimeOrigin) {
    if let Some((step, seconds)) = origin {
        manifest.push_str(&format!("TIME1 {step} {seconds}\n"));
    }
}

pub(super) fn restore(
    model: &Model,
    step: u64,
    mut fields: SplitWhitespace<'_>,
) -> Result<TimeOrigin> {
    match fields.next() {
        None => Ok(None),
        Some("TIME1") => {
            let start = fields
                .next()
                .and_then(|v| v.parse().ok())
                .ok_or("missing origin step")?;
            let seconds = fields
                .next()
                .and_then(|v| v.parse().ok())
                .ok_or("missing elapsed seconds")?;
            if fields.next().is_some() {
                return Err("unexpected manifest entries".into());
            }
            check_origin(model, step, start, seconds)
        }
        _ => Err("unexpected manifest entries".into()),
    }
}
