mod ensemble;
mod history;
mod sizes;
use super::{inputs, Input, Result, Write, HELP};
pub(super) use ensemble::run as run_ensemble;
pub use ensemble::{ensemble, Estimate};
pub use history::{
    copy_numbers, copy_numbers_until, observables_until, sum_columns, CountTable, Histogram,
};
use std::collections::BTreeMap;
pub type Composition = BTreeMap<String, u64>;
type Frame = BTreeMap<Composition, u64>;

pub(super) fn run(mode: &str, args: &[String], out: &mut impl Write) -> Result<()> {
    let flag = match mode {
        "sizes" => return sizes::run(args, out),
        "counts" | "observables" => "--column",
        "histogram" => "--composition",
        "clusters" => "--type",
        _ => return Err(HELP.into()),
    };
    let mut selections = Vec::new();
    let mut paths = args;
    while let [option, rest @ ..] = paths {
        if !option.starts_with("--") {
            break;
        }
        let (value, tail) = rest.split_first().ok_or(HELP)?;
        if option != flag || value.is_empty() || value.starts_with("--") {
            return Err(HELP.into());
        }
        selections.push(value.as_str());
        paths = tail;
    }
    match (mode, selections.as_slice()) {
        ("counts", columns) => counts::<u64>(inputs(paths)?, columns, out),
        ("observables", columns) => counts::<i128>(inputs(paths)?, columns, out),
        ("histogram", []) => histograms(inputs(paths)?, View::All, out),
        ("histogram", specs) => {
            let mut queries = Vec::new();
            for &spec in specs {
                let (label, key) = match spec.split_once(':') {
                    Some(pair) => pair,
                    None if specs.len() == 1 => ("count", spec),
                    None => return Err("multiple compositions require LABEL:TYPE=N".into()),
                };
                let key = composition(key, true)?;
                if label.is_empty()
                    || !label
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                {
                    return Err(
                        "use letters, digits and underscores for a composition label".into(),
                    );
                }
                if queries
                    .iter()
                    .any(|(name, query)| *name == label || *query == key)
                {
                    return Err("repeated label or composition".into());
                }
                queries.push((label, key));
            }
            histograms(inputs(paths)?, View::Select(queries), out)
        }
        ("clusters", [name]) => histograms(inputs(paths)?, View::Clusters(name), out),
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

// Copy counts and XYZ validation use unsigned integers. A rank can
// contribute negative observations even when the merged sum is positive.
pub(super) trait Count: std::str::FromStr + std::fmt::Display + Default + Copy {
    // Initial copy counts include time zero. Observable sampling may
    // start at the first completed step, after a zero-duration cut.
    const REQUIRE_SAMPLE: bool;
    fn accumulate(&mut self, n: Self) -> Result<()>;
}
impl Count for u64 {
    const REQUIRE_SAMPLE: bool = true;

    fn accumulate(&mut self, n: Self) -> Result<()> {
        add(self, n)
    }
}
impl Count for i128 {
    const REQUIRE_SAMPLE: bool = false;

    fn accumulate(&mut self, n: Self) -> Result<()> {
        *self = self.checked_add(n).ok_or("observable total out of range")?;
        Ok(())
    }
}

pub(super) fn add_row<T: Count>(
    file: &Input,
    row: &str,
    stamp: &str,
    totals: &mut [T],
) -> Result<()> {
    let mut columns = row.split(',');
    if columns.next() != Some(stamp) {
        return Err(file.error("timestamp mismatch").into());
    }
    for c in totals {
        let n = columns
            .next()
            .and_then(|x| x.parse().ok())
            .ok_or_else(|| file.error("missing or invalid count"))?;
        c.accumulate(n)?;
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

fn counts<T: Count>(mut files: Vec<Input>, columns: &[&str], out: &mut impl Write) -> Result<()> {
    let mut pending = vec![None; files.len()];
    let headers = next_rows(&mut files, &mut pending)?.ok_or("empty count table")?;
    let header = &headers[0];
    let fields = count_fields(header)?;
    if headers.iter().any(|h| h != header) {
        return Err("inconsistent count headers".into());
    }
    let wanted = select(&fields, columns)?;
    write!(out, "Time (s)")?;
    for &i in &wanted {
        write!(out, ",{}", fields[i + 1])?;
    }
    writeln!(out)?;
    let mut clock = Clock::default();
    while let Some(rows) = next_rows(&mut files, &mut pending)? {
        let stamp = rows[0].split(',').next().unwrap();
        clock.advance(stamp)?;
        let mut totals = vec![T::default(); fields.len() - 1];
        for (file, row) in files.iter().zip(&rows) {
            add_row(file, row, stamp, &mut totals)?;
        }
        write!(out, "{stamp}")?;
        for &i in &wanted {
            write!(out, ",{}", totals[i])?;
        }
        writeln!(out)?;
    }
    if T::REQUIRE_SAMPLE {
        clock.finish()?;
    }
    Ok(())
}

enum View<'a> {
    All,
    Select(Vec<(&'a str, Composition)>),
    Clusters(&'a str),
    Sizes(sizes::Sizes<'a>),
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
        // Commas before the equals sign belong to a label such as
        // A(s~P,t~U). Commas after a multiplicity separate members.
        let mut rest = text;
        loop {
            let (name, tail) = rest.split_once('=').ok_or("expected TYPE=N")?;
            if name.contains([',', '(', ')']) {
                let (kind, states) = name.split_once('(').ok_or("invalid state label")?;
                let states = states.strip_suffix(')').ok_or("unterminated state label")?;
                if kind.is_empty()
                    || kind.contains([',', ')'])
                    || states.contains(['(', ')'])
                    || states.split(',').any(|s| {
                        !s.split_once('~').is_some_and(|(k, v)| {
                            !k.is_empty() && !v.is_empty() && !v.contains('~')
                        })
                    })
                {
                    return Err("invalid state label".into());
                }
            }
            if let Some((value, next)) = tail.split_once(',') {
                insert(name, value)?;
                rest = next;
            } else {
                insert(name, tail)?;
                break;
            }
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
fn histograms(mut files: Vec<Input>, mut view: View<'_>, out: &mut impl Write) -> Result<()> {
    match &view {
        View::All => {}
        View::Select(queries) => {
            write!(out, "Time (s)")?;
            for (name, _) in queries {
                write!(out, ",{name}")?;
            }
            writeln!(out)?;
        }
        View::Sizes(_) => writeln!(out, "Time (s),largest_size,mass_weighted_average")?,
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
            read_entries(f, saved, |key, n| add(frame.entry(key).or_default(), n))?;
        }
        match &mut view {
            View::Sizes(sizes) => sizes.write(stamp, &frame, out)?,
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
            View::Select(queries) => {
                write!(out, "{stamp}")?;
                for (_, key) in queries.iter() {
                    write!(out, ",{}", frame.get(key).unwrap_or(&0))?;
                }
                writeln!(out)?;
            }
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
    clock.finish()?;
    if let View::Sizes(sizes) = &mut view {
        sizes.flush_missing(0., out)?;
    }
    Ok(())
}

fn select(fields: &[&str], columns: &[&str]) -> Result<Vec<usize>> {
    let mut wanted = Vec::new();
    if columns.is_empty() {
        wanted.extend(0..fields.len() - 1);
    } else {
        for &name in columns {
            let mut indexes = fields[1..]
                .iter()
                .enumerate()
                .filter_map(|(i, &n)| (n == name).then_some(i));
            let i = indexes.next().ok_or("unknown column")?;
            if indexes.next().is_some() || wanted.contains(&i) {
                return Err("ambiguous or repeated column".into());
            }
            wanted.push(i);
        }
    }
    Ok(wanted)
}

fn read_entries(
    f: &mut Input,
    saved: &mut Option<String>,
    mut visit: impl FnMut(Composition, u64) -> Result<()>,
) -> Result<()> {
    while let Some(line) = f.next()? {
        if line.starts_with(TIME) {
            *saved = Some(line);
            break;
        }
        let (key, n) = entry(f, &line)?;
        visit(key, n)?;
    }
    Ok(())
}
