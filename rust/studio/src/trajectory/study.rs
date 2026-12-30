//! The time cursor indexes stored observations. It never advances a solver.
use super::links::Details;
use crate::{
    history,
    project::{Record, display, filename, is},
    task::{Result, check, io, stopped},
};
use nerdss_rs::{
    Model,
    analysis::{
        self, CountTable, Run,
        motion::{Catalog, Format, Frame, Layout},
    },
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

#[derive(Clone, Default, Debug)]
pub struct Request {
    pub path: PathBuf,
    pub model: Option<PathBuf>,
    pub source: Option<Format>,
    pub history: bool,
}

struct Part {
    catalog: Catalog,
    data: PathBuf,
    input: Option<PathBuf>,
    optimized: bool,
    end: u64,
}

pub struct Moment {
    pub step: u64,
    pub us: Option<f64>,
    pub part: usize,
    frame: usize,
}

pub struct Study {
    pub root: PathBuf,
    pub items: Vec<Moment>,
    pub counts: CountTable,
    pub format: Format,
    pub initial: usize,
    pub notes: Vec<String>,
    parts: Vec<Part>,
}

pub struct Observation {
    pub frame: Frame,
    pub details: Details,
    pub file: PathBuf,
    pub deck: Option<PathBuf>,
}

fn record(root: &Path) -> Record {
    Record::read(Run {
        id: filename(root),
        relative: ".".into(),
        path: root.to_owned(),
    })
}

fn segment_roots(origin: &Path, chain: bool) -> Result<Vec<Record>> {
    let r = record(origin);
    if !chain {
        return Ok(vec![r]);
    }
    if r.receipt["stream"] == "native_checkpoint" {
        return history::lineage(r);
    }
    if r.receipt["stream"] == "joined" {
        let base = origin.parent().ok_or("Cannot locate the original runs.")?;
        let segments = r.receipt["segments"]
            .as_array()
            .ok_or("Missing joined segment list.")?;
        let name = segments
            .last()
            .and_then(|s| s["segment"].as_str())
            .ok_or("Missing final run.")?;
        if Path::new(name).file_name() != Some(name.as_ref()) {
            return Err("Invalid segment name".into());
        }
        let parts = history::lineage(record(&base.join(name)))?;
        if parts.len() != segments.len()
            || parts
                .iter()
                .zip(segments)
                .any(|(p, v)| filename(&p.run.path) != v["segment"] || p.receipt != v["receipt"])
        {
            return Err("The joined history and its source records no longer agree.".into());
        }
        return Ok(parts);
    }
    Ok(vec![r])
}
struct Location {
    root: PathBuf,
    selected: Option<(Format, PathBuf)>,
    step: Option<u64>,
}
fn locate(p: &Path) -> Result<Location> {
    let p = p.canonicalize().map_err(|e| {
        format!(
            "Choose an existing run directory or recorded file. {} ({e})",
            p.display()
        )
    })?;
    let mut dir = p.as_path();
    let mut format = None;
    let mut step = None;
    if p.is_file() {
        if is(&p, "pdb") {
            format = Some(Format::Pdb);
            step = Some(
                p.file_stem()
                    .and_then(|v| v.to_str())
                    .and_then(|v| v.parse().ok())
                    .ok_or("Choose a numbered GROOVE PDB file.")?,
            );
        } else if p.ends_with("trajectory.xyz") {
            format = Some(Format::Xyz);
        } else {
            return Err(
                "Choose a run, PDB directory, numbered .pdb frame or trajectory.xyz.".into(),
            );
        }
        dir = p.parent().ok_or("Missing output folder")?;
    }
    // Remember an explicit directory even for a snapshot copied out
    // of the normal DATA/PDB tree. Only auto-discover unselected parts.
    let folder = dir.to_owned();
    if dir.ends_with("PDB") && format != Some(Format::Xyz) {
        dir = dir.parent().ok_or("Missing PDB parent")?;
        format = Some(Format::Pdb);
    }
    if dir.ends_with("DATA") {
        dir = dir.parent().ok_or("Missing run folder")?
    }
    Ok(Location {
        root: dir.to_owned(),
        selected: format.map(|f| (f, folder)),
        step,
    })
}

fn input(record: &Record, override_path: Option<&Path>) -> Result<Option<PathBuf>> {
    if let Some(p) = override_path {
        return Ok(Some(p.to_owned()));
    }
    let root = &record.run.path;
    if let Some(name) = record.arg("-f").and_then(|n| Path::new(n).file_name()) {
        let p = root.join(name);
        if p.is_file() {
            return Ok(Some(p));
        }
    }
    if let Ok(v) = fs::read_to_string(root.join("groove.input"))
        && let Some(name) = v.lines().next().and_then(|l| Path::new(l).file_name())
    {
        let p = root.join(name);
        if p.is_file() {
            return Ok(Some(p));
        }
    }
    let default = root.join("parms.inp");
    if default.is_file() {
        return Ok(Some(default));
    }
    let mut decks = fs::read_dir(root)
        .map_err(io)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| is(p, "inp"));
    let deck = decks.next();
    if decks.next().is_some() {
        return Err(format!(
            "Several inputs in {}. Choose the matching .inp file.",
            display(root)
        ));
    }
    Ok(deck)
}

fn pdb_folder(root: &Path, data: &Path) -> Result<PathBuf> {
    let p = data.join("PDB");
    let q = root.join("PDB");
    if p.is_dir() && q.is_dir() && p.canonicalize().map_err(io)? != q.canonicalize().map_err(io)? {
        return Err("Two distinct PDB folders. Choose an unambiguous run.".into());
    }
    Ok(if p.is_dir() { p } else { q })
}

fn append(t: &mut CountTable, mut next: CountTable) -> Result<()> {
    if next.times.is_empty() {
        return Err("Empty copy-number table.".into());
    }
    if t.times.is_empty() {
        *t = next;
        return Ok(());
    }
    if t.fields != next.fields
        || t.times.last() != next.times.first()
        || t.columns
            .iter()
            .zip(&next.columns)
            .any(|(a, b)| a.last() != b.first())
    {
        return Err("Cannot link count tables at a changed restart boundary.".into());
    }
    t.times.extend(next.times.drain(1..));
    for (a, b) in t.columns.iter_mut().zip(next.columns) {
        a.extend(b.into_iter().skip(1))
    }
    t.integer_times = None;
    Ok(())
}
pub fn load_model(input: &Path, optimized: bool) -> Result<Model> {
    if optimized {
        Model::load_optimized(input)
    } else {
        Model::load(input)
    }
    .map_err(|e| format!("Cannot read {}. {e}", display(input)))
}
impl Study {
    pub fn parts(&self) -> usize {
        self.parts.len()
    }
    pub fn open(request: &Request, stop: &AtomicBool) -> Result<Self> {
        check(stop)?;
        let Location {
            root,
            selected,
            step: wanted,
        } = locate(&request.path)?;
        let preferred = selected.as_ref().map(|s| s.0);
        let records = segment_roots(&root, request.history)?;
        if records.len() > 1 && request.model.is_some() {
            return Err(
                "Use each segment’s saved model for a linked history. Clear the input override."
                    .into(),
            );
        }
        let mut items = Vec::<Moment>::new();
        let mut counts = CountTable::default();
        let mut parts = Vec::<Part>::new();
        let mut notes = Vec::new();
        let mut source = request.source.or(preferred);
        let mut include_counts = true;
        for r in records {
            check(stop)?;
            let dir = &r.run.path;
            let picked = selected
                .as_ref()
                .filter(|(format, _)| dir == &root && source == Some(*format));
            let data = if let Some((format, path)) = picked {
                if *format == Format::Pdb && path.ends_with("PDB") {
                    path.parent().ok_or("Missing PDB parent")?.to_owned()
                } else {
                    path.clone()
                }
            } else if dir.join("DATA").is_dir() {
                dir.join("DATA")
            } else {
                dir.clone()
            };
            let input = input(&r, request.model.as_deref())?;
            let optimized = r.receipt["profile"] == "1.4";
            let layout = input
                .as_ref()
                .map(|p| load_model(p, optimized).map(|m| Layout::from(&m)))
                .transpose()?;
            let step_us = layout.as_ref().map(|l| l.step_us);
            let (format, path) = if source == Some(Format::Xyz) {
                (Format::Xyz, data.clone())
            } else {
                let pdb = match picked {
                    Some((Format::Pdb, folder)) => folder.clone(),
                    _ => pdb_folder(dir, &data)?,
                };
                let available = source.is_none()
                    && pdb.is_dir()
                    && fs::read_dir(&pdb).map_err(io)?.flatten().any(|f| {
                        is(&f.path(), "pdb")
                            && f.path()
                                .file_stem()
                                .and_then(|v| v.to_str())
                                .is_some_and(|s| s.parse::<u64>().is_ok())
                    });
                if available || source == Some(Format::Pdb) {
                    (Format::Pdb, pdb)
                } else {
                    (Format::Xyz, data.clone())
                }
            };
            source = Some(format);
            let catalog = Catalog::open(&path, format, layout, || stopped(stop))
                .map_err(|e| format!("{} · {e}", path.display()))?;
            let first = catalog.steps().next().ok_or("No recorded frames")?;
            let end = catalog.steps().next_back().unwrap_or(first);
            let file = data.join("copy_numbers_time.dat");
            let table = if file.is_file() {
                match analysis::copy_numbers_until(&display(&file), || stopped(stop)) {
                    Ok(t) => Some(t),
                    Err(e) => {
                        notes.push(format!("Counts unavailable in {} ({e})", display(&file)));
                        None
                    }
                }
            } else {
                None
            };
            let recorded_start = table
                .as_ref()
                .and_then(|t| t.times.first())
                .map(|s| s * 1e6);
            if include_counts {
                if let Some(t) = table {
                    append(&mut counts, t)?
                } else {
                    include_counts = false;
                    counts = CountTable::default();
                }
            }
            check(stop)?;
            // Native segments record both endpoints. The first count row
            // anchors elapsed time after a restart with a changed step size.
            let origin;
            if let Some(before) = items.last() {
                let last = &parts[before.part].catalog;
                if before.step != first
                    || last
                        .read(before.frame, || stopped(stop))
                        .map_err(|e| e.to_string())?
                        != catalog
                            .read(0, || stopped(stop))
                            .map_err(|e| e.to_string())?
                {
                    return Err(
                        "The saved trajectory endpoints do not match. Open one segment at a time."
                            .into(),
                    );
                }
                origin = before.us;
            } else {
                origin = step_us.map(|dt| {
                    if first > 0 && r.receipt["stream"] == "native_checkpoint" {
                        if let Some(t) = recorded_start {
                            return t;
                        }
                        notes.push("No start time in the count table. Time uses the supplied constant step.".into());
                    }
                    first as f64 * dt
                });
            }
            for (frame, step) in catalog.steps().enumerate() {
                if !parts.is_empty() && frame == 0 {
                    continue;
                }
                let us = origin
                    .zip(step_us)
                    .map(|(start, dt)| start + (step - first) as f64 * dt);
                if us.is_some_and(|n| !n.is_finite()) {
                    return Err("Nonfinite trajectory time".into());
                }
                items.push(Moment {
                    part: parts.len(),
                    frame,
                    step,
                    us,
                });
            }
            parts.push(Part {
                catalog,
                data,
                input,
                optimized,
                end,
            });
        }
        let initial = if let Some(w) = wanted {
            items
                .binary_search_by_key(&w, |m| m.step)
                .map_err(|_| format!("Step {w} was not saved in this format."))?
        } else {
            0
        };
        if items.iter().any(|m| m.us.is_none()) {
            // One time axis per history. Never reset a missing boundary to zero.
            for item in &mut items {
                item.us = None;
            }
            notes.push("No complete input clock. Showing iterations only. Choose a matching .inp to link counts.".into());
            counts = CountTable::default();
        }
        Ok(Self {
            root,
            items,
            parts,
            format: source.ok_or("No selected trajectory")?,
            initial,
            counts,
            notes,
        })
    }
    pub fn read(&self, index: usize, stop: &AtomicBool) -> Result<Observation> {
        let stamp = self.items.get(index).ok_or("Unknown observation")?;
        let p = &self.parts[stamp.part];
        let frame = p
            .catalog
            .read(stamp.frame, || stopped(stop))
            .map_err(|e| e.to_string())?;
        let file = p.catalog.path(stamp.frame).map_err(|e| e.to_string())?;
        let details = Details::read(
            &frame,
            self.format,
            &p.data,
            p.input.as_deref().filter(|_| frame.step == p.end),
            p.optimized,
            stop,
        )?;
        Ok(Observation {
            frame,
            details,
            file,
            deck: p.input.clone(),
        })
    }
    pub fn nearest(&self, us: f64) -> usize {
        let pos = self
            .items
            .partition_point(|m| m.us.unwrap_or_default() < us);
        if pos == 0 {
            return 0;
        }
        if pos == self.items.len() {
            return pos - 1;
        }
        let mid = (self.items[pos - 1].us.unwrap_or_default()
            + self.items[pos].us.unwrap_or_default())
            / 2.;
        if us <= mid { pos - 1 } else { pos }
    }
}
