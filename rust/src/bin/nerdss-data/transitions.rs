//! Read the per-type cumulative sections written by Transitions::write_owned.
//! The numerical conventions follow ioNERDSS 2.2.5. See rust/IONERDSS.md.
use super::{inputs, tables::Clock, Input, Result, Write, HELP};
use std::collections::BTreeMap;

pub type Matrix = Vec<Vec<u64>>;

#[derive(Default)]
struct Options<'a> {
    kind: Option<&'a str>,
    window: Option<(f64, f64)>,
    temperature: Option<f64>,
    raw_counts: bool,
    matrix: bool,
    lifetimes: bool,
    history: bool,
    size: Option<usize>,
}

impl<'a> Options<'a> {
    fn parse(mode: &str, args: &'a [String]) -> Result<Self> {
        let lifetimes = mode == "lifetimes";
        let mut opts = Self {
            lifetimes,
            ..Default::default()
        };
        let mut flags = args.iter().map(String::as_str);
        while let Some(flag) = flags.next() {
            match flag {
                "--type" if opts.kind.is_none() => {
                    opts.kind = Some(
                        flags
                            .next()
                            .filter(|v| !v.is_empty() && !v.starts_with("--"))
                            .ok_or("expected molecule type")?,
                    );
                }
                "--size" if lifetimes && opts.size.is_none() => {
                    let size = flags.next().ok_or(HELP)?.parse::<usize>()?;
                    if size == 0 {
                        return Err("cluster size must be positive".into());
                    }
                    opts.size = Some(size);
                }
                "--window" if !lifetimes && opts.window.is_none() => {
                    let start = flags.next().ok_or(HELP)?.parse::<f64>()?;
                    let end = flags.next().ok_or(HELP)?.parse::<f64>()?;
                    if !(start.is_finite() && end.is_finite() && start >= 0. && end >= start) {
                        return Err(
                            "expected an ordered, nonnegative time window in seconds".into()
                        );
                    }
                    opts.window = Some((start, end));
                }
                "--temperature" if !lifetimes && opts.temperature.is_none() => {
                    let kt = flags.next().ok_or(HELP)?.parse::<f64>()?;
                    if !kt.is_finite() || kt <= 0. {
                        return Err("kT must be finite and positive".into());
                    }
                    opts.temperature = Some(kt);
                }
                "--no-symmetry" if !lifetimes && !opts.raw_counts => opts.raw_counts = true,
                "--matrix" if !lifetimes && !opts.matrix => opts.matrix = true,
                _ => return Err(format!("unexpected or repeated {mode} argument: {flag}").into()),
            }
        }
        if opts.matrix && (opts.raw_counts || opts.temperature.is_some()) {
            return Err("--matrix returns counts and cannot use probability options".into());
        }
        Ok(opts)
    }
}

fn stamp(line: &str) -> Option<&str> {
    let (key, value) = line.split_once(':')?;
    matches!(key.trim(), "time" | "Time (s)").then(|| value.trim())
}

fn next_line(input: &mut Input) -> Result<Option<String>> {
    while let Some(line) = input.next()? {
        if !line.trim().is_empty() {
            return Ok(Some(line));
        }
    }
    Ok(None)
}

fn row(input: &mut Input) -> Result<Vec<u64>> {
    let text = next_line(input)?.ok_or_else(|| input.error("missing transition row"))?;
    text.split_whitespace()
        .map(|cell| {
            cell.parse()
                .map_err(|_| input.error("expected nonnegative transition counts").into())
        })
        .collect()
}

fn table(input: &mut Input) -> Result<Matrix> {
    let first = row(input)?;
    let width = first.len();
    let mut rows = vec![first];
    for _ in 1..width {
        let cells = row(input)?;
        if cells.len() != width {
            return Err(input.error("expected a square transition matrix").into());
        }
        rows.push(cells);
    }
    Ok(rows)
}

#[derive(Default)]
pub struct Snapshot {
    pub time: f64,
    pub matrix: Matrix,
    /// Zero-based storage. Element i contains the observations for size i + 1.
    pub lifetimes: Vec<Vec<f64>>,
}

// Each type has one square matrix. Each size in the lifetime section has a
// heading and one data line, which is empty until the first observed event.
fn read_frame(
    input: &mut Input,
    selected: &mut Option<String>,
    opts: &Options<'_>,
) -> Result<(Snapshot, Option<String>)> {
    let header = next_line(input)?.ok_or_else(|| input.error("missing transition header"))?;
    let header = header
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    if !matches!(
        header.as_str(),
        "transition matrix for each mol type:" | "transion matrix for each mol type:"
    ) {
        return Err(input.error("expected transition matrix header").into());
    }
    let mut widths = BTreeMap::new();
    let mut frame = Snapshot::default();
    let mut pending = next_line(input)?;
    while let Some(label) = &pending {
        let name = label.trim();
        if stamp(name).is_some() || name.eq_ignore_ascii_case("lifetime for each mol type:") {
            break;
        }
        if name.split_whitespace().count() != 1 {
            return Err(input
                .error("expected a single molecule name before the matrix")
                .into());
        }
        let matrix = table(input)?;
        if widths.insert(name.to_owned(), matrix.len()).is_some() {
            return Err(input
                .error("repeated molecule type in transition matrix")
                .into());
        }
        let kind = selected.get_or_insert_with(|| name.to_owned());
        if name == kind.as_str() {
            frame.matrix = matrix;
        } else if opts.kind.is_none() {
            return Err(input
                .error("multiple tracked molecule types, select one with --type TYPE")
                .into());
        }
        pending = next_line(input)?;
    }
    // Writers retain both headings at every scheduled time even when no
    // type tracks transitions. An implicit history can represent that case.
    if opts.history
        && selected.is_none()
        && pending
            .as_deref()
            .is_some_and(|s| s.trim().eq_ignore_ascii_case("lifetime for each mol type:"))
    {
        return Ok((frame, next_line(input)?));
    }
    if frame.matrix.is_empty() {
        let requested = selected.as_deref().unwrap_or("(none)");
        return Err(input
            .error(&format!("no transition matrix for {requested}"))
            .into());
    }
    if pending.as_deref().is_some_and(|s| stamp(s).is_none()) {
        if opts.lifetimes || opts.history {
            frame.lifetimes = read_lifetimes(input, &mut widths, selected.as_deref().unwrap())?;
        }
        pending = next_line(input)?;
        while let Some(line) = &pending {
            if stamp(line).is_some() {
                break;
            }
            if opts.lifetimes || opts.history {
                return Err(input.error("unexpected line after lifetime tables").into());
            }
            pending = next_line(input)?;
        }
    } else if opts.lifetimes {
        return Err(input.error("missing lifetime section").into());
    }
    Ok((frame, pending))
}

fn read_lifetimes(
    input: &mut Input,
    widths: &mut BTreeMap<String, usize>,
    kind: &str,
) -> Result<Vec<Vec<f64>>> {
    let mut records = Vec::new();
    while !widths.is_empty() {
        let label = next_line(input)?.ok_or_else(|| input.error("missing lifetime type"))?;
        let name = label.trim();
        let width = widths
            .remove(name)
            .ok_or_else(|| input.error("unknown or repeated lifetime type"))?;
        for size in 1..=width {
            let line = next_line(input)?.ok_or_else(|| input.error("missing lifetime size"))?;
            let (key, value) = line
                .split_once(':')
                .ok_or_else(|| input.error("missing lifetime heading"))?;
            if !key.trim().eq_ignore_ascii_case("size of the cluster")
                || value.trim().parse::<usize>().ok() != Some(size)
            {
                return Err(input.error("unexpected lifetime size").into());
            }
            let values = input
                .next()?
                .ok_or_else(|| input.error("missing lifetime observations"))?;
            let mut times = Vec::new();
            for raw in values.split_whitespace() {
                let t = raw
                    .parse::<f64>()
                    .ok()
                    .filter(|t| t.is_finite() && *t >= 0.)
                    .ok_or_else(|| input.error("expected nonnegative lifetime in seconds"))?;
                if name == kind {
                    times.push(t);
                }
            }
            if name == kind {
                records.push(times);
            }
        }
    }
    Ok(records)
}

fn visit(input: &mut Input, opts: &Options<'_>, mut emit: impl FnMut(Snapshot)) -> Result<()> {
    let mut selected = opts.kind.map(str::to_owned);
    let mut disabled = false;
    let mut pending = next_line(input)?;
    let mut clock = Clock::default();
    while let Some(line) = pending {
        let time = stamp(&line).ok_or_else(|| input.error("expected transition time"))?;
        clock
            .advance(time)
            .map_err(|e| input.error(&e.to_string()))?;
        let t = time.parse::<f64>()?;
        let (mut frame, next) = read_frame(input, &mut selected, opts)?;
        pending = next;
        if frame.matrix.is_empty() {
            disabled = true;
            continue;
        }
        if disabled {
            return Err(input
                .error("matrix appeared after a disabled transition schedule")
                .into());
        }
        frame.time = t;
        emit(frame);
    }
    Ok(())
}

/// Collect the full history only when the caller requests it. The command
/// path keeps at most the window boundaries and the current snapshot.
pub fn transition_history(path: &str, kind: Option<&str>) -> Result<Vec<Snapshot>> {
    let mut history = Vec::new();
    let mut files = inputs(&[path.to_owned()])?;
    let opts = Options {
        kind,
        history: true,
        ..Options::default()
    };
    visit(&mut files[0], &opts, |frame| history.push(frame))?;
    Ok(history)
}

/// Return the most recent cumulative observations or the matrix difference
/// inside an inclusive window. Use a single pass without retaining the history.
pub fn transition_snapshot(
    path: &str,
    kind: Option<&str>,
    window: Option<(f64, f64)>,
    lifetimes: bool,
) -> Result<Snapshot> {
    if let Some((start, end)) = window {
        if lifetimes {
            return Err(
                "Lifetime samples are cumulative. Select a single file without a window.".into(),
            );
        }
        if !start.is_finite() || !end.is_finite() || start < 0. || end < start {
            return Err("Use an ordered finite window in seconds.".into());
        }
    }
    let opts = Options {
        kind,
        window,
        lifetimes,
        ..Default::default()
    };
    let mut files = inputs(&[path.to_owned()])?;
    read(&mut files[0], &opts)
}

// A window uses the first and last writes inside its inclusive bounds.
// Keep file order even when distinct steps have the same printed timestamp.
fn read(input: &mut Input, opts: &Options<'_>) -> Result<Snapshot> {
    let mut first = None;
    let mut last = None;
    visit(input, opts, |frame| {
        let t = frame.time;
        if let Some((start, end)) = opts.window {
            if t < start || t > end {
                return;
            }
            if first.is_none() {
                first = Some(frame.matrix);
                return;
            }
        }
        last = Some(frame);
    })?;
    let mut result = last.ok_or_else(|| {
        input.error(if opts.window.is_some() {
            "time window needs at least two transition records"
        } else {
            "empty transition file"
        })
    })?;
    if let Some(start) = first {
        result.matrix =
            difference(&start, result.matrix).map_err(|e| input.error(&e.to_string()))?;
    }
    Ok(result)
}

fn square(matrix: &Matrix) -> Result<()> {
    if matrix.iter().any(|row| row.len() != matrix.len()) {
        return Err("expected a square transition matrix".into());
    }
    Ok(())
}

/// Difference of two cumulative snapshots. An absent larger size is zero.
pub fn difference(start: &Matrix, mut end: Matrix) -> Result<Matrix> {
    square(start)?;
    square(&end)?;
    let width = start.len().max(end.len());
    end.resize_with(width, Vec::new);
    for row in end.iter_mut() {
        row.resize(width, 0);
    }
    for (row, before) in end.iter_mut().zip(start) {
        for (cell, n) in row.iter_mut().zip(before.iter().copied()) {
            *cell = cell
                .checked_sub(n)
                .ok_or("transition counts decreased across the window")?;
        }
    }
    Ok(end)
}

pub struct SizeStatistic {
    pub size: usize,
    pub count: u128,
    pub probability: f64,
    pub growth_prob: f64,
    pub shrink_prob: f64,
}

pub fn free_energy(probability: f64, kt: f64) -> f64 {
    if probability == 0. {
        f64::NAN
    } else {
        -probability.ln() * kt
    }
}

/// The matrix convention is `[destination][source]`, with sizes starting at 1.
pub fn statistics(m: &Matrix, symmetric: bool) -> Result<Vec<SizeStatistic>> {
    square(m)?;
    let mut result = Vec::with_capacity(m.len());
    // Rows are destinations. Size probabilities include unchanged sizes.
    let counts: Vec<u128> = m
        .iter()
        .map(|row| row.iter().map(|&v| u128::from(v)).sum())
        .collect();
    let total: u128 = counts.iter().sum();
    for (i, count) in counts.into_iter().enumerate() {
        let size = i + 1;
        let p = if total == 0 {
            0.
        } else {
            count as f64 / total as f64
        };
        // Column i describes departures. Correct double-counted events
        // only for two equal partners joining or splitting apart.
        let (mut growth, mut shrink) = (0., 0.);
        for (j, row) in m.iter().enumerate() {
            if j == i {
                continue;
            }
            let dest = j + 1;
            let mut n = row[i] as f64;
            if symmetric && (dest == 2 * size || size == 2 * dest) {
                n *= 0.5;
            }
            if dest > size {
                growth += n;
            } else {
                shrink += n;
            }
        }
        let events = growth + shrink;
        let (up, down) = if events == 0. {
            (f64::NAN, f64::NAN)
        } else {
            (growth / events, shrink / events)
        };
        result.push(SizeStatistic {
            size,
            count,
            probability: p,
            growth_prob: up,
            shrink_prob: down,
        });
    }
    Ok(result)
}

fn summary(m: &Matrix, opts: &Options<'_>, out: &mut impl Write) -> Result<()> {
    let kt = opts.temperature.unwrap_or(1.);
    writeln!(
        out,
        "size,count,probability,free_energy,growth_prob,shrink_prob"
    )?;
    for SizeStatistic {
        size,
        count,
        probability: p,
        growth_prob: up,
        shrink_prob: down,
    } in statistics(m, !opts.raw_counts)?
    {
        let energy = free_energy(p, kt);
        writeln!(out, "{size},{count},{p},{energy},{up},{down}")?;
    }
    Ok(())
}

pub(super) fn run(mode: &str, args: &[String], out: &mut impl Write) -> Result<()> {
    let (path, flags) = args.split_last().ok_or(HELP)?;
    if path.starts_with("--") {
        return Err("expected one transition_matrix_time.dat file".into());
    }
    let opts = Options::parse(mode, flags)?;
    let mut files = inputs(std::slice::from_ref(path))?;
    let frame = read(&mut files[0], &opts)?;
    if opts.lifetimes {
        writeln!(out, "size,lifetime_s")?;
        for (i, events) in frame.lifetimes.iter().enumerate() {
            let size = i + 1;
            if opts.size.is_none_or(|n| n == size) {
                for t in events {
                    writeln!(out, "{size},{t}")?;
                }
            }
        }
    } else if opts.matrix {
        write!(out, "to_size")?;
        for from in 1..=frame.matrix.len() {
            write!(out, ",{from}")?;
        }
        writeln!(out)?;
        for (i, row) in frame.matrix.iter().enumerate() {
            write!(out, "{}", i + 1)?;
            for n in row {
                write!(out, ",{n}")?;
            }
            writeln!(out)?;
        }
    } else {
        summary(&frame.matrix, &opts, out)?;
    }
    Ok(())
}
