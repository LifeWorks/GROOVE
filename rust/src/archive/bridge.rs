//! Keep solver-specific interpretation in the existing serial model and
//! trajectory readers. Only the envelope and layout are translated here.
use super::{decode, encode, json::J, wire::word};
use crate::{input::Fields, numerics::Numerics, Result};
use std::{fmt::Write, path::Path};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Format {
    #[default]
    Historical,
    Positional,
    Json,
}

impl Format {
    pub fn selected(value: Option<&str>, optimized: bool) -> Result<Self> {
        match value {
            Some(raw) if crate::input::output_flag("legacyRestartFormat", raw)? => {
                Ok(Self::Positional)
            }
            Some(_) => Ok(Self::Json),
            None if optimized => Ok(Self::Json),
            None => Ok(Self::Historical),
        }
    }
}

pub(crate) struct Source {
    pub text: String,
    pub format: Format,
    pub optimized: bool,
    settings: Option<Numerics>,
    histogram: bool,
}

impl Source {
    pub fn declarations(&self, input: &mut String) {
        if let Some(n) = self.settings {
            let mut extra = String::new();
            if n.enabled {
                for (key, val) in n.named() {
                    writeln!(extra, "numerics{key}={val}").unwrap();
                }
            }
            if self.histogram {
                extra.push_str("histogramMolStates=true\n");
            }
            if self.format == Format::Positional {
                extra.push_str("legacyRestartFormat=true\n");
            }
            input.insert_str("start parameters\n".len(), &extra);
        }
    }
    pub fn check(&self, model: &crate::Model) -> Result<()> {
        if let Some(saved) = self.settings {
            let current = &model.templates[0].numerics;
            for ((key, a), (_, b)) in saved.named().into_iter().zip(current.named()) {
                if a != b {
                    return Err(format!(
                        "archive numerics{key} differs from the supplied model"
                    ));
                }
            }
        }
        Ok(())
    }
}

fn suffix(value: &str) -> Result<&str> {
    if value.contains(['\n', '\r', '#', '\0']) {
        return Err("invalid GROOVE archive metadata".into());
    }
    Ok(value)
}

// Keep the model identity, birth order and contact history markers in the
// same locations used by older GROOVE archives. TX1 has named equivalents.
fn decorate(text: &str, geometry: &str, limit: &str) -> Result<String> {
    let (header, rest) = text
        .split_once("#MolTemplates")
        .ok_or("missing archived templates")?;
    let mut result = String::with_capacity(text.len());
    for line in header.lines() {
        result.push_str(line);
        let extra = if line.starts_with("implicitLipidsParams =") {
            geometry
        } else if line.starts_with("rMaxLimit =") {
            limit
        } else {
            ""
        };
        if !extra.is_empty() {
            result.push(' ');
            result.push_str(suffix(extra)?);
        }
        result.push('\n');
    }
    result.push_str("#MolTemplates");
    result.push_str(rest);
    Ok(result)
}

fn transfer_header(root: &J) -> Result<String> {
    let params = root.get("parameters")?;
    let wall = params.get("membrane")?;
    let rows = root.get("reactions")?.get("transmission")?.array()?;
    let mut value = format!(
        "TX1 {:.20e} {:.20e} {}",
        wall.get("compartmentSiteD")?.real()?,
        wall.get("compartmentSiteRho")?.real()?,
        rows.len()
    );
    for row in rows {
        for key in ["reactantList", "productList"] {
            let [leg] = row.get(key)?.array()? else {
                return Err("expected a single active transfer site".into());
            };
            write!(value, " {}", word(leg.get("ifaceName")?.string()?)?).unwrap();
        }
        write!(value, " {:.20e}", row.get("bindRadius")?.real()?).unwrap();
    }
    Ok(value)
}

fn settings(p: &J) -> Result<Numerics> {
    let mut fields = Fields::new();
    if let Some(policy) = p.fields()?.get("numerics") {
        for (key, _) in Numerics::default().named() {
            let value = policy.get(key)?;
            let raw = if key == "vec3DCoordinatePrecision" {
                value.int()?.to_string()
            } else {
                value.real()?.to_string()
            };
            fields.insert(format!("numerics{}", key.to_ascii_lowercase()), raw);
        }
    }
    Numerics::parse(&mut fields, true)
}

pub(crate) fn read(path: &Path) -> Result<Source> {
    let raw = crate::read(path)?;
    convert(raw).map_err(|e| format!("{}: {e}", path.display()))
}

fn convert(raw: String) -> Result<Source> {
    let (mut root, format) = if raw.trim_start().starts_with('{') {
        (J::parse(&raw)?, Format::Json)
    } else if raw.contains("\n#NumericalSettings version") {
        (decode(&raw, false)?, Format::Positional)
    } else {
        return Ok(Source {
            text: raw,
            format: Format::Historical,
            settings: None,
            histogram: false,
            optimized: false,
        });
    };
    let params = root.get("parameters")?;
    let mut numerical = settings(params)?;
    let histogram = params
        .fields()?
        .get("histogramMolStates")
        .map(J::flag)
        .transpose()?
        .unwrap_or(false);
    let compartment = params
        .get("implicitLipidParams")?
        .get("hasCompartment")?
        .flag()?;
    let mut geometry = if compartment {
        transfer_header(&root)?
    } else {
        String::new()
    };
    let mut limit = String::new();
    let mut optimized = true;
    if let Some(extra) = root.fields()?.get("groove") {
        if extra.get("version")?.int()? != 1 {
            return Err("unknown GROOVE archive version".into());
        }
        optimized = extra.get("optimized")?.flag()?;
        if !optimized {
            numerical.enabled = extra
                .fields()?
                .get("numericsEnabled")
                .map(J::flag)
                .transpose()?
                .unwrap_or_else(|| numerical.named() != Numerics::default().named());
            if !numerical.enabled && numerical.named() != Numerics::default().named() {
                return Err("disabled numerical settings differ from historical defaults".into());
            }
        }
        if let Some(x) = extra.fields()?.get("geometry") {
            if compartment {
                return Err("unexpected second compartment record".into());
            }
            geometry = suffix(x.string()?)?.into();
        }
        if let Some(x) = extra.fields()?.get("cutoff") {
            limit = suffix(x.string()?)?.into();
        }
    }
    // The Rust implicit solver rebuilds the radial table from its inputs.
    // Require a valid declared population and table even though it is not
    // the lookup cache for the Rust solver.
    if params
        .get("implicitLipidParams")?
        .get("implicitLipid")?
        .flag()?
    {
        let pool = root.get("implicitLipid")?;
        let states = params.get("membrane")?.get("nStates")?.count()?;
        let counts = pool.get("numberOfProteinEachState")?.array()?;
        if counts.len() != states || counts.iter().any(|n| n.count().is_err()) {
            return Err("invalid implicit protein census".into());
        }
        for entry in pool.get("binding2DTable")?.array()? {
            for key in ["ka", "Dtot", "kb", "probability"] {
                entry.get(key)?.real()?;
            }
        }
    }
    let internal = encode(&mut root, true)?;
    let text = decorate(&internal, &geometry, &limit)?;
    Ok(Source {
        text,
        format,
        settings: Some(numerical),
        histogram,
        optimized,
    })
}
