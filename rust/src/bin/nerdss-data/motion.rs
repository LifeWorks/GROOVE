//! Read-only access to saved, centered GROOVE coordinates in nm.
//! Entries describe observations, never a reconstructed simulation.
//! A molecule index is local to one observation.
use super::{coordinates, saved, Input, Result};
use crate::Model;
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{BufRead, BufReader, Seek, SeekFrom},
    path::{Path, PathBuf},
};

mod annotations;
mod pdb;
pub use annotations::{Checkpoint, Endpoint, Particle};

pub type Point = [f64; 3];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub lengths: Point,
    pub sphere_nm: Option<f64>,
    pub compartment_nm: Option<f64>,
}
impl Cell {
    pub fn center(&self, mut pos: Point) -> Point {
        for (x, d) in pos.iter_mut().zip(self.lengths) {
            *x -= d * 0.5;
        }
        pos
    }
}

#[derive(Clone, Debug)]
struct Kind {
    name: String,
    sites: Vec<String>,
}
/// Fields copied from an already parsed deck. No graphics dependency.
#[derive(Clone, Debug)]
pub struct Layout {
    pub cell: Cell,
    pub step_us: f64,
    kinds: Vec<Kind>,
}

impl From<&Model> for Layout {
    fn from(m: &Model) -> Self {
        Self {
            cell: Cell {
                lengths: m.size,
                sphere_nm: m.sphere_radius(),
                compartment_nm: m.compartment.as_ref().map(|c| c.radius),
            },
            step_us: m.dt,
            kinds: m
                .templates
                .iter()
                .filter(|t| !t.implicit)
                .map(|t| Kind {
                    name: t.name.clone(),
                    sites: t.sites.iter().map(|s| s.name.clone()).collect(),
                })
                .collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Molecule {
    pub name: String,
    pub center: Point,
    pub sites: Vec<(String, Point)>,
    /// Native PDB group number, if present. It does not identify a specific bond.
    pub group: Option<usize>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub step: u64,
    pub cell: Cell,
    pub molecules: Vec<Molecule>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Format {
    Pdb,
    Xyz,
}
#[derive(Debug)]
struct Entry {
    step: u64,
    offset: u64,
    line: usize,
    pdb: Option<PathBuf>,
}
/// Numeric PDB order or byte addresses of XYZ headers. Space for the index
/// scales with the number of frames. Only a requested frame is decoded.
#[derive(Debug)]
pub struct Catalog {
    directory: PathBuf,
    format: Format,
    entries: Vec<Entry>,
    layout: Option<Layout>,
    xyz: BTreeMap<String, usize>,
    labels: BTreeMap<String, usize>,
}

fn check(stop: &impl Fn() -> bool) -> Result<()> {
    if stop() {
        return Err("Trajectory read cancelled".into());
    }
    Ok(())
}
impl Catalog {
    /// Open one segment. Prefer a supplied model for complete labels and
    /// geometry. A PDB with CRYST1 is independently readable.
    pub fn open(
        root: &Path,
        format: Format,
        layout: Option<Layout>,
        stop: impl Fn() -> bool,
    ) -> Result<Self> {
        check(&stop)?;
        let directory = root.to_owned();
        let mut labels = BTreeMap::new();
        let mut xyz = BTreeMap::new();
        if let Some(layout) = &layout {
            for (i, k) in layout.kinds.iter().enumerate() {
                let label: String = k.name.chars().take(4).collect();
                if labels.insert(label.clone(), i).is_some() {
                    return Err(format!("Ambiguous four-character trajectory label {label}. Use unique template prefixes.").into());
                }
                xyz.insert(label, k.sites.len());
            }
        }
        let entries = match format {
            Format::Pdb => pdb::entries(root, &stop)?,
            Format::Xyz => {
                if layout.is_none() {
                    return Err("XYZ needs the matching .inp and .mol files to separate molecules and sites.".into());
                }
                index_xyz(&root.join("trajectory.xyz"), &stop)?
            }
        };
        if entries.is_empty() {
            return Err(format!("No recorded {format:?} frames in {}", root.display()).into());
        }
        Ok(Self {
            directory,
            format,
            entries,
            layout,
            xyz,
            labels,
        })
    }
    pub fn format(&self) -> Format {
        self.format
    }
    pub fn steps(&self) -> impl ExactSizeIterator<Item = u64> + DoubleEndedIterator + '_ {
        self.entries.iter().map(|e| e.step)
    }
    pub fn path(&self, index: usize) -> Result<PathBuf> {
        let entry = self.entries.get(index).ok_or("Unknown trajectory frame")?;
        Ok(entry
            .pdb
            .as_ref()
            .cloned()
            .unwrap_or_else(|| self.directory.join("trajectory.xyz")))
    }
    pub fn read(&self, index: usize, stop: impl Fn() -> bool) -> Result<Frame> {
        check(&stop)?;
        let path = self.path(index)?;
        let entry = &self.entries[index];
        if entry.pdb.is_some() {
            return pdb::read(self, &path, entry.step, &stop);
        }
        let mut file = File::open(&path)?;
        file.seek(SeekFrom::Start(entry.offset))?;
        let mut input = Input {
            path,
            lines: BufReader::new(file).lines(),
            number: entry.line,
        };
        let header = input
            .next()?
            .ok_or("Missing XYZ frame. Refresh this run.")?;
        let (n, step, _) = coordinates::header(&mut input, &header, &mut None)?;
        if step != entry.step {
            return Err(input
                .error("XYZ changed since opening. Refresh this run.")
                .into());
        }
        let layout = self.layout.as_ref().ok_or("Missing XYZ template layout")?;
        let mut molecules = Vec::<Molecule>::new();
        saved::xyz_particles(&mut input, &self.xyz, step, n, |label, pos, site| {
            check(&stop)?;
            let kind = &layout.kinds[self.labels[label]];
            if let Some(i) = site {
                molecules
                    .last_mut()
                    .ok_or("Missing XYZ center")?
                    .sites
                    .push((kind.sites[i].clone(), pos));
            } else {
                molecules.push(Molecule {
                    name: kind.name.clone(),
                    center: pos,
                    sites: vec![],
                    group: None,
                });
            }
            Ok(())
        })?;
        Ok(Frame {
            step,
            cell: layout.cell,
            molecules,
        })
    }
}

fn index_xyz(path: &Path, stop: &impl Fn() -> bool) -> Result<Vec<Entry>> {
    let mut r = BufReader::new(File::open(path).map_err(|e| format!("{} ({e})", path.display()))?);
    let mut entries = Vec::new();
    let mut row = String::new();
    let mut last = None;
    let mut offset = 0;
    let mut line = 0;
    loop {
        check(stop)?;
        row.clear();
        let bytes = r.read_line(&mut row)?;
        if bytes == 0 {
            break;
        }
        let mut address = Entry {
            step: 0,
            offset,
            line,
            pdb: None,
        };
        let count = coordinates::xyz_length(&row)
            .map_err(|e| format!("{}:{}: {e}", path.display(), line + 1))?;
        row.clear();
        let read = r.read_line(&mut row)?;
        let step = coordinates::xyz_iteration(row.trim_end_matches(['\r', '\n']), &mut last)
            .map_err(|e| format!("{}:{}: {e}", path.display(), line + 2))?;
        address.step = step;
        offset += (bytes + read) as u64;
        line += 2;
        for i in 0..count {
            if i.is_multiple_of(4096) {
                check(stop)?;
            }
            let n = r.skip_until(b'\n')?;
            if n == 0 {
                return Err(format!(
                    "{}: incomplete XYZ frame at step {step}. Wait for output and refresh.",
                    path.display()
                )
                .into());
            }
            offset += n as u64;
            line += 1;
        }
        entries.push(address);
    }
    Ok(entries)
}

#[cfg(test)]
mod tests;
