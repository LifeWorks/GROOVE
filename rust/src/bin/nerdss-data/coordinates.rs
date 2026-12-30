//! Read the solver's XYZ and rank CIF dialects. XYZ row numbers are
//! deliberately kept separate from stable particle IDs.
use super::{inputs, tables, Input, Result, Write, HELP};
use std::{collections::BTreeMap, fs, path::Path};

pub(super) fn run(mode: &str, args: &[String], out: &mut impl Write) -> Result<()> {
    match (mode, args) {
        ("xyz", [_]) => xyz(inputs(args)?.pop().unwrap(), out),
        ("legacy-xyz", [model, path, counts, table, rest @ ..])
            if model == "--model" && counts == "--counts" =>
        {
            let (restart, file) = match rest {
                [file] => (None, file),
                [flag, iteration, file] if flag == "--restart-step" => {
                    (Some((iteration.parse()?, None)), file)
                }
                [flag, iteration, time_flag, seconds, file]
                    if flag == "--restart-step" && time_flag == "--restart-time" =>
                {
                    (Some((iteration.parse()?, Some(seconds.parse()?))), file)
                }
                _ => return Err(HELP.into()),
            };
            let mut files = inputs(&[table.clone(), file.clone()])?;
            let trajectory = files.pop().unwrap();
            let counts = files.pop().unwrap();
            let model = crate::Model::load(path)?;
            legacy_xyz(trajectory, counts, &model, restart, out)
        }
        ("xyz-pdb", [model, path, select, iteration, _])
            if model == "--model" && select == "--step" =>
        {
            let input = inputs(&args[4..])?.pop().unwrap();
            let model = crate::Model::load(path)?;
            xyz_pdb(input, &model, iteration.parse()?, out)
        }
        ("centers", [flag, n, rest @ ..]) if flag == "--ranks" => {
            let (path, id) = match rest {
                [path] => (path, None),
                [flag, id, path] if flag == "--id" => (path, Some(id.parse::<u64>()?)),
                _ => return Err(HELP.into()),
            };
            frames(Path::new(path), n.parse()?, id, None, out)
        }
        ("merge-cif", [flag, n, select, step, path]) if flag == "--ranks" && select == "--step" => {
            frames(Path::new(path), n.parse()?, None, Some(step.parse()?), out)
        }
        _ => Err(HELP.into()),
    }
}
pub(super) fn coordinates(row: &[&str]) -> Result<[f64; 3]> {
    let mut v = [0.; 3];
    for (x, field) in v.iter_mut().zip(row) {
        *x = field.parse::<f64>()?;
        if !x.is_finite() {
            return Err("nonfinite coordinate".into());
        }
    }
    Ok(v)
}

pub(super) fn header(
    input: &mut Input,
    header: &str,
    last: &mut Option<u64>,
) -> Result<(usize, u64, String)> {
    let n = xyz_length(header).map_err(|e| input.error(e))?;
    let iteration = input.next()?.ok_or("truncated XYZ frame")?;
    let step = xyz_iteration(&iteration, last).map_err(|e| input.error(e))?;
    Ok((n, step, iteration))
}

pub(super) fn xyz_length(line: &str) -> std::result::Result<usize, &'static str> {
    line.trim()
        .parse::<usize>()
        .map_err(|_| "invalid XYZ length")
}

pub(super) fn xyz_iteration(
    line: &str,
    last: &mut Option<u64>,
) -> std::result::Result<u64, &'static str> {
    let step = line
        .strip_prefix("iteration: ")
        .and_then(|v| v.parse::<u64>().ok())
        .ok_or("missing XYZ iteration")?;
    if last.is_some_and(|i| step <= i) {
        return Err("out of order XYZ iteration");
    }
    *last = Some(step);
    Ok(step)
}

pub(super) fn point<'a>(input: &Input, line: &'a str) -> Result<(&'a str, [f64; 3])> {
    let row: Vec<_> = line.split_whitespace().collect();
    if row.len() != 4 || row[0].contains(',') {
        return Err(input.error("invalid XYZ row").into());
    }
    let [x, y, z] = coordinates(&row[1..]).map_err(|e| input.error(&e.to_string()))?;
    Ok((row[0], [x, y, z]))
}

fn xyz_pdb(
    mut input: Input,
    model: &crate::Model,
    iteration: u64,
    out: &mut impl Write,
) -> Result<()> {
    let mut last = None;
    while let Some(row) = input.next()? {
        let (count, step, _) = header(&mut input, &row, &mut last)?;
        if step > iteration {
            break;
        }
        let mut frame = Vec::new();
        for _ in 0..count {
            let line = input
                .next()?
                .ok_or_else(|| input.error("truncated XYZ coordinates"))?;
            let (name, v) = point(&input, &line)?;
            if step == iteration {
                frame.push((name.to_owned(), v));
            }
        }
        if step == iteration {
            model.write_xyz_pdb(step, &frame, out)?;
            return Ok(());
        }
    }
    Err(format!("missing XYZ iteration {iteration}").into())
}

fn xyz(mut input: Input, out: &mut impl Write) -> Result<()> {
    let mut last = None;
    writeln!(out, "iteration,row,type,x,y,z")?;
    while let Some(header) = input.next()? {
        let (n, step, _) = self::header(&mut input, &header, &mut last)?;
        for i in 0..n {
            let line = input.next()?.ok_or("truncated XYZ coordinates")?;
            let (name, [x, y, z]) = point(&input, &line)?;
            writeln!(out, "{step},{i},{name},{x},{y},{z}")?;
        }
    }
    last.ok_or("empty XYZ")?;
    Ok(())
}

struct LegacyFrame {
    step: u64,
    counts: String,
    text: String,
    // C++ writes scheduled frames before filling retired slots. Keep
    // particle boundaries only when compaction can affect a repeat.
    boundaries: Vec<usize>,
}

impl LegacyFrame {
    fn sorted_particles(&self) -> Vec<&str> {
        let mut records: Vec<_> = self
            .boundaries
            .windows(2)
            .map(|b| &self.text[b[0]..b[1]])
            .collect();
        records.sort_unstable();
        records
    }

    fn repeats(&self, other: &Self) -> bool {
        self.step == other.step
            && self.counts == other.counts
            && (self.text == other.text
                || (!self.boundaries.is_empty()
                    && self.sorted_particles() == other.sorted_particles()))
    }
}

fn xyz_counts<'a>(
    counts: &Input,
    row: &str,
    columns: usize,
    step: u64,
    layout: &crate::XyzLayout<'a>,
) -> Result<BTreeMap<&'a str, (usize, usize)>> {
    let stamp = row.split(',').next().unwrap();
    let mut values = vec![0; columns];
    tables::add_row(counts, row, stamp, &mut values)?;
    Ok(layout
        .population(step, stamp, &values)
        .map_err(|e| counts.error(&e))?)
}

fn count_row(counts: &mut Input) -> Result<String> {
    Ok(counts
        .next()?
        .ok_or_else(|| counts.error("missing XYZ count row"))?)
}

// Read the number of rows supported by the copy numbers, then require
// the next line to be a fresh frame header. Never scan past an invalid
// coordinate to find another iteration tag.
fn legacy_xyz(
    mut trajectory: Input,
    mut counts: Input,
    model: &crate::Model,
    restart: Option<(u64, Option<f64>)>,
    out: &mut impl Write,
) -> Result<()> {
    let labels = counts.next()?.ok_or("empty copy-number file")?;
    let mut layout = model.xyz_layout(&labels)?;
    if let Some((step, Some(seconds))) = restart {
        layout = layout.with_time_origin(step, seconds)?;
    }
    let restart = restart.map(|(step, _)| step);
    let columns = labels.split(',').count() - 1;
    if let Some(start) = restart {
        let row = count_row(&mut counts)?;
        xyz_counts(&counts, &row, columns, start, &layout)?;
    }
    let mut previous = None::<LegacyFrame>;
    let mut corrected = 0;
    let mut duplicates = 0;
    let mut frames = 0;
    while let Some(raw) = trajectory.next()? {
        let (declared, step, title) = header(&mut trajectory, &raw, &mut None)?;
        if restart.is_some_and(|start| step <= start) {
            return Err(trajectory
                .error("expected an XYZ frame after the restart step")
                .into());
        }
        // Validate intermediate samples even when XYZ frames are
        // written less frequently than the counts.
        if let Some(mut now) = previous.as_ref().map(|p| p.step).or(restart) {
            while let Some(next) = layout.next_observation(now).filter(|&next| next < step) {
                let row = count_row(&mut counts)?;
                xyz_counts(&counts, &row, columns, next, &layout)?;
                now = next;
            }
        }
        let row = match &previous {
            Some(prior) if step == prior.step => prior.counts.clone(),
            _ => count_row(&mut counts)?,
        };
        let mut remaining = xyz_counts(&counts, &row, columns, step, &layout)?;
        let n = remaining
            .values()
            .try_fold(0usize, |sum, (copies, width)| {
                sum.checked_add(copies.checked_mul(*width)?)
            })
            .ok_or_else(|| counts.error("invalid XYZ row total"))?;
        if declared < n || (declared > n && (step == 0 || !layout.permits_extra_rows(declared - n)))
        {
            return Err(trajectory
                .error("XYZ length conflicts with copy numbers")
                .into());
        }
        let mut text = format!("{n}\n{title}\n");
        let track = declared > n
            || previous
                .as_ref()
                .is_some_and(|p| p.step == step && !p.boundaries.is_empty());
        let mut boundaries = Vec::new();
        if track {
            boundaries.push(text.len());
        }
        let mut read = 0;
        while read < n {
            let first = trajectory
                .next()?
                .ok_or_else(|| trajectory.error("truncated XYZ center"))?;
            let (name, _) = point(&trajectory, &first)?;
            let (copies, width) = remaining
                .get_mut(name)
                .filter(|(copies, _)| *copies > 0)
                .ok_or_else(|| trajectory.error("XYZ type conflicts with copy numbers"))?;
            *copies -= 1;
            text.push_str(&first);
            text.push('\n');
            for _ in 1..*width {
                let line = trajectory
                    .next()?
                    .ok_or_else(|| trajectory.error("truncated XYZ particle"))?;
                if point(&trajectory, &line)?.0 != name {
                    return Err(trajectory.error("inconsistent XYZ particle labels").into());
                }
                text.push_str(&line);
                text.push('\n');
            }
            read += *width;
            if track {
                boundaries.push(text.len());
            }
        }
        let current = LegacyFrame {
            step,
            counts: row,
            text,
            boundaries,
        };
        if let Some(prior) = &previous {
            if prior.repeats(&current) {
                if trajectory.next()?.is_some() {
                    return Err(trajectory.error("duplicate XYZ frame before end").into());
                }
                duplicates = 1;
                break;
            }
            if step <= prior.step {
                return Err(trajectory
                    .error("conflicting or out of order XYZ iteration")
                    .into());
            }
        }
        if n != declared {
            eprintln!(
                "nerdss-data: iteration {step} declared {declared} XYZ rows, counts and coordinates give {n}"
            );
            corrected += 1;
        }
        out.write_all(current.text.as_bytes())?;
        frames += 1;
        previous = Some(current);
    }
    let last = previous.ok_or("empty XYZ")?;
    if let Some(extra) = counts.next()? {
        if extra != last.counts || counts.next()?.is_some() {
            return Err(counts.error("XYZ and count frame totals differ").into());
        }
    }
    eprintln!("nerdss-data: {frames} XYZ frames written, {corrected} lengths corrected, {duplicates} terminal repeats removed");
    Ok(())
}

type Centers = BTreeMap<u64, (String, [f64; 3])>;

// Stage one complete frame before emitting the first byte. Coordinates
// and all per-site fields keep the spelling used by the original writer.
#[derive(Default)]
struct Merged {
    bytes: Vec<u8>,
    atoms: usize,
}

fn read_rank(
    path: &Path,
    rank: usize,
    step: u64,
    all: &mut Centers,
    mut merged: Option<&mut Merged>,
) -> Result<[f64; 3]> {
    let text = fs::read_to_string(path)?;
    let mut lines = text.lines();
    let tag = format!("{rank}_{step}");
    if lines.next() != Some(format!("data_{tag}").as_str()) || lines.next() != Some("#") {
        return Err("wrong CIF frame".into());
    }
    let mut size = [0.; 3];
    for (axis, len) in ["a", "b", "c"].into_iter().zip(&mut size) {
        *len = lines
            .next()
            .and_then(|l| l.strip_prefix(&format!("_cell.length_{axis} ")))
            .ok_or("missing cell length")?
            .parse::<f64>()?;
        if !len.is_finite() || *len <= 0. {
            return Err("invalid cell length".into());
        }
    }
    for label in ["alpha", "beta", "gamma"] {
        if lines.next() != Some(format!("_cell.angle_{label} 90").as_str()) {
            return Err("invalid cell angles".into());
        }
    }
    if lines.next() != Some(format!("_cell.entry_id {tag}").as_str())
        || lines.next() != Some("#")
        || lines.next() != Some("loop_")
    {
        return Err("invalid cell header".into());
    }
    for name in [
        "group_PDB",
        "id",
        "type_symbol",
        "label_atom_id",
        "label_comp_id",
        "label_entity_id",
        "label_seq_id",
        "Cartn_x",
        "Cartn_y",
        "Cartn_z",
        "occupancy",
        "B_iso_or_equiv",
    ] {
        if lines.next().and_then(|s| s.strip_prefix("_atom_site.")) != Some(name) {
            return Err("unexpected CIF columns".into());
        }
    }
    if rank == 0 {
        if let Some(frame) = &mut merged {
            for line in text.lines() {
                writeln!(frame.bytes, "{line}")?;
                if line == "_atom_site.B_iso_or_equiv" {
                    break;
                }
            }
        }
    }
    let mut current = None;
    for (number, line) in lines.by_ref().enumerate() {
        if line == "#" {
            if lines.any(|l| !l.trim().is_empty()) {
                return Err("trailing CIF data".into());
            }
            return Ok(size);
        }
        let row: Vec<_> = line.split_whitespace().collect();
        if row.len() != 12
            || row[0] != "ATOM"
            || row[1].parse::<usize>()? != number + 1
            || row[4].contains(',')
        {
            return Err("invalid CIF atom".into());
        }
        let key = row[5].parse::<u64>()?;
        let position = coordinates(&row[7..10])?;
        if row[3] == "COM" {
            if all.insert(key, (row[4].into(), position)).is_some() {
                return Err(format!("duplicate particle {key}").into());
            }
            current = Some((key, row[4]));
        } else if current != Some((key, row[4])) {
            return Err("orphan CIF site".into());
        }
        if let Some(frame) = &mut merged {
            frame.atoms += 1;
            write!(frame.bytes, "ATOM {}", frame.atoms)?;
            for field in &row[2..] {
                write!(frame.bytes, " {field}")?;
            }
            writeln!(frame.bytes)?;
        }
    }
    Err("truncated CIF".into())
}

fn frames(
    dir: &Path,
    ranks: usize,
    id: Option<u64>,
    selected: Option<u64>,
    out: &mut impl Write,
) -> Result<()> {
    if ranks == 0 {
        return Err("expected a positive rank count".into());
    }
    let mut frames = BTreeMap::<u64, BTreeMap<usize, _>>::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "cif") {
            continue;
        }
        let (r, s) = path
            .file_stem()
            .and_then(|s| s.to_str())
            .and_then(|s| s.split_once('_'))
            .ok_or("expected RANK_ITER.cif")?;
        let (rank, step) = (r.parse::<usize>()?, s.parse::<u64>()?);
        if selected.is_some_and(|s| s != step) {
            continue;
        }
        if rank >= ranks || frames.entry(step).or_default().insert(rank, path).is_some() {
            return Err("unexpected or repeated CIF rank".into());
        }
    }
    if frames.is_empty() {
        return Err("no matching CIF files".into());
    }
    if selected.is_none() {
        writeln!(out, "iteration,id,type,x,y,z")?;
    }
    for (step, files) in frames {
        if files.len() != ranks {
            return Err(format!("missing CIF rank at step {step}").into());
        }
        let mut merged = selected.map(|_| Merged::default());
        let mut all = Centers::new();
        let mut dimensions = None;
        for (rank, path) in files {
            let size = read_rank(&path, rank, step, &mut all, merged.as_mut())
                .map_err(|e| format!("{}: {e}", path.display()))?;
            if dimensions.replace(size).is_some_and(|old| old != size) {
                return Err("different CIF cell lengths".into());
            }
        }
        if let Some(frame) = merged {
            out.write_all(&frame.bytes)?;
            writeln!(out, "#")?;
            return Ok(());
        }
        for (key, (kind, [x, y, z])) in all {
            if id.is_none_or(|i| i == key) {
                writeln!(out, "{step},{key},{kind},{x},{y},{z}")?;
            }
        }
    }
    Ok(())
}
