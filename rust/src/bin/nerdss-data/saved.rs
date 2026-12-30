//! Display data from recorded simulator frames. No simulation state is reconstructed.
use super::{coordinates, inputs, Input, Result};
use std::{collections::BTreeMap, path::Path};

/// One saved atom in file coordinates (nm). The two labels are the template and the site.
pub type SavedAtom = (String, String, [f64; 3]);

/// Read GROOVE's whitespace PDB dialect, including sites for the desktop viewer.
pub fn saved_atoms(path: &Path) -> Result<Vec<SavedAtom>> {
    let mut atoms = Vec::new();
    let mut input = inputs(&[path.to_string_lossy().into_owned()])?
        .pop()
        .unwrap();
    while let Some(line) = input.next()? {
        if let Some(atom) = pdb_atom(&line).map_err(|e| input.error(&e.to_string()))? {
            atoms.push(atom);
        }
    }
    Ok(atoms)
}

/// GROOVE writes three adjacent F8.1 coordinates. A large coordinate
/// can occupy the entire column without any preceding separator.
pub(super) fn pdb_atom(line: &str) -> Result<Option<SavedAtom>> {
    let mut fields = line.split_whitespace();
    if !matches!(fields.next(), Some("ATOM" | "HETATM")) {
        return Ok(None);
    }
    if let Some(columns) = line.get(0..54).filter(|s| s.is_ascii()) {
        let site = columns[12..16].trim();
        let label = columns[17..20].trim();
        if &columns[26..30] == "    "
            && !site.is_empty()
            && !label.is_empty()
            && columns[22..26].trim().parse::<usize>().is_ok()
        {
            let xyz = [&columns[30..38], &columns[38..46], &columns[46..54]];
            if let Ok(pos) = coordinates::coordinates(&xyz.map(str::trim)) {
                return Ok(Some((label.to_owned(), site.to_owned(), pos)));
            }
        }
    }
    let data: Vec<_> = fields.take(7).collect();
    let [_, site, label, _, x, y, z] = data.as_slice() else {
        return Err("expected a GROOVE PDB atom and three coordinates".into());
    };
    let pos = coordinates::coordinates(&[x, y, z])?;
    Ok(Some(((*label).into(), (*site).into(), pos)))
}

/// A saved XYZ frame. The coordinates are already relative to the box center.
pub type CenterFrame = (u64, Vec<(String, [f64; 3])>);

/// Streaming XYZ reader for complete GROOVE frames with one COM and its sites per particle.
pub struct SavedXyz {
    input: Input,
    last: Option<u64>,
    sites: BTreeMap<String, usize>,
}

impl SavedXyz {
    pub fn open(path: String, sites: BTreeMap<String, usize>) -> Result<Self> {
        Ok(Self {
            input: inputs(&[path])?.pop().unwrap(),
            last: None,
            sites,
        })
    }

    /// Decode a complete frame using the same labels and iteration checks as `groove convert xyz`.
    pub fn next_frame(&mut self) -> Result<Option<CenterFrame>> {
        let input = &mut self.input;
        let Some(first) = input.next()? else {
            return Ok(None);
        };
        let (count, step, _) = coordinates::header(input, &first, &mut self.last)?;
        let mut centers = Vec::new();
        xyz_particles(input, &self.sites, step, count, |label, position, site| {
            if site.is_none() {
                centers.push((label.to_owned(), position));
            }
            Ok(())
        })?;
        Ok(Some((step, centers)))
    }
}

/// Both the Python center stream and the seekable viewer use the same
/// grouping rule. A None site denotes a center, followed by its sites.
pub(super) fn xyz_particles(
    input: &mut Input,
    layout: &BTreeMap<String, usize>,
    step: u64,
    mut left: usize,
    mut visit: impl FnMut(&str, [f64; 3], Option<usize>) -> Result<()>,
) -> Result<()> {
    while left > 0 {
        let line = input
            .next()?
            .ok_or_else(|| input.error("incomplete XYZ frame"))?;
        let (label, position) = coordinates::point(input, &line)?;
        let sites = *layout.get(label).ok_or_else(|| {
            input.error(&format!(
                "no .mol site count for {label} at iteration {step}"
            ))
        })?;
        if sites >= left {
            return Err(input
                .error(&format!("incomplete {label} particle at iteration {step}"))
                .into());
        }
        visit(label, position, None)?;
        for site in 0..sites {
            let row = input
                .next()?
                .ok_or_else(|| input.error("missing XYZ site"))?;
            let (kind, position) = coordinates::point(input, &row)?;
            if kind != label {
                return Err(input
                    .error(&format!("expected a site of {label} at iteration {step}"))
                    .into());
            }
            visit(label, position, Some(site))?;
        }
        left -= sites + 1;
    }
    Ok(())
}
