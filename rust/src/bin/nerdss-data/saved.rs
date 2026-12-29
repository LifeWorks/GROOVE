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
        let mut fields = line.split_whitespace();
        if !matches!(fields.next(), Some("ATOM" | "HETATM")) {
            continue;
        }
        let data: Vec<_> = fields.take(7).collect();
        let [_, site, label, _, x, y, z] = data.as_slice() else {
            return Err(input
                .error("expected a GROOVE PDB atom and three coordinates")
                .into());
        };
        let pos = coordinates::coordinates(&[x, y, z]).map_err(|e| input.error(&e.to_string()))?;
        atoms.push(((*label).into(), (*site).into(), pos));
    }
    Ok(atoms)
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
        let mut left = count;
        while left > 0 {
            let line = input
                .next()?
                .ok_or_else(|| input.error("incomplete XYZ frame"))?;
            let (label, position) = coordinates::point(input, &line)?;
            let sites = *self.sites.get(label).ok_or_else(|| {
                input.error(&format!(
                    "no .mol site count for {label} at iteration {step}"
                ))
            })?;
            if sites >= left {
                return Err(input
                    .error(&format!("incomplete {label} particle at iteration {step}"))
                    .into());
            }
            for _ in 0..sites {
                let row = input
                    .next()?
                    .ok_or_else(|| input.error("missing XYZ site"))?;
                if coordinates::point(input, &row)?.0 != label {
                    return Err(input
                        .error(&format!("expected a site of {label} at iteration {step}"))
                        .into());
                }
            }
            centers.push((label.to_owned(), position));
            left -= sites + 1;
        }
        Ok(Some((step, centers)))
    }
}
