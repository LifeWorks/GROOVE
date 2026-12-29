//! Join consecutive native output segments. Displayed times can repeat,
//! so only the first record of a new segment is eligible for removal.
use super::{coordinates, inputs, tables, Input, Result, Write, HELP};

pub(super) fn run(args: &[String], out: &mut impl Write) -> Result<()> {
    let (mode, paths) = args.split_first().ok_or(HELP)?;
    join(mode, paths, out)
}

#[derive(Copy, Clone, Debug)]
pub enum SegmentKind {
    Counts,
    Observables,
    Histogram,
    Xyz,
}

pub fn join_segments(kind: SegmentKind, paths: &[String], out: &mut impl Write) -> Result<()> {
    join(
        match kind {
            SegmentKind::Counts => "counts",
            SegmentKind::Observables => "observables",
            SegmentKind::Histogram => "histogram",
            SegmentKind::Xyz => "xyz",
        },
        paths,
        out,
    )
}
fn join(mode: &str, paths: &[String], out: &mut impl Write) -> Result<()> {
    if paths.len() < 2 || !matches!(mode, "counts" | "observables" | "histogram" | "xyz") {
        return Err(HELP.into());
    }
    let mut header = None;
    let mut previous = String::new();
    for mut file in inputs(paths)? {
        let mut columns = 0;
        if mode == "counts" || mode == "observables" {
            let row = file.next()?.ok_or("empty count table")?;
            columns = tables::count_fields(&row)?.len() - 1;
            if let Some(expected) = &header {
                if expected != &row {
                    return Err(file.error("changed count header").into());
                }
            } else {
                writeln!(out, "{row}")?;
                header = Some(row);
            }
        }
        let mut segment = Segment::default();
        let mut first = true;
        while let Some(frame) = segment.frame(&mut file, mode, columns)? {
            if first && !previous.is_empty() {
                if frame != previous {
                    return Err(file
                        .error("restart boundary does not match the preceding segment")
                        .into());
                }
            } else {
                out.write_all(frame.as_bytes())?;
            }
            first = false;
            previous = frame;
        }
        // Before the first observable sample, consecutive step-zero
        // restarts contribute only the common column names.
        if first && (mode != "observables" || !previous.is_empty()) {
            return Err(file.error("empty segment").into());
        }
    }
    Ok(())
}

#[derive(Default)]
struct Segment {
    clock: tables::Clock,
    iteration: Option<u64>,
    pending: Option<String>,
}
impl Segment {
    // Preserve spelling, padding and composition order for existing readers.
    fn frame(&mut self, file: &mut Input, mode: &str, columns: usize) -> Result<Option<String>> {
        let Some(line) = (match self.pending.take() {
            Some(saved) => Some(saved),
            None => file.next()?,
        }) else {
            return Ok(None);
        };
        let mut text = format!("{line}\n");
        match mode {
            "counts" | "observables" => {
                let stamp = line.split(',').next().unwrap();
                self.clock.advance(stamp)?;
                if mode == "observables" {
                    tables::add_row(file, &line, stamp, &mut vec![0i128; columns])?;
                } else {
                    tables::add_row(file, &line, stamp, &mut vec![0u64; columns])?;
                }
            }
            "histogram" => {
                let stamp = line
                    .strip_prefix(tables::TIME)
                    .ok_or_else(|| file.error("missing histogram time"))?;
                self.clock.advance(stamp)?;
                while let Some(row) = file.next()? {
                    if row.starts_with(tables::TIME) {
                        self.pending = Some(row);
                        break;
                    }
                    tables::entry(file, &row)?;
                    text.push_str(&row);
                    text.push('\n');
                }
            }
            "xyz" => {
                let (n, _, iteration) = coordinates::header(file, &line, &mut self.iteration)?;
                text.push_str(&iteration);
                text.push('\n');
                for _ in 0..n {
                    let row = file.next()?.ok_or("truncated XYZ coordinates")?;
                    coordinates::point(file, &row)?;
                    text.push_str(&row);
                    text.push('\n');
                }
            }
            _ => unreachable!(),
        }
        Ok(Some(text))
    }
}
