use super::{decode, encode, json::J, Format};
use crate::{Model, Result};
use std::fmt::Write;

fn at(v: &J, index: usize) -> Result<&J> {
    v.array()?
        .get(index)
        .ok_or_else(|| format!("missing archive item {index}"))
}

fn blank_header(data: &str) -> Result<(String, String, String)> {
    let (prefix, body) = data
        .split_once("#MolTemplates")
        .ok_or("missing template section")?;
    let mut geometry = String::new();
    let mut cutoff = String::new();
    let mut result = String::new();
    for row in prefix.lines() {
        let (key, n, dest) = if row.starts_with("implicitLipidsParams =") {
            ("implicitLipidsParams", 7, &mut geometry)
        } else if row.starts_with("rMaxLimit =") {
            ("rMaxLimit", 1, &mut cutoff)
        } else {
            writeln!(result, "{row}").unwrap();
            continue;
        };
        let mut values = row.split_once('=').unwrap().1.split_whitespace();
        let core = values.by_ref().take(n).collect::<Vec<_>>();
        writeln!(result, "{key} = {}", core.join(" ")).unwrap();
        *dest = values.collect::<Vec<_>>().join(" ");
    }
    result.push_str("#MolTemplates");
    result.push_str(body);
    Ok((result, geometry, cutoff))
}

fn list<'a>(parent: &'a mut J, key: &str) -> Result<&'a mut Vec<J>> {
    match parent.fields_mut()?.get_mut(key) {
        Some(J::Array(list)) => Ok(list),
        _ => Err(format!("missing array {key}")),
    }
}

fn transfers(root: &mut J, model: &Model, metadata: &str) -> Result<()> {
    let c = model
        .compartment
        .as_ref()
        .ok_or("unexpected transmission metadata")?;
    let values = metadata.split_whitespace().collect::<Vec<_>>();
    let ["TX1", _, _, _, records @ ..] = values.as_slice() else {
        return Err("missing transmission metadata".into());
    };
    let params = root
        .fields_mut()?
        .get_mut("parameters")
        .ok_or("missing parameters")?;
    let membrane = params
        .fields_mut()?
        .get_mut("membrane")
        .ok_or("missing membrane")?;
    membrane.set("compartmentSiteD", J::Real(c.diffusion))?;
    membrane.set("compartmentSiteRho", J::Real(c.density))?;
    let reactions = root
        .fields_mut()?
        .get_mut("reactions")
        .ok_or("missing reactions")?;
    let rows = list(reactions, "transmission")?;
    let (records, extra) = records.as_chunks::<3>();
    if rows.len() != records.len() || !extra.is_empty() {
        return Err("inconsistent number of transfer records".into());
    }
    for (row, sites) in rows.iter_mut().zip(records) {
        for (key, name, leg) in [
            ("reactantMolList", "reactantList", sites[0]),
            ("productMolList", "productList", sites[1]),
        ] {
            let active = at(row.get(key)?, 0)?
                .get("interfaceList")?
                .array()?
                .iter()
                .find(|i| i.get("ifaceName").and_then(J::string).ok() == Some(leg))
                .ok_or("unknown compartment transfer site")?
                .clone();
            row.set(name, J::Array(vec![active]))?;
        }
        row.set("bindRadius", J::Real(crate::input::finite(sites[2])?))?;
    }
    // The reference suppresses transmission for a member of a bonded
    // complex. Rust re-evaluates this condition directly from the graph.
    let sizes = root
        .get("complexes")?
        .get("list")?
        .array()?
        .iter()
        .map(|v| Ok(v.get("memberList")?.array()?.len()))
        .collect::<Result<Vec<_>>>()?;
    let particles = root
        .fields_mut()?
        .get_mut("molecules")
        .ok_or("missing molecules")?;
    for particle in list(particles, "list")? {
        let group = particle.get("myComIndex")?.count()?;
        let linked = *sizes.get(group).ok_or("missing transfer complex")? > 1;
        particle.set("enforceCompartmentBC", J::Bool(linked))?;
    }
    Ok(())
}

// Reconstruct the entry population from declaration groups and their
// reaction lists. A fresh table is materialized by the downstream solver.
fn surface(root: &mut J, model: &Model) -> Result<()> {
    let templates = root.get("molTemplates")?.get("templates")?;
    let states = at(at(templates, 0)?.get("interfaces")?, 0)?
        .get("states")?
        .array()?;
    let mut counts = vec![0i128; states.len()];
    let reactions = root.get("reactions")?.get("forward")?;
    for (kind, t) in model.templates.iter().enumerate().skip(1) {
        let interfaces = at(templates, kind)?.get("interfaces")?;
        for (copies, group) in &t.groups {
            for (index, &state) in group.iter().enumerate() {
                let row = at(at(interfaces, index)?.get("states")?, state)?;
                for number in row.get("myForwardRxns")?.array()? {
                    let r = at(reactions, number.count()?)?;
                    for leg in r.get("reactantList")?.array()? {
                        for (i, s) in states.iter().enumerate() {
                            if s.get("index")? == leg.get("absIfaceIndex")? {
                                counts[i] += *copies as i128;
                            }
                        }
                    }
                }
            }
        }
    }
    let mut pool = J::object();
    pool.set(
        "numberOfProteinEachState",
        J::Array(counts.into_iter().map(J::Int).collect()),
    )?;
    pool.set("binding2DTable", J::Array(Vec::new()))?;
    root.set("implicitLipid", pool)
}

pub(crate) fn named(model: &Model, data: &str) -> Result<String> {
    let (text, mut geometry, cutoff) = blank_header(data)?;
    let mut root = decode(&text, true)?;
    let settings = &model.templates[0].numerics;
    let mut policy = J::object();
    for (key, value) in settings.named() {
        let v = if key == "vec3DCoordinatePrecision" {
            J::Int(settings.precision.into())
        } else {
            J::Real(value)
        };
        policy.set(key, v)?;
    }
    let params = root
        .fields_mut()?
        .get_mut("parameters")
        .ok_or("missing parameters")?;
    params.set("numerics", policy)?;
    if model.histogram_mol_states {
        params.set("histogramMolStates", J::Bool(true))?;
    }
    if model.compartment.is_some() {
        transfers(&mut root, model, &geometry)?;
        geometry.clear();
    }
    if model.templates[0].implicit {
        surface(&mut root, model)?;
    }
    if model.exchange == Format::Positional {
        if !geometry.is_empty() || !cutoff.is_empty() {
            return Err("the 1.4 positional writer cannot retain GROOVE history metadata, use --export-cpp-json".into());
        }
        return encode(&mut root, false);
    }
    if !model.optimized || !geometry.is_empty() || !cutoff.is_empty() {
        let mut extra = J::object();
        extra.set("version", J::Int(1))?;
        extra.set("optimized", J::Bool(model.optimized))?;
        if !model.optimized {
            extra.set("numericsEnabled", J::Bool(settings.enabled))?;
        }
        if !geometry.is_empty() {
            extra.set("geometry", J::Str(geometry))?;
        }
        if !cutoff.is_empty() {
            extra.set("cutoff", J::Str(cutoff))?;
        }
        root.set("groove", extra)?;
    }
    Ok(format!("{root}\n"))
}
