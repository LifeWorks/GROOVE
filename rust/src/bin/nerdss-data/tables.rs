use super::{inputs, Input, Result, Write, HELP};
use std::collections::BTreeMap;
type Composition = BTreeMap<String, u64>;
type Frame = BTreeMap<Composition, u64>;

pub(super) fn run(mode: &str, args: &[String], out: &mut impl Write) -> Result<()> {
    let (option, paths) = match args {
        [flag, value, files @ ..] if flag.starts_with("--") => {
            (Some((flag.as_str(), value.as_str())), files)
        }
        [flag, ..] if flag.starts_with("--") => return Err(HELP.into()),
        _ => (None, args),
    };
    match (mode, option) {
        ("counts", None) => counts(inputs(paths)?, None, out),
        ("counts", Some(("--column", name))) => counts(inputs(paths)?, Some(name), out),
        ("histogram", None) => histograms(inputs(paths)?, View::All, out),
        ("histogram", Some(("--composition", spec))) => {
            histograms(inputs(paths)?, View::Select(composition(spec, true)?), out)
        }
        ("clusters", Some(("--type", name))) if !name.is_empty() => {
            histograms(inputs(paths)?, View::Clusters(name), out)
        }
        _ => Err(HELP.into()),
    }
}

fn add(total: &mut u64, n: u64) -> Result<()> {
    *total = total.checked_add(n).ok_or("count overflow")?;
    Ok(())
}

// Decimal display times can repeat in long traces. Preserve row order
// and match the printed timestamps instead of grouping by floating point.
fn next_rows(files: &mut [Input], pending: &mut [Option<String>]) -> Result<Option<Vec<String>>> {
    let mut rows = Vec::with_capacity(files.len());
    for (f, saved) in files.iter_mut().zip(pending) {
        if let Some(line) = saved.take() {
            rows.push(line);
        } else if let Some(line) = f.next()? {
            rows.push(line);
        }
    }
    if rows.is_empty() {
        return Ok(None);
    }
    if rows.len() != files.len() {
        return Err("unequal input lengths".into());
    }
    Ok(Some(rows))
}

#[derive(Default)]
pub(super) struct Clock(Option<f64>);
impl Clock {
    pub(super) fn advance(&mut self, stamp: &str) -> Result<()> {
        let t = stamp.parse::<f64>().map_err(|_| "invalid time")?;
        if !t.is_finite() || t < 0. || self.0.is_some_and(|p| p > t) {
            return Err("invalid or decreasing time".into());
        }
        self.0 = Some(t);
        Ok(())
    }
    fn finish(self) -> Result<()> {
        self.0.ok_or("empty time series")?;
        Ok(())
    }
}

pub(super) fn add_row(file: &Input, row: &str, stamp: &str, totals: &mut [u64]) -> Result<()> {
    let mut columns = row.split(',');
    if columns.next() != Some(stamp) {
        return Err(file.error("timestamp mismatch").into());
    }
    for c in totals {
        let n = columns
            .next()
            .and_then(|x| x.parse().ok())
            .ok_or_else(|| file.error("missing or invalid count"))?;
        add(c, n)?;
    }
    if columns.next().is_some() {
        return Err(file.error("extra column").into());
    }
    Ok(())
}

pub(super) fn count_fields(header: &str) -> Result<Vec<&str>> {
    let fields: Vec<_> = header.split(',').collect();
    if fields[0] != "Time (s)" || fields.len() < 2 || fields.contains(&"") {
        return Err("invalid count header".into());
    }
    Ok(fields)
}

fn counts(mut files: Vec<Input>, column: Option<&str>, out: &mut impl Write) -> Result<()> {
    let mut pending = vec![None; files.len()];
    let headers = next_rows(&mut files, &mut pending)?.ok_or("empty count table")?;
    let header = &headers[0];
    let fields = count_fields(header)?;
    if headers.iter().any(|h| h != header) {
        return Err("inconsistent count headers".into());
    }
    let wanted = if let Some(name) = column {
        let mut indexes = fields[1..]
            .iter()
            .enumerate()
            .filter_map(|(i, &n)| (n == name).then_some(i));
        let i = indexes.next().ok_or("unknown column")?;
        if indexes.next().is_some() {
            return Err("ambiguous column".into());
        }
        writeln!(out, "Time (s),{name}")?;
        i..i + 1
    } else {
        writeln!(out, "{header}")?;
        0..fields.len() - 1
    };
    let mut clock = Clock::default();
    while let Some(rows) = next_rows(&mut files, &mut pending)? {
        let stamp = rows[0].split(',').next().unwrap();
        clock.advance(stamp)?;
        let mut totals = vec![0; fields.len() - 1];
        for (file, row) in files.iter().zip(&rows) {
            add_row(file, row, stamp, &mut totals)?;
        }
        write!(out, "{stamp}")?;
        for i in wanted.clone() {
            write!(out, ",{}", totals[i])?;
        }
        writeln!(out)?;
    }
    clock.finish()
}

enum View<'a> {
    All,
    Select(Composition),
    Clusters(&'a str),
}

fn composition(text: &str, query: bool) -> Result<Composition> {
    let mut map = Composition::new();
    let mut insert = |name: &str, value: &str| -> Result<()> {
        let n = value.parse::<u64>().map_err(|_| "invalid multiplicity")?;
        if name.is_empty() || n == 0 || map.insert(name.into(), n).is_some() {
            return Err("invalid or repeated type".into());
        }
        Ok(())
    };
    if query {
        for pair in text.split(',') {
            let (name, value) = pair.split_once('=').ok_or("expected TYPE=N")?;
            insert(name, value)?;
        }
    } else {
        let mut tokens = text.split_whitespace();
        while let Some(name) = tokens.next() {
            let name = name.strip_suffix(':').ok_or("invalid histogram label")?;
            let value = tokens
                .next()
                .and_then(|n| n.strip_suffix('.'))
                .ok_or("invalid histogram multiplicity")?;
            insert(name, value)?;
        }
    }
    if map.is_empty() {
        return Err("empty composition".into());
    }
    Ok(map)
}

pub(super) fn entry(f: &Input, line: &str) -> Result<(Composition, u64)> {
    let (qty, key) = line
        .split_once(char::is_whitespace)
        .ok_or_else(|| f.error("missing composition"))?;
    let n = qty
        .parse::<u64>()
        .map_err(|_| f.error("invalid histogram count"))?;
    let key = composition(key, false).map_err(|e| f.error(&e.to_string()))?;
    Ok((key, n))
}

pub(super) const TIME: &str = "Time (s): ";
fn histograms(mut files: Vec<Input>, view: View<'_>, out: &mut impl Write) -> Result<()> {
    match view {
        View::All => {}
        View::Select(_) => writeln!(out, "Time (s),count")?,
        View::Clusters(_) => writeln!(out, "Time (s),complexes,max_copies")?,
    }
    let mut pending = vec![None; files.len()];
    let mut clock = Clock::default();
    while let Some(rows) = next_rows(&mut files, &mut pending)? {
        let stamp = rows[0].strip_prefix(TIME).ok_or("missing histogram time")?;
        if rows.iter().any(|r| r != &rows[0]) {
            return Err("histogram time mismatch".into());
        }
        clock.advance(stamp)?;
        let mut frame = Frame::new();
        for (f, saved) in files.iter_mut().zip(&mut pending) {
            while let Some(line) = f.next()? {
                if line.starts_with(TIME) {
                    *saved = Some(line);
                    break;
                }
                let (key, n) = entry(f, &line)?;
                add(frame.entry(key).or_default(), n)?;
            }
        }
        match &view {
            View::All => {
                writeln!(out, "{TIME}{stamp}")?;
                for (types, n) in frame {
                    write!(out, "{n}\t")?;
                    for (name, copies) in types {
                        write!(out, "{name}: {copies}. ")?;
                    }
                    writeln!(out)?;
                }
            }
            View::Select(key) => writeln!(out, "{stamp},{}", frame.get(key).unwrap_or(&0))?,
            View::Clusters(name) => {
                let (mut count, mut largest) = (0, 0);
                for (types, n) in frame {
                    if let Some(&amount) = types.get(*name) {
                        add(&mut count, n)?;
                        if n != 0 {
                            largest = largest.max(amount);
                        }
                    }
                }
                writeln!(out, "{stamp},{count},{largest}")?;
            }
        }
    }
    clock.finish()
}
