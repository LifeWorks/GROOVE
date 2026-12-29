//! Extract display names and sphere radii from existing inventories.
//! These values are used solely in the Simularium display dictionary.
use super::error;
use nerdss_rs::editor::Inventory;
use pyo3::prelude::*;
use std::{collections::BTreeMap, path::PathBuf};

type Radii = Vec<(String, f64)>;
type Display = Vec<(String, Radii)>;

fn triplet(value: &str) -> PyResult<[f64; 3]> {
    let v: Vec<f64> = value
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .map_err(error)?;
    if v.len() != 3 || v.iter().any(|x| !x.is_finite()) {
        return Err(error(format!(
            "Expected three finite display coordinates in {value}"
        )));
    }
    Ok([v[0], v[1], v[2]])
}

// The display convention has overrides for simple, named, unbound sites.
// A state, bond or multi-site expression does not define such an override.
fn explicit_sizes(model: Inventory) -> PyResult<BTreeMap<(String, String), f64>> {
    let mut radii = BTreeMap::new();
    let simple = |c: char| c.is_ascii_alphanumeric() || c == '_';
    for field in model.fields {
        if !field.name.eq_ignore_ascii_case("sigma") {
            continue;
        }
        let Some(eq) = field.reaction else { continue };
        if !eq.contains("<->") {
            continue;
        }
        let radius = 0.6 * field.value.parse::<f64>().map_err(error)?;
        for pair in eq.split(')') {
            let Some((prefix, site)) = pair.rsplit_once('(') else {
                continue;
            };
            let name = prefix.rsplit(|c| !simple(c)).next().unwrap_or_default();
            if !site.is_empty() && !name.is_empty() && site.chars().all(simple) {
                radii.insert((name.to_string(), site.to_string()), radius);
            }
        }
    }
    Ok(radii)
}

#[pyfunction]
fn display_radii(py: Python<'_>, model: PathBuf, templates: Vec<PathBuf>) -> PyResult<Display> {
    py.detach(move || {
        let custom = explicit_sizes(Inventory::read(&model).map_err(error)?)?;
        let mut output = Vec::new();
        for path in templates {
            let record = Inventory::read(&path).map_err(error)?;
            let lookup = |key: &str| {
                record
                    .fields
                    .iter()
                    .find(|f| f.name.eq_ignore_ascii_case(key))
                    .map(|f| f.value.as_str())
                    .ok_or_else(|| error(format!("Missing {key} in {}", path.display())))
            };
            let label = lookup("name")?.to_owned();
            let center = triplet(lookup("COM")?)?;
            let mut names = Vec::new();
            let mut total = 0.;
            for item in record.fields {
                if item.section == "sites" && !item.name.eq_ignore_ascii_case("COM") {
                    let position = triplet(&item.value)?;
                    total += center
                        .iter()
                        .zip(position)
                        .map(|(a, b)| (a - b).powi(2))
                        .sum::<f64>()
                        .sqrt();
                    names.push(item.name);
                }
            }
            let base = 0.3 * (total / names.len().max(1) as f64);
            let mut sizes = Vec::new();
            for name in names {
                let value = custom
                    .get(&(label.clone(), name.clone()))
                    .copied()
                    .unwrap_or(base);
                sizes.push((name, value));
            }
            let com = if sizes.is_empty() {
                1.
            } else {
                sizes.iter().map(|(_, r)| r).sum::<f64>() / sizes.len() as f64
            };
            sizes.push(("COM".to_string(), com));
            output.push((label, sizes));
        }
        Ok(output)
    })
}

pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(display_radii, m)?)?;
    Ok(())
}
