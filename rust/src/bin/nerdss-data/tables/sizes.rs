//! Maximum and mass-weighted complex sizes, following ioNERDSS 2.2.5.
use super::{add, histograms, inputs, Frame, Result, View, Write};
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Sizes<'a> {
    include: BTreeSet<&'a str>,
    exclude: BTreeSet<&'a str>,
    count: BTreeSet<&'a str>,
    seen: bool,
    pending: Vec<String>,
}

pub(super) fn run(mut args: &[String], out: &mut impl Write) -> Result<()> {
    let mut sizes = Sizes::default();
    while let [option, tail @ ..] = args {
        if !option.starts_with("--") {
            break;
        }
        let selection = match option.as_str() {
            "--include" => &mut sizes.include,
            "--exclude" => &mut sizes.exclude,
            "--count" => &mut sizes.count,
            _ => return Err(format!("unknown sizes option: {option}").into()),
        };
        let (label, rest) = tail.split_first().ok_or("expected molecule type")?;
        if label.is_empty() || label.starts_with("--") || !selection.insert(label.as_str()) {
            return Err(format!("invalid or repeated label for {option}").into());
        }
        args = rest;
    }
    if !sizes.include.is_disjoint(&sizes.exclude) {
        return Err("cannot both include and exclude a type".into());
    }
    histograms(inputs(args)?, View::Sizes(sizes), out)
}

impl Sizes<'_> {
    pub(super) fn write(&mut self, stamp: &str, frame: &Frame, out: &mut impl Write) -> Result<()> {
        let mut largest = 0;
        let (mut mass, mut weighted) = (0., 0.);
        for (composition, &n) in frame {
            if self.include.iter().any(|&k| !composition.contains_key(k))
                || self.exclude.iter().any(|&k| composition.contains_key(k))
            {
                continue;
            }
            self.seen = true;
            if n == 0 {
                continue;
            }
            let mut size = 0;
            for (kind, &copies) in composition {
                if self.count.is_empty() || self.count.contains(kind.as_str()) {
                    add(&mut size, copies)?;
                }
            }
            largest = largest.max(size);
            let size = size as f64;
            let monomers = n as f64 * size;
            mass += monomers;
            weighted += monomers * size;
        }
        // Upstream distinguishes no matching composition in the run (zero)
        // from a matching composition absent at a particular time (NaN).
        // Only the timestamps before the first match need to be deferred.
        if !self.seen {
            self.pending.push(stamp.to_owned());
            return Ok(());
        }
        self.flush_missing(f64::NAN, out)?;
        let mean = if mass > 0. { weighted / mass } else { f64::NAN };
        writeln!(out, "{stamp},{largest},{mean}")?;
        Ok(())
    }

    pub(super) fn flush_missing(&mut self, value: f64, out: &mut impl Write) -> Result<()> {
        for stamp in self.pending.drain(..) {
            writeln!(out, "{stamp},0,{value}")?;
        }
        Ok(())
    }
}
