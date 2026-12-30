//! Read the simulator's PDB dialect. Positions are in nm and shifted to
//! the positive box. Blank group columns occur in XYZ conversions.
use super::*;

pub(super) fn entries(dir: &Path, stop: &impl Fn() -> bool) -> Result<Vec<Entry>> {
    let mut paths = BTreeMap::new();
    for item in fs::read_dir(dir).map_err(|e| format!("{} ({e})", dir.display()))? {
        check(stop)?;
        let file = item?.path();
        if !file
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("pdb"))
        {
            continue;
        }
        let Some(label) = file.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if !label.bytes().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let step = label.parse()?;
        if paths.insert(step, file).is_some() {
            return Err(format!("Duplicate PDB step {step} in {}", dir.display()).into());
        }
    }
    Ok(paths
        .into_iter()
        .map(|(step, p)| Entry {
            step,
            offset: 0,
            line: 0,
            pdb: Some(p),
        })
        .collect())
}

fn resolve_type<'a>(c: &'a Catalog, short: &str, segment: &str) -> Result<Option<&'a Kind>> {
    let Some(layout) = &c.layout else {
        return Ok(None);
    };
    if let Some(i) = c.labels.get(segment) {
        let k = &layout.kinds[*i];
        if k.name.chars().take(3).collect::<String>() != short {
            return Err(format!("Inconsistent PDB type {short} and segment {segment}").into());
        }
        return Ok(Some(k));
    }
    let mut candidates = layout
        .kinds
        .iter()
        .filter(|t| t.name.chars().take(3).eq(short.chars()));
    let k = candidates
        .next()
        .ok_or_else(|| format!("Unknown PDB type {short}. Check the selected input."))?;
    if candidates.next().is_some() {
        return Err(
            format!("Ambiguous PDB type {short}. A distinct segment label is required.").into(),
        );
    }
    Ok(Some(k))
}

fn cell_from_header(line: &str, reference: Option<Cell>) -> Result<Point> {
    // PdbFrame writes left-aligned lengths with a minimum width of nine.
    // The angle fields identify this dialect even when two lengths touch.
    let values = &line[6..];
    let mut fields = values.split_whitespace();
    let mut fixed = None;
    if let Some(dimensions) = values.strip_suffix("90     90     90      P 1") {
        if dimensions.len() == 27 && dimensions.is_ascii() {
            fixed = Some([&dimensions[..9], &dimensions[9..18], &dimensions[18..]]);
        } else if dimensions.len() > 27 {
            // A longer decimal can absorb digits from its neighbor. Only a
            // model reproducing the exact record resolves such a boundary.
            if let Some(Cell {
                lengths: [a, b, c], ..
            }) = reference
            {
                if dimensions == format!("{a:<9}{b:<9}{c:<9}") {
                    return Ok([a, b, c]);
                }
            }
            return Err("Ambiguous CRYST1 dimensions. Select the matching .inp file.".into());
        }
    }
    let mut lengths = [0.; 3];
    for (i, d) in lengths.iter_mut().enumerate() {
        let value = match fixed {
            Some(columns) => columns[i].trim(),
            None => fields.next().ok_or("Missing PDB cell dimension")?,
        };
        *d = value.parse::<f64>()?;
        if !d.is_finite() || *d < 0. {
            return Err("Expected finite nonnegative cell dimensions".into());
        }
    }
    if lengths == [0.; 3] {
        return Err("Empty PDB cell".into());
    }
    Ok(lengths)
}
pub(super) fn read(c: &Catalog, path: &Path, step: u64, stop: &impl Fn() -> bool) -> Result<Frame> {
    let mut cell = c.layout.as_ref().map(|l| l.cell);
    let mut molecules = Vec::<Molecule>::new();
    let mut kind: Option<&Kind> = None;
    let mut group = None;
    let mut last = String::new();
    let mut native = false;
    let mut end = false;
    let finish = |m: &Molecule, k: Option<&Kind>| -> Result<()> {
        if k.is_some_and(|k| m.sites.len() != k.sites.len()) {
            return Err(format!(
                "{}: incomplete sites for {} at step {step}",
                path.display(),
                m.name
            )
            .into());
        }
        Ok(())
    };
    let file = File::open(path).map_err(|e| format!("{} ({e})", path.display()))?;
    for (i, row) in BufReader::new(file).lines().enumerate() {
        check(stop)?;
        let row = row?;
        let location = || format!("{}:{}", path.display(), i + 1);
        if let Some(title) = row.strip_prefix("TITLE  PDB TIMESTEP ") {
            if title.trim().parse::<u64>()? != step {
                return Err(format!("{}: title and filename disagree", location()).into());
            }
            native = true;
            continue;
        }
        if row.starts_with("CRYST1") {
            let lengths = cell_from_header(&row, cell)?;
            if cell.is_some_and(|c| c.lengths != lengths) {
                return Err(format!("{}: cell differs from the selected input", location()).into());
            }
            cell.get_or_insert(Cell {
                lengths,
                sphere_nm: None,
                compartment_nm: None,
            });
            continue;
        }
        if row.trim() == "END" {
            end = true;
            continue;
        }
        let Some((label, site, xyz)) =
            saved::pdb_atom(&row).map_err(|e| format!("{}: {e}", location()))?
        else {
            continue;
        };
        if end {
            return Err(format!("{}: unexpected coordinates after END", location()).into());
        }
        let pos = cell
            .ok_or("Missing CRYST1. Select the corresponding .inp to center PDB coordinates.")?
            .center(xyz);
        let segment = if native {
            row.get(66..).unwrap_or("").trim()
        } else {
            ""
        };
        let component = if native {
            row.get(60..66).unwrap_or("").trim()
        } else {
            ""
        };
        let id = if component.is_empty() {
            None
        } else {
            Some(component.parse()?)
        };
        if site == "COM" {
            if let Some(m) = molecules.last() {
                finish(m, kind)?;
            }
            kind = resolve_type(c, &label, segment)?;
            group = id;
            let name = kind.map_or_else(
                || {
                    if segment.is_empty() {
                        label.clone()
                    } else {
                        segment.to_owned()
                    }
                },
                |k| k.name.clone(),
            );
            last = label;
            molecules.push(Molecule {
                name,
                center: pos,
                sites: vec![],
                group,
            });
        } else {
            let m = molecules
                .last_mut()
                .ok_or_else(|| format!("{}: site before COM", location()))?;
            if last != label || group != id {
                return Err(format!("{}: inconsistent site record", location()).into());
            }
            let name = if let Some(k) = kind {
                let Some(s) = k
                    .sites
                    .get(m.sites.len())
                    .filter(|s| s.chars().take(4).eq(site.chars()))
                else {
                    return Err(
                        format!("{}: unexpected site {site} for {}", location(), m.name).into(),
                    );
                };
                s.clone()
            } else {
                site
            };
            m.sites.push((name, pos));
        }
    }
    if native && !end {
        return Err(format!(
            "Incomplete file {}. Wait for END and refresh.",
            path.display()
        )
        .into());
    }
    if let Some(m) = molecules.last() {
        finish(m, kind)?;
    } else if !end {
        return Err(format!("No complete frame in {}", path.display()).into());
    }
    Ok(Frame {
        step,
        cell: cell.ok_or("Missing PDB cell")?,
        molecules,
    })
}
