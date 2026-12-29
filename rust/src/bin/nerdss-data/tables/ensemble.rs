//! Aligned independent runs. These are sample moments, unlike rank totals.
use super::{add_row, count_fields, inputs, next_rows, select, Clock, Result, Write, HELP};
use crate::fields::{csv, json};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy)]
pub struct Estimate {
    pub n: usize,
    pub mean: f64,
    pub sample_sd: f64,
    pub sem: f64,
}

#[derive(Default, Clone)]
struct Moments {
    // Center integers before converting to f64 so neighboring large counts
    // still contribute to the sample variance.
    origin: u64,
    n: usize,
    delta_mean: f64,
    m2: f64,
}
impl Moments {
    fn push(&mut self, x: u64) {
        if self.n == 0 {
            self.origin = x;
        }
        let y = (i128::from(x) - i128::from(self.origin)) as f64;
        self.n += 1;
        let delta = y - self.delta_mean;
        self.delta_mean += delta / self.n as f64;
        self.m2 += delta * (y - self.delta_mean);
    }
    fn finish(self) -> Estimate {
        let n = self.n;
        let sample_sd = (self.m2 / (n - 1) as f64).sqrt();
        Estimate {
            n,
            mean: self.origin as f64 + self.delta_mean,
            sample_sd,
            sem: sample_sd / (n as f64).sqrt(),
        }
    }
}

/// Emit the estimate for each time and selected field. Identical printed
/// timestamps remain distinct rows, just as for the simultaneous rank reader.
pub fn ensemble(
    paths: &[String],
    columns: &[&str],
    mut emit: impl FnMut(&str, &str, Estimate) -> Result<()>,
) -> Result<()> {
    if paths.len() < 2 {
        return Err("ensemble requires at least two independent count files".into());
    }
    let mut files = inputs(paths)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let mut ids = HashSet::new();
        for f in &files {
            let m = std::fs::metadata(&f.path)?;
            if !ids.insert((m.dev(), m.ino())) {
                return Err(f.error("repeated input file").into());
            }
        }
    }
    let mut pending = vec![None; files.len()];
    let headers = next_rows(&mut files, &mut pending)?.ok_or("empty count table")?;
    if headers.iter().any(|h| h != &headers[0]) {
        return Err("inconsistent count headers".into());
    }
    let fields = count_fields(&headers[0])?;
    let wanted = select(&fields, columns)?;
    if wanted
        .iter()
        .map(|&i| fields[i + 1])
        .collect::<HashSet<_>>()
        .len()
        != wanted.len()
    {
        return Err("ambiguous column in ensemble".into());
    }
    let mut clock = Clock::default();
    let mut counts = vec![0; fields.len() - 1];
    while let Some(rows) = next_rows(&mut files, &mut pending)? {
        let stamp = rows[0].split(',').next().unwrap();
        clock.advance(stamp)?;
        let mut moments = vec![Moments::default(); wanted.len()];
        for (file, row) in files.iter().zip(&rows) {
            counts.fill(0);
            add_row(file, row, stamp, &mut counts)?;
            for (m, &i) in moments.iter_mut().zip(&wanted) {
                m.push(counts[i]);
            }
        }
        for (m, &i) in moments.into_iter().zip(&wanted) {
            emit(stamp, fields[i + 1], m.finish())?;
        }
    }
    clock.finish()
}

pub(crate) fn run(mut args: &[String], out: &mut impl Write) -> Result<()> {
    let mut columns = Vec::new();
    let mut as_json = false;
    while let [flag, tail @ ..] = args {
        match flag.as_str() {
            "--json" if !as_json => {
                as_json = true;
                args = tail;
            }
            "--column" => {
                let (name, rest) = tail.split_first().ok_or(HELP)?;
                columns.push(name.as_str());
                args = rest;
            }
            _ if !flag.starts_with("--") => break,
            _ => return Err(format!("unexpected ensemble option: {flag}").into()),
        }
    }
    if as_json {
        write!(out, "[")?
    } else {
        writeln!(out, "time_s,column,n,mean,sample_sd,sem")?
    }
    let mut first = true;
    ensemble(
        args,
        &columns,
        |stamp,
         column,
         Estimate {
             n,
             mean,
             sample_sd,
             sem,
         }| {
            if as_json {
                if !first {
                    write!(out, ",")?
                }
                first = false;
                let t = stamp.parse::<f64>()?;
                write!(
                    out,
                    r#"{{"time_s":{t},"column":{},"n":{n},"mean":{mean},"sample_sd":{sample_sd},"sem":{sem}}}"#,
                    json(column)
                )?;
            } else {
                writeln!(out, "{stamp},{},{n},{mean},{sample_sd},{sem}", csv(column))?;
            }
            Ok(())
        },
    )?;
    if as_json {
        writeln!(out, "]")?
    }
    Ok(())
}
