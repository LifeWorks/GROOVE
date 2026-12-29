//! Maximum and mass-weighted complex sizes, following ioNERDSS 2.2.5.
use super::{add, histograms, inputs, Frame, Result, View, Write};
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Sizes<'a> {
    include: BTreeSet<&'a str>,
    exclude: BTreeSet<&'a str>,
    count: BTreeSet<&'a str>,
    count_none: bool,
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
        let mut value = Moment::default();
        for (composition, &n) in frame {
            if let Some(size) = self.size(composition)? {
                self.seen = true;
                value.push(size, n);
            }
        }
        // Upstream distinguishes no matching composition in the run (zero)
        // from a matching composition absent at a particular time (NaN).
        // Only the timestamps before the first match need to be deferred.
        if !self.seen {
            self.pending.push(stamp.to_owned());
            return Ok(());
        }
        self.flush_missing(f64::NAN, out)?;
        writeln!(out, "{stamp},{},{}", value.largest, value.mean())?;
        Ok(())
    }

    pub(super) fn flush_missing(&mut self, value: f64, out: &mut impl Write) -> Result<()> {
        for stamp in self.pending.drain(..) {
            writeln!(out, "{stamp},0,{value}")?;
        }
        Ok(())
    }
}

impl<'a> Sizes<'a> {
    pub(super) fn filter(
        include: &'a [String],
        exclude: &'a [String],
        count: Option<&'a [String]>,
    ) -> Self {
        Self {
            include: include.iter().map(String::as_str).collect(),
            exclude: exclude.iter().map(String::as_str).collect(),
            count: count
                .unwrap_or_default()
                .iter()
                .map(String::as_str)
                .collect(),
            count_none: count.is_some_and(<[String]>::is_empty),
            ..Default::default()
        }
    }
    pub(super) fn size(&self, composition: &super::Composition) -> Result<Option<u64>> {
        if self.include.iter().any(|&k| !composition.contains_key(k))
            || self.exclude.iter().any(|&k| composition.contains_key(k))
        {
            return Ok(None);
        }
        let mut size = 0;
        for (kind, &copies) in composition {
            if !self.count_none && (self.count.is_empty() || self.count.contains(kind.as_str())) {
                add(&mut size, copies)?;
            }
        }
        Ok(Some(size))
    }
}
#[derive(Default)]
pub(super) struct Moment {
    pub(super) largest: u64,
    mass: f64,
    weighted: f64,
}
impl Moment {
    pub(super) fn push(&mut self, size: u64, n: u64) {
        if n > 0 {
            self.largest = self.largest.max(size);
            let size = size as f64;
            let monomers = n as f64 * size;
            self.mass += monomers;
            self.weighted += monomers * size;
        }
    }
    pub(super) fn mean(&self) -> f64 {
        if self.mass > 0. {
            self.weighted / self.mass
        } else {
            f64::NAN
        }
    }
}
