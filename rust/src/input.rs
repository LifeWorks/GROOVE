pub mod editor;
mod mol_files;
mod rigid_ids;
pub(crate) use mol_files::MolSearch;

#[derive(Default)]
pub(crate) struct InputOptions {
    pub(crate) templates: MolSearch,
    pub(crate) optimized: bool,
}
mod steps;

use crate::{checksum, reaction::Rules, read, Result};
use std::{collections::BTreeMap, path::Path};

pub(crate) type Vec3 = [f64; 3];
pub(crate) type Fields = BTreeMap<String, String>;

#[derive(Debug, Clone)]
pub(crate) struct Site {
    pub name: String,
    pub offset: Vec3,
    pub states: Vec<String>,
}
#[derive(Debug, Clone)]
pub(crate) struct Template {
    pub numerics: crate::numerics::Numerics,
    pub name: String,
    pub copies: usize,
    pub groups: Vec<(usize, Vec<usize>)>,
    pub mass: f64,
    pub bonds: Vec<[usize; 2]>,
    pub d: Vec3,
    pub dr: Vec3,
    pub check_overlap: bool,
    pub planar: bool,
    pub fiber: bool,
    pub implicit: bool,
    pub transitions: Option<usize>,
    // The serial template records the width even when it has no table.
    disabled_transition_size: u64,
    pub sites: Vec<Site>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SerialAdd {
    Legacy,
    Current,
}

impl SerialAdd {
    pub(crate) fn mask(self) -> u64 {
        match self {
            Self::Legacy => checksum(b"serial-add"),
            Self::Current => checksum(b"serial-add-current"),
        }
    }
}

/// Validated input and indexed reactions. Coordinates are in nm, time steps in µs.
#[derive(Debug)]
pub struct Model {
    pub(crate) n: u64,
    pub(crate) optimized: bool,
    pub(crate) exchange: crate::archive::Format,
    // The original MPI main includes nItr. This changes only the run horizon.
    mpi_inclusive: bool,
    pub(crate) dt: f64,
    pub(crate) time_write: u64,
    pub(crate) traj_write: u64,
    pub(crate) restart_write: u64,
    pub(crate) pdb_write: Option<u64>,
    pub(crate) bonded_write: Option<u64>,
    pub(crate) transition_write: Option<u64>,
    pub(crate) checkpoint: Option<u64>,
    pub(crate) rng_write: bool,
    pub(crate) initial_stream: bool,
    pub(crate) bond_log: bool,
    pub(crate) histogram_mol_states: bool,
    pub(crate) size: Vec3,
    pub(crate) compartment: Option<crate::compartment::Compartment>,
    radius: Option<f64>,
    pub(crate) templates: Vec<Template>,
    pub(crate) rules: Rules,
    pub(crate) implicit: Option<crate::implicit::Surface>,
    pub(crate) assembly: Option<crate::site_rules::Assembly>,
    pub(crate) workers: Option<std::sync::Arc<dyn crate::workers::Workers>>,
    pub(crate) serial_neighbors: bool,
    // The first known rate table in an inputless serial continuation.
    pub(crate) archive_step: Option<u64>,
    // Only this exact text can identify its own reconstructed rate table.
    pub(crate) archive_text: Option<u64>,
    pub(crate) archive_anchors: BTreeMap<(u64, usize), f64>,
    // Output only. Deliberately excluded from the restart fingerprint.
    pub(crate) system_info: bool,
    pub(crate) force_assoc: bool,
    pub(crate) force_dissoc: bool,
    pub(crate) cluster_overlap: bool,
    pub(crate) point_limits: (f64, f64),
    pub(crate) fingerprint: u64,
    pub(crate) serial_add: Option<SerialAdd>,
    pub(crate) independent_fibers: bool,
    pub(crate) before_add: Option<Box<Model>>,
    pub(crate) before_rates: Option<Box<PreviousRates>>,
}

#[derive(Debug)]
pub(crate) struct PreviousRates {
    // Keep the source rows so an append can also compile the rates that
    // generated a pending encounter, including macro-rate conversions.
    rows: Vec<Reaction>,
    pub history_only: bool,
    pub fingerprint: u64,
    pub rules: crate::reaction::PairRules,
    pub previous: Option<Box<PreviousRates>>,
}

impl PreviousRates {
    pub fn iter(&self) -> impl Iterator<Item = &Self> {
        std::iter::successors(Some(self), |r| r.previous.as_deref())
    }

    fn adjust_fingerprints(&mut self, mask: u64) {
        let mut entry = Some(self);
        while let Some(rates) = entry {
            rates.fingerprint ^= mask;
            entry = rates.previous.as_deref_mut();
        }
    }
}

#[derive(Default, Debug, Clone)]
pub(crate) struct Reaction {
    pub line: usize,
    pub expression: String,
    pub fields: Fields,
}

/// Structural representation. Parsing this alone does not validate execution support.
#[derive(Default, Debug)]
pub struct Document {
    parameters: Fields,
    boundaries: Fields,
    molecules: Vec<(String, String)>,
    molecule_block: bool,
    mol_files: BTreeMap<String, std::path::PathBuf>,
    reactions: Vec<Reaction>,
}
fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines().enumerate().filter_map(|(i, line)| {
        let line = line.split('#').next()?.trim();
        (!line.is_empty()).then_some((i + 1, line))
    })
}
fn assignment(line: &str) -> Result<(String, String)> {
    let (key, value) = line.split_once('=').ok_or("expected key = value")?;
    if key.trim().is_empty() || value.trim().is_empty() {
        return Err("empty key or value".into());
    }
    Ok((key.trim().to_ascii_lowercase(), value.trim().into()))
}
fn put(map: &mut Fields, key: String, value: String) -> Result<()> {
    if map.contains_key(&key) {
        return Err(format!("duplicate field {key}"));
    }
    map.insert(key, value);
    Ok(())
}
fn name_ok(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
#[derive(Clone, Copy, PartialEq)]
enum Syntax {
    Standard,
    Addition,
    Legacy,
}
impl Document {
    /// Parse standard blocks and optional molFiles, retaining reaction options.
    pub fn parse(text: &str) -> Result<Self> {
        Self::parse_blocks(text, Syntax::Standard)
    }
    // A reversible free change has one independent reverse rate. It does
    // not occupy a binding product slot. Build the two state lookups from
    // this declaration, without assuming forward and reverse indices match.
    fn expand_free_changes(&mut self, optimized: bool) -> Result<()> {
        if !optimized {
            return Ok(());
        }
        let mut expanded = Vec::with_capacity(self.reactions.len());
        for mut row in std::mem::take(&mut self.reactions) {
            if !row.expression.contains(['+', '!', '.']) {
                if let Some((from, to)) = row.expression.split_once("<->") {
                    if from.contains('~') && to.contains('~') {
                        let back = row.fields.remove("offratekb").ok_or_else(|| {
                            format!(
                                "reaction line {}: missing offRatekb for reversible change",
                                row.line
                            )
                        })?;
                        let mut reverse = Reaction {
                            line: row.line,
                            expression: format!("{to}->{from}"),
                            fields: Fields::from([("rate".into(), back)]),
                        };
                        if let Some(obs) = row.fields.get("observelabel") {
                            reverse.fields.insert("observelabel".into(), obs.clone());
                        }
                        row.expression = format!("{from}->{to}");
                        expanded.push(row);
                        expanded.push(reverse);
                        continue;
                    }
                }
            }
            expanded.push(row);
        }
        self.reactions = expanded;
        Ok(())
    }

    /// Parse the structure of an add file without requiring a population.
    /// Use Model::load_with_add to check the declarations against a base.
    pub fn parse_add(text: &str) -> Result<Self> {
        let doc = Self::parse_blocks(text, Syntax::Addition)?;
        if doc.molecules.is_empty() && doc.parameters.is_empty() && doc.reactions.is_empty() {
            return Err("empty restart schedule".into());
        }
        remaining(&doc.boundaries)?;
        Ok(doc)
    }
    /// Read one uncounted historical molecule name and its intrinsic rates.
    /// The returned name needs an explicit count before simulation.
    pub fn parse_legacy(text: &str) -> Result<(String, Self)> {
        let mut doc = Self::parse_blocks(text, Syntax::Legacy)?;
        if doc.molecules.len() != 1 || doc.reactions.is_empty() {
            return Err("expected one uncounted molecule and reversible reactions".into());
        }
        for row in &mut doc.reactions {
            if !row.expression.contains("<->") {
                return Err(format!(
                    "line {}: expected a reversible assembly rule",
                    row.line
                ));
            }
            for (old, new) in [("onrate", "onrate3dka"), ("offrate", "offratekb")] {
                let value = take(&mut row.fields, old)?;
                put(&mut row.fields, new.into(), value)?;
            }
            if row.fields.contains_key("onrate3dmacro") || row.fields.contains_key("offratemacro") {
                return Err("cannot mix legacy intrinsic rates and macro rates".into());
            }
        }
        Ok((doc.molecules[0].0.clone(), doc))
    }
    fn parse_blocks(text: &str, syntax: Syntax) -> Result<Self> {
        let mut doc = Self::default();
        let mut block = String::new();
        let mut seen = Vec::new();
        for (i, line) in lines(text) {
            let compact = line.split_whitespace().collect::<String>();
            let lower = compact.to_ascii_lowercase();
            if block.is_empty() {
                let Some(tag) = lower.strip_prefix("start") else {
                    return Err(format!("line {i}: expected start of block"));
                };
                if !matches!(
                    tag,
                    "parameters" | "boundaries" | "molecules" | "molfiles" | "reactions"
                ) || (tag != "molfiles" && seen.contains(&tag.to_owned()))
                {
                    return Err(format!("line {i}: unknown or repeated block {tag}"));
                }
                block = tag.into();
                seen.push(block.clone());
                continue;
            }
            if lower == format!("end{block}") {
                block.clear();
                continue;
            }
            let parse_line = || -> Result<()> {
                match block.as_str() {
                    "molfiles" => doc.map_file(line)?,
                    "molecules" => {
                        let (name, count) = if syntax == Syntax::Legacy {
                            if !name_ok(line) {
                                return Err("expected a bare molecule name".into());
                            }
                            (line, "")
                        } else {
                            compact.split_once(':').ok_or("expected Name:count")?
                        };
                        if !name_ok(name)
                            || (count.is_empty() && syntax != Syntax::Legacy)
                            || doc.molecules.iter().any(|(n, _)| n == name)
                        {
                            return Err(format!("invalid or duplicate molecule {name}"));
                        }
                        doc.molecules.push((name.into(), count.into()));
                    }
                    "reactions" if compact.contains("->") || compact.contains("=>") => {
                        doc.reactions.push(Reaction {
                            line: i,
                            expression: compact,
                            ..Default::default()
                        });
                    }
                    _ => {
                        let (k, v) = assignment(line)?;
                        let map = match block.as_str() {
                            "parameters" => &mut doc.parameters,
                            "boundaries" => &mut doc.boundaries,
                            _ => {
                                &mut doc
                                    .reactions
                                    .last_mut()
                                    .ok_or("option before first reaction")?
                                    .fields
                            }
                        };
                        put(map, k, v)?;
                    }
                }
                Ok(())
            };
            parse_line().map_err(|e| format!("line {i}: {e}"))?;
        }
        if !block.is_empty() {
            return Err(format!("missing end {block}"));
        }
        if syntax != Syntax::Addition && doc.molecules.is_empty() {
            return Err("missing molecules".into());
        }
        doc.molecule_block = seen.iter().any(|block| block == "molecules");
        Ok(doc)
    }
    /// Number of distinct molecule declarations.
    pub fn molecule_count(&self) -> usize {
        self.molecules.len()
    }
    /// Number of reaction declarations before reversible expansion.
    pub fn reaction_count(&self) -> usize {
        self.reactions.len()
    }
}
pub(crate) fn finite(s: &str) -> Result<f64> {
    s.trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("expected finite number, got {s}"))
}
pub(crate) fn nonnegative(s: &str) -> Result<f64> {
    let n = finite(s)?;
    if n < 0.0 {
        return Err(format!("negative value {s}"));
    }
    Ok(n)
}
fn integer(s: &str) -> Result<u64> {
    steps::unsigned(s).ok_or_else(|| format!("invalid integer {s}"))
}
pub(crate) fn output_flag(name: &str, s: &str) -> Result<bool> {
    match s.to_ascii_lowercase().as_str() {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(format!("invalid {name} boolean")),
    }
}
fn interval(s: &str) -> Result<u64> {
    let n = integer(s)?;
    if n == 0 {
        return Err("iteration count and intervals must be positive".into());
    }
    Ok(n)
}
/// Only checkpoint and transition periods interpret -1 as automatic.
/// Zero denotes no periodic writes. Each output defines its own endpoints.
#[derive(Clone, Copy)]
struct Periods {
    optimized: bool,
    n: u64,
}
impl Periods {
    fn parse(self, s: &str, automatic: bool) -> Result<u64> {
        if !self.optimized {
            if automatic && s == "-1" {
                return Ok((self.n / 10).max(1));
            }
            return interval(s);
        }
        let s = s.trim();
        if let Some(digits) = s.strip_prefix('-') {
            if digits.starts_with(['-', '+']) {
                return Err(format!("invalid interval {s}"));
            }
            let magnitude = integer(digits)?;
            if magnitude > i64::MIN.unsigned_abs() {
                return Err(format!("invalid interval {s}"));
            }
            return Ok(if automatic && magnitude == 1 {
                self.n / 10
            } else {
                0
            });
        }
        integer(s)
    }

    fn optional(self, s: &str) -> Result<Option<u64>> {
        if s == "-1" {
            return Ok(None);
        }
        let n = self.parse(s, false)?;
        Ok((n > 0).then_some(n))
    }
}

// The C++ parser reads these declarations for its input summary. Species
// and type counts are recomputed from the parsed model. Global mass does
// not determine per-template diffusion or mass.
fn model_declarations(p: &mut Fields) -> Result<()> {
    p.remove("name");
    if let Some(mass) = p.remove("mass") {
        finite(&mass)?;
    }
    for key in ["nummoltypes", "numtotalspecies", "numtotalcomplex"] {
        if let Some(value) = p.remove(key) {
            let count = integer(&value)?;
            if key == "numtotalcomplex" && count != 0 {
                editor::warning(format!("warning: computing numTotalComplex from molecule copies without adding the declared {count}"));
            }
        }
    }
    Ok(())
}

// Serial parse_input_array accepts both delimiters. Require complete,
// matched pairs and whole numeric tokens before interpreting the field.
fn components<T, const N: usize>(s: &str, parse: impl Fn(&str) -> Result<T>) -> Result<[T; N]> {
    let s = s.trim();
    let raw = s
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .or_else(|| s.strip_prefix('(').and_then(|s| s.strip_suffix(')')))
        .ok_or_else(|| format!("expected matching array delimiters, got {s}"))?;
    raw.split(',')
        .take(N + 1)
        .map(|v| parse(v.trim()))
        .collect::<Result<Vec<_>>>()?
        .try_into()
        .map_err(|_| format!("expected {N} array components"))
}

fn array_value(s: &str) -> Result<f64> {
    if s.eq_ignore_ascii_case("pi") || s.eq_ignore_ascii_case("m_pi") {
        Ok(std::f64::consts::PI)
    } else {
        finite(s)
    }
}

pub(crate) fn normal(s: &str) -> Result<Vec3> {
    components(s, array_value)
}

pub(crate) fn association_angles(s: &str) -> Result<[Option<f64>; 5]> {
    components(s, |v| {
        if v.eq_ignore_ascii_case("nan") {
            Ok(None)
        } else if v.eq_ignore_ascii_case("-m_pi") {
            // Retain the negative angle literal accepted by earlier Rust inputs.
            Ok(Some(-std::f64::consts::PI))
        } else {
            array_value(v).map(Some)
        }
    })
}

fn array(s: &str) -> Result<Vec3> {
    components(s, |v| {
        let n = array_value(v)?;
        if n < 0. {
            return Err(format!("negative value {v}"));
        }
        Ok(n)
    })
}
pub(crate) fn take(m: &mut Fields, key: &str) -> Result<String> {
    m.remove(key).ok_or_else(|| format!("missing {key}"))
}
pub(crate) fn remaining(m: &Fields) -> Result<()> {
    if !m.is_empty() {
        return Err(format!(
            "unsupported fields: {}",
            m.keys().cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    Ok(())
}
fn require_disabled(map: &mut Fields, keys: &[&str]) -> Result<()> {
    for k in keys {
        if let Some(v) = map.remove(*k) {
            if !matches!(v.to_ascii_lowercase().as_str(), "false" | "0") {
                return Err(format!("unsupported {k}={v}"));
            }
        }
    }
    Ok(())
}
impl Template {
    fn valid_track_point(&self) -> bool {
        self.copies > 0
            && !self.implicit
            && !self.planar
            && (!self.fiber || self.d == [self.d[0], 0., 0.])
    }

    pub(crate) fn serial_transition_size(&self) -> u64 {
        self.transitions
            .map_or(self.disabled_transition_size, |n| n as u64)
    }

    fn parse(
        name: String,
        counts: &str,
        text: &str,
        assembly: bool,
        allow_implicit: bool,
        numerics: crate::numerics::Numerics,
        boundary: Option<&mut crate::compartment::Boundary>,
    ) -> Result<Self> {
        let mut fields = Fields::new();
        let mut sites: Vec<Site> = Vec::new();
        let mut com = false;
        let mut coordinates_done = false;
        let mut has_bonds = false;
        let mut bonds = vec![];
        let mut rows = lines(text);
        while let Some((i, line)) = rows.next() {
            if line.contains('=') {
                coordinates_done |= com;
                let (k, v) = assignment(line)?;
                match k.as_str() {
                    "bonds" => {
                        if has_bonds {
                            return Err(format!("line {i}: repeated bonds"));
                        }
                        has_bonds = true;
                        for _ in 0..integer(&v)? {
                            let (j, row) = rows.next().ok_or("missing bond")?;
                            let invalid = || format!("line {j}: invalid bond {row}");
                            let endpoint = |label: &str| -> Result<usize> {
                                if label.eq_ignore_ascii_case("com") {
                                    Ok(0)
                                } else {
                                    sites
                                        .iter()
                                        .position(|s| s.name == label)
                                        .map(|i| i + 1)
                                        .ok_or_else(invalid)
                                }
                            };
                            let pair: Vec<_> = row.split_whitespace().collect();
                            let [a, b] = pair.as_slice() else {
                                return Err(invalid());
                            };
                            let link = [endpoint(a)?, endpoint(b)?];
                            if link[0] == link[1] {
                                return Err(invalid());
                            }
                            bonds.push(link);
                        }
                    }
                    "state" => {
                        let mut parts = v.split('~').map(str::trim);
                        let id = parts.next().unwrap();
                        let site = sites
                            .iter_mut()
                            .find(|s| s.name == id)
                            .ok_or_else(|| format!("line {i}: unknown site {id}"))?;
                        if !site.states.is_empty() {
                            return Err(format!("line {i}: duplicate state declaration"));
                        }
                        for state in parts {
                            if !name_ok(state) || site.states.iter().any(|s| s == state) {
                                return Err(format!("line {i}: invalid state {state}"));
                            }
                            site.states.push(state.to_owned());
                        }
                        if site.states.is_empty() {
                            return Err(format!("line {i}: missing states"));
                        }
                    }
                    _ => put(&mut fields, k, v)?,
                }
            } else {
                let tokens: Vec<_> = line.split_whitespace().collect();
                let [id, x, y, z] = tokens.as_slice() else {
                    return Err(format!("line {i}: expected name x y z"));
                };
                // The serial reader stops taking coordinates at a keyword.
                // A later site would silently change the restart layout (#169).
                if coordinates_done {
                    return Err(format!(
                        "line {i}: put {id} in the COM block before other fields"
                    ));
                }
                let offset = [finite(x)?, finite(y)?, finite(z)?];
                if id.eq_ignore_ascii_case("com") {
                    if com || offset != [0.; 3] {
                        return Err(format!("line {i}: expected one COM at origin"));
                    }
                    com = true;
                } else {
                    if !com || !name_ok(id) || sites.iter().any(|s| s.name == *id) {
                        return Err(format!("line {i}: invalid or duplicate site {id}"));
                    }
                    sites.push(Site {
                        name: id.to_string(),
                        offset,
                        states: vec![],
                    });
                }
            }
        }
        if com && sites.is_empty() {
            return Err(format!("center-only template {name} has no sites. The structure can be inspected, but simulation requires a named site"));
        }
        if !com || take(&mut fields, "name")? != name {
            return Err(format!("expected Name={name}, COM and sites"));
        }
        if let Some(wall) = boundary {
            wall.read_side(&mut fields)?;
        }
        let d = array(&take(&mut fields, "d")?)?;
        let dr = array(&take(&mut fields, "dr")?)?;
        // A centered template also participates in post-join center checks.
        let check_overlap = (assembly
            || (sites.len() == 1 && numerics.same_point(sites[0].offset, [0.; 3])))
            && output_flag(
                "checkOverlap",
                fields.remove("checkoverlap").as_deref().unwrap_or("false"),
            )?;
        let implicit = allow_implicit
            && fields
                .get("isimplicitlipid")
                .is_some_and(|v| v.eq_ignore_ascii_case("true") || v == "1");
        if implicit {
            fields.remove("isimplicitlipid");
        }
        // The original template reads matrix size separately from the recording
        // flag. Keep even a disabled width for serial restart round trips.
        let disabled_transition_size = interval(
            fields
                .remove("transitionmatrixsize")
                .as_deref()
                .unwrap_or("500"),
        )?;
        let transitions = if output_flag(
            "countTransition",
            fields
                .remove("counttransition")
                .as_deref()
                .unwrap_or("false"),
        )? {
            if disabled_transition_size > 1024 {
                return Err("transition matrix size exceeds 1024".into());
            }
            Some(disabled_transition_size as usize)
        } else {
            None
        };
        let fiber = output_flag(
            "isPromoter",
            fields.remove("ispromoter").as_deref().unwrap_or("false"),
        )?;
        require_disabled(
            &mut fields,
            &[
                "isimplicitlipid",
                "checkoverlap",
                "insidecompartment",
                "outsidecompartment",
            ],
        )?;
        let planar = match fields
            .remove("islipid")
            .map(|s| s.to_ascii_lowercase())
            .as_deref()
        {
            None | Some("false" | "0") => false,
            Some("true" | "1") => true,
            Some(other) => return Err(format!("invalid islipid={other}")),
        };
        if planar
            && (d != [d[0], d[0], 0.]
                || d[0] <= 0.
                || dr != [0.; 3]
                || sites.len() != 1
                || sites[0].offset != [0., 0., sites[0].offset[2]]
                || sites[0].offset[2] < 0.)
        {
            return Err(
                "expected a planar point with isotropic xy diffusion and no rotation".into(),
            );
        }
        let radius = sites
            .iter()
            .map(|s| s.offset[0].hypot(s.offset[1]).hypot(s.offset[2]))
            .fold(0.0001, f64::max);
        let mass = fields
            .remove("mass")
            .map(|v| nonnegative(&v))
            .transpose()?
            .unwrap_or(radius);
        if !mass.is_finite() {
            return Err("non-finite mass".into());
        }
        remaining(&fields)?;
        // Count groups are compact even for very large populations.
        let mut groups = vec![];
        let mut copies = 0usize;
        let mut rest = counts;
        while !rest.is_empty() {
            let mut states = vec![0; sites.len()];
            let raw = if let Some((n, suffix)) = rest.split_once('(') {
                let (assignments, tail) = suffix
                    .split_once(')')
                    .ok_or("missing ) in initial states")?;
                let mut seen = vec![false; sites.len()];
                for part in assignments.split(',') {
                    let (id, value) = part.split_once('~').ok_or("expected site~state")?;
                    let i = sites
                        .iter()
                        .position(|s| s.name == id)
                        .ok_or_else(|| format!("unknown initial site {id}"))?;
                    if seen[i] {
                        return Err(format!("repeated initial site {id}"));
                    }
                    seen[i] = true;
                    let labels = &sites[i].states;
                    states[i] = labels
                        .iter()
                        .position(|s| s == value)
                        // parse_number_bngl folds a single initial state
                        // character to uppercase. Keep exact Rust labels first.
                        .or_else(|| {
                            if value.len() == 1 && value.as_bytes()[0].is_ascii_lowercase() {
                                let upper = value.to_ascii_uppercase();
                                labels.iter().position(|s| s == &upper)
                            } else {
                                None
                            }
                        })
                        .ok_or_else(|| format!("invalid initial state {part}"))?;
                }
                rest = match tail.strip_prefix(',') {
                    Some("") => return Err("missing count after group separator".into()),
                    Some(next) => next,
                    None => tail,
                };
                n
            } else {
                std::mem::take(&mut rest)
            };
            let count = usize::try_from(integer(raw)?).map_err(|_| "copy count overflow")?;
            copies = copies.checked_add(count).ok_or("copy count overflow")?;
            groups.push((count, states));
        }
        Ok(Self {
            name,
            copies,
            groups,
            bonds,
            mass,
            d,
            dr,
            check_overlap,
            planar,
            fiber,
            implicit,
            transitions,
            disabled_transition_size,
            numerics,
            sites,
        })
    }
}
// Both spellings are recognized by the serial reaction parser.
fn population_body(expression: &str) -> Option<(bool, &str)> {
    let (left, right) = expression.split_once("->")?;
    let null = |s: &str| s == "0" || s.eq_ignore_ascii_case("NULL");
    match (null(left), null(right)) {
        (true, false) => Some((true, right)),
        (false, true) => Some((false, left)),
        _ => None,
    }
}

// Resolve each site by name. The serial records always store them in
// template order, independent of their order in the reaction text.
fn population_sites(body: &str, templates: &[Template], kind: usize) -> Result<Vec<Option<usize>>> {
    let t = &templates[kind];
    let sites = body
        .strip_prefix(&t.name)
        .and_then(|s| s.strip_prefix('('))
        .and_then(|s| s.strip_suffix(')'))
        .ok_or("expected a whole free molecule")?;
    let mut states = vec![None; t.sites.len()];
    let mut seen = vec![false; t.sites.len()];
    for site in sites.split(',') {
        let pat = crate::reaction::Pattern::parse(&format!("{}({site})", t.name), templates)?;
        if std::mem::replace(&mut seen[pat.site], true) {
            return Err("repeated population site".into());
        }
        states[pat.site] = pat.state;
    }
    if !seen.iter().all(|&v| v) {
        return Err("list each free site once in a body population rule".into());
    }
    Ok(states)
}

// Keep the order inside both lists. It controls product columns and
// the order of draws when the simulation has two independent sources.
fn split_population(rows: Vec<Reaction>) -> (Vec<Reaction>, Vec<Reaction>) {
    rows.into_iter()
        .partition(|r| population_body(&r.expression).is_some())
}

fn body_population(
    mut changes: Vec<Reaction>,
    templates: &[Template],
    kind: usize,
    dt: f64,
    volume: f64,
    require_both: bool,
) -> Result<Rules> {
    let t = &templates[kind];
    let point = format!("{}({})", t.name, t.sites[0].name);
    let mut create = false;
    let mut remove = false;
    for row in &mut changes {
        let bad = "expected creation and removal of a free rigid body";
        if row.fields.len() != 1 + usize::from(row.fields.contains_key("observelabel")) {
            return Err(bad.into());
        }
        let (birth, pattern) = population_body(&row.expression).ok_or(bad)?;
        if population_sites(pattern, templates, kind)?
            .iter()
            .any(Option::is_some)
        {
            return Err(bad.into());
        }
        if birth && !create {
            create = true;
            row.expression = format!("NULL->{point}");
        } else if !birth && !remove {
            remove = true;
            row.expression = format!("{point}->NULL");
        } else {
            return Err(bad.into());
        }
    }
    if require_both && !(create && remove) {
        return Err("expected free body source and removal".into());
    }
    let mut rules = Rules::compile(changes, templates, dt, volume)?;
    // Two-site bodies, even without state labels, release before birth
    // and rejoin the monomer list in release order (#107, #108).
    // Preserve the placement stream of older wide and surface runs.
    if templates.len() == 1 && t.sites.len() == 2 {
        if create {
            rules.body_births.insert(kind, vec![0; 2]);
        }
        if remove {
            rules.body_sinks.insert(kind, vec![None; 2]);
        }
    }
    Ok(rules)
}

impl Model {
    /// Resolve .mol files next to the .inp file and reject unsupported features.
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let text = read(path)?;
        let doc = Document::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::compile(path, text, doc)
    }

    /// Select the NERDSS 1.4 input and simulation conventions. Continue a
    /// native checkpoint with the same mode that originally produced it.
    pub fn load_optimized(path: impl AsRef<Path>) -> Result<Self> {
        let opts = InputOptions {
            optimized: true,
            ..Default::default()
        };
        Self::load_inputs(path.as_ref(), &[] as &[&Path], false, &opts)
    }

    /// Supply one missing template by path. A sibling file always takes
    /// precedence, so an attempt to replace an existing file is an error.
    /// The file content participates in the same fingerprint as ordinary lookup.
    pub fn load_with_template(
        path: impl AsRef<Path>,
        name: &str,
        file: impl AsRef<Path>,
    ) -> Result<Self> {
        Self::load_mapped(path.as_ref(), name, file.as_ref(), &InputOptions::default())
    }

    pub(crate) fn load_mapped(
        path: &Path,
        name: &str,
        file: &Path,
        options: &InputOptions,
    ) -> Result<Self> {
        let text = read(path)?;
        let doc = Document::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        if !doc.molecules.iter().any(|(n, _)| n == name) {
            return Err(format!("unknown template {name}"));
        }
        if doc.mol_files.contains_key(name) {
            return Err(format!("template {name} already mapped in molFiles"));
        }
        let sibling = path.with_file_name(format!("{name}.mol"));
        if sibling
            .try_exists()
            .map_err(|e| format!("{}: {e}", sibling.display()))?
        {
            return Err(format!("template {} already exists", sibling.display()));
        }
        Self::compile_resolved(path, text, doc, options, Some((name, file)))
    }

    /// Read all declared templates from one explicit directory, without
    /// falling back to siblings. Restart identity depends on the contents.
    pub fn load_with_template_dir(
        path: impl AsRef<Path>,
        directory: impl AsRef<Path>,
    ) -> Result<Self> {
        let path = path.as_ref();
        let options = InputOptions {
            templates: MolSearch::new(directory.as_ref(), false)?,
            ..Default::default()
        };
        let text = read(path)?;
        let doc = Document::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::compile_resolved(path, text, doc, &options, None)
    }

    /// Load an uncounted historical assembly input with explicit population.
    /// The original file and the chosen count both participate in restart identity.
    pub fn load_legacy(path: impl AsRef<Path>, name: &str, copies: usize) -> Result<Self> {
        Self::load_historical(path.as_ref(), name, copies, &InputOptions::default())
    }

    pub(crate) fn load_historical(
        path: &Path,
        name: &str,
        copies: usize,
        options: &InputOptions,
    ) -> Result<Self> {
        let mut text = read(path)?;
        let (declared, mut doc) = Document::parse_legacy(&text)?;
        if declared != name || copies == 0 {
            return Err(format!("expected a positive copy count for {declared}"));
        }
        doc.molecules[0].1 = copies.to_string();
        text.push_str(&format!("\0legacy-copies={name}={copies}"));
        let model = Self::compile_resolved(path, text, doc, options, None)?;
        if !model.wide_sites() || model.uses_localization() || model.sphere_radius().is_some() {
            return Err("legacy rates require a bulk multisite assembly in a box".into());
        }
        Ok(model)
    }

    /// Apply a parameter-only continuation file, preserving the model identity.
    pub fn with_schedule(self, path: impl AsRef<Path>) -> Result<Self> {
        let doc = Document::parse_add(&read(path.as_ref())?)?;
        if !doc.molecules.is_empty() || !doc.reactions.is_empty() {
            return Err("expected only a restart schedule".into());
        }
        let mut model = self.apply_schedule(doc.parameters)?;
        if doc.molecule_block {
            model.align_restart();
        }
        Ok(model)
    }

    // parse_input.cpp normalizes restartWrite at the end of the molecules
    // block, not when reading a saved schedule or a parameter-only add.
    fn align_restart(&mut self) {
        if self.time_write > 0 && self.restart_write > 0 {
            self.restart_write = (self.restart_write / self.time_write).max(1) * self.time_write;
        }
    }

    // A restart schedule changes no dynamic state. Keep the original
    // fingerprint so the same checkpoint can be used with a later deadline.
    fn apply_schedule(mut self, mut fields: Fields) -> Result<Self> {
        if fields.is_empty() {
            return Err("empty restart schedule".into());
        }
        if let Some(value) = fields.remove("nitr") {
            self.n = interval(&value)?;
        }
        model_declarations(&mut fields)?;
        if let Some(flag) = fields.remove("legacyrestartformat") {
            self.exchange = crate::archive::Format::selected(Some(&flag), self.optimized)?;
        }
        let periods = Periods {
            optimized: self.optimized,
            n: self.n,
        };
        for (key, value) in fields {
            match key.as_str() {
                "timewrite" => self.time_write = periods.parse(&value, false)?,
                "trajwrite" => self.traj_write = periods.parse(&value, false)?,
                "restartwrite" => self.restart_write = periods.parse(&value, false)?,
                "checkpoint" => self.checkpoint = Some(periods.parse(&value, true)?),
                "pdbwrite" => self.pdb_write = periods.optional(&value)?,
                "bondedcomplexwrite" => self.bonded_write = periods.optional(&value)?,
                "rngwrite" => self.rng_write = output_flag("RNGwrite", &value)?,
                "assocdissocwrite" => self.bond_log = output_flag("assocDissocWrite", &value)?,
                "histogrammolstates" => {
                    self.histogram_mol_states = output_flag("histogramMolStates", &value)?
                }
                "transitionwrite"
                    if self.optimized || self.transition_write.is_some() || value == "-1" =>
                {
                    self.transition_write = Some(periods.parse(&value, true)?)
                }
                _ => return Err(format!("unsupported restart parameter {key}")),
            }
        }
        if !(self.dt * self.n as f64).is_finite() {
            return Err("invalid restart duration".into());
        }
        Ok(self)
    }

    // A direction must have stayed active through every rate file since
    // the writer. A save between two edits must not affect survival.
    // A new template block starts after its reconstructed history tables.
    pub(crate) fn retained_channel(
        &self,
        writer: Option<u64>,
        a: (usize, usize),
        b: (usize, usize),
    ) -> bool {
        let enabled = |r: &crate::reaction::PairRules| r.history_channel(a, b).is_some();
        self.rules.pair.as_ref().is_some_and(enabled)
            && (writer == Some(self.fingerprint)
                || self
                    .before_rates
                    .as_deref()
                    .into_iter()
                    .flat_map(PreviousRates::iter)
                    .take_while(|r| !r.history_only && Some(r.fingerprint) != writer)
                    .all(|r| enabled(&r.rules)))
    }

    // Add files and rate files start a new set of line numbers. Give the
    // existing action one position in the combined declaration list, even
    // when an added partner also refers to it. Historical uncoupled edits
    // keep their pair-first layout.
    fn updated_pairs(
        &self,
        rows: &[Reaction],
        templates: &[Template],
    ) -> Result<crate::reaction::PairRules> {
        // Rate files supply their own line numbers. Restore declaration
        // positions before splitting the lists so a free change can still
        // precede a contact or bond sharing its observation label.
        let (pairs, changes) = Self::ordered_rows(rows)
            .into_iter()
            .partition(Reaction::is_pair);
        let volume = self.radius.map_or_else(
            || self.size.iter().product(),
            |r| 4. * std::f64::consts::PI * r.powi(3) / 3.,
        );
        crate::reaction::PairRules::compile(
            pairs,
            changes,
            templates,
            self.dt,
            volume,
            self.optimized,
        )
    }

    fn editable_points(&self, rows: &[Reaction]) -> bool {
        self.rules.pair.as_ref().is_some_and(|pair| {
            // A reversible contact switch compiles to one or two channels.
            // These rules can be edited on the native continuation path.
            pair.contact_switches()
                || !pair.free_changes.is_empty()
                || pair.entries.iter().any(|r| r.coupling.is_some())
                || (self.supports_serial_pairs()
                    && (rows.len() == pair.entries.len() || pair.population.active()))
        })
    }

    fn replace_rates(
        &self,
        rows: &mut [Reaction],
        changes: Vec<Reaction>,
        independent: bool,
    ) -> Result<()> {
        let mut seen = std::collections::BTreeSet::new();
        for mut change in changes {
            let mut matching = rows
                .iter_mut()
                .filter(|r| r.expression == change.expression);
            let row = matching.next().ok_or_else(|| {
                format!(
                    "line {}: expected the original reaction expression",
                    change.line
                )
            })?;
            if !row.expression.contains("<->") && matching.next().is_some() {
                return Err(format!("line {}: ambiguous rate update", change.line));
            }
            if !seen.insert(change.expression) {
                return Err(format!("line {}: duplicate rate update", change.line));
            }
            if !row.expression.contains("<->") {
                // The explicit plane conversion is a one-way encounter.
                // Keep its geometry, terminal state and observation label.
                if self.state_plane() && row.is_pair() {
                    if change.fields.len() != 1 || !change.fields.contains_key("onrate3dka") {
                        return Err(format!(
                            "line {}: supply only onRate3Dka for a plane state change",
                            change.line
                        ));
                    }
                    row.fields.extend(change.fields);
                    continue;
                }
                // Each explicit contact arrow has its own rate and counter.
                // Recompile using the original geometry, labels and order.
                if row.is_pair()
                    && self
                        .rules
                        .pair
                        .as_ref()
                        .is_some_and(|pair| pair.contact_switches())
                {
                    let on = ["onrate3dka", "onrate3dmacro"];
                    if change.fields.len() != 1
                        || !on.iter().any(|key| change.fields.contains_key(*key))
                    {
                        return Err(format!(
                            "line {}: supply one on-rate for a one-way contact change",
                            change.line
                        ));
                    }
                    for key in on {
                        row.fields.remove(key);
                    }
                    row.fields.extend(change.fields);
                    continue;
                }
                // Parent-dependent creation has a '+' only on the right.
                // A one-way contact has two participants on both sides.
                // Preserve the creation radius, labels and any rigid kcat.
                if !independent || row.is_pair() || change.fields.len() != 1 {
                    return Err(format!(
                        "line {}: expected one rate for an existing state or population rule",
                        change.line
                    ));
                }
                let value = change.fields.get("rate").ok_or_else(|| {
                    format!(
                        "line {}: supply the rate field for this reaction",
                        change.line
                    )
                })?;
                row.fields.remove("onrate3dka");
                row.fields.insert("rate".into(), value.clone());
                continue;
            }
            // The catalytic branch and the uncoupled release contribute
            // separately to the total. Recompile both from the declaration,
            // never from a previously summed release rate.
            if let Some(kcat) = change.fields.remove("kcat") {
                if !row.fields.contains_key("kcat") || !row.fields.contains_key("coupledrxnlabel") {
                    return Err(format!(
                        "line {}: kcat requires an existing release coupling",
                        change.line
                    ));
                }
                row.fields.insert("kcat".into(), kcat);
                if change.fields.is_empty() {
                    continue;
                }
            }
            let intrinsic = ["onrate3dka", "offratekb"];
            let macroscopic = ["onrate3dmacro", "offratemacro"];
            if change.fields.len() != 2
                || ![intrinsic, macroscopic]
                    .iter()
                    .any(|keys| keys.iter().all(|key| change.fields.contains_key(*key)))
            {
                return Err(format!(
                    "line {}: supply an intrinsic or macroscopic on/off rate pair",
                    change.line
                ));
            }
            // Recompile from the complete declaration to keep the geometry.
            for field in intrinsic.into_iter().chain(macroscopic) {
                row.fields.remove(field);
            }
            row.fields.extend(change.fields);
            row.line = change.line;
        }
        Ok(())
    }

    // Select the writer before distributing a serial cut or a shard set.
    // Pending stages are returned newest first, even for rate-only edits.
    pub(crate) fn rigid_prefix(&self, fingerprint: u64) -> Result<(&Self, Vec<&Self>)> {
        let mut pending = Vec::new();
        let mut writer = self;
        while writer.fingerprint != fingerprint {
            pending.push(writer);
            writer = writer
                .before_add
                .as_deref()
                .ok_or("incompatible rigid checkpoint prefix")?;
        }
        Ok((writer, pending))
    }

    // A contact can survive several edits and additions. A template batch
    // can also extend the conditions of an existing binding product.
    pub(crate) fn extends_body_rates(&self) -> bool {
        self.before_add.as_deref().is_some_and(|parent| {
            self.assembly
                .as_ref()
                .zip(parent.assembly.as_ref())
                .is_some_and(|(current, prior)| current.extends_rates(prior))
        })
    }

    pub(crate) fn body_rate_sources(&self) -> impl Iterator<Item = &Self> {
        std::iter::successors(Some(self), |m| m.before_add.as_deref()).filter_map(|m| {
            m.before_add.as_deref().filter(|p| {
                m.editable_assembly()
                    && (p.templates.len() == m.templates.len() || m.extends_body_rates())
            })
        })
    }

    fn change_body_rates(self, rows: &mut [Reaction], extra: Document, raw: &str) -> Result<Self> {
        self.replace_rates(rows, extra.reactions, self.editable_bulk_assembly())?;
        let mut compartment = None;
        let (rules, assembly, implicit) = if self.implicit.is_some() {
            let surface = crate::implicit::Surface::compile(
                &self.templates,
                rows.to_vec(),
                self.dt,
                self.size,
                self.radius.is_some(),
                self.optimized,
            )?;
            (Rules::default(), None, Some(surface))
        } else if self.rod_assembly() || self.explicit_plane() {
            let compiled = crate::site_rules::Assembly::localization(
                Self::ordered_rows(rows),
                &self.templates,
                self.dt,
                self.size,
                self.radius.is_some(),
            )?;
            (Rules::default(), Some(compiled), None)
        } else {
            let mut products = Self::ordered_rows(rows);
            if let Some(c) = &self.compartment {
                compartment = Some(c.recompile(&mut products, &self.templates, self.dt)?);
            }
            let (rules, assembly) = self.updated_bulk_bodies(products)?;
            (rules, Some(assembly), None)
        };
        let mut bytes = b"nerdss-body-rates-v1".to_vec();
        bytes.extend_from_slice(&self.fingerprint.to_le_bytes());
        bytes.extend_from_slice(raw.as_bytes());
        let n = self.n;
        let templates = self.templates.clone();
        let mut model = Self::extended(self, n, templates, rules, assembly, checksum(&bytes));
        model.implicit = implicit;
        model.compartment = compartment;
        if extra.parameters.is_empty() {
            Ok(model)
        } else {
            model.apply_schedule(extra.parameters)
        }
    }

    // Add files and rate replacements have their own line numbers. The
    // merged declaration order is the one shared by all restart records.
    fn ordered_rows(rows: &[Reaction]) -> Vec<Reaction> {
        let mut merged = rows.to_vec();
        for (i, row) in merged.iter_mut().enumerate() {
            row.line = i + 1;
        }
        merged
    }

    fn updated_bulk_bodies(
        &self,
        mut products: Vec<Reaction>,
    ) -> Result<(Rules, crate::site_rules::Assembly)> {
        let prior = self.assembly.as_ref().unwrap();
        let volume = match self.radius {
            Some(r) => 4. * std::f64::consts::PI * r.powi(3) / 3.,
            None => self.size.iter().product(),
        };
        let mut labels = BTreeMap::new();
        let rules = if self.bulk_population()
            && self.templates.len() == 1
            && self.templates[0].sites.iter().all(|s| s.states.is_empty())
        {
            // Preserve the sampling order chosen at the original
            // compilation, including two-site ordered removals.
            let (changes, pairs) = split_population(products);
            products = pairs;
            body_population(changes, &self.templates, 0, self.dt, volume, false)?
        } else {
            Self::body_switches(
                &mut products,
                &self.templates,
                self.dt,
                volume,
                &mut labels,
                self.compartment.as_ref(),
            )?
        };
        let assembly = crate::site_rules::Assembly::compile(
            products,
            &self.templates,
            self.dt,
            (prior.separation, prior.max_move),
            labels,
            self.compartment.is_some(),
            self.optimized,
        )?;
        Ok((rules, assembly))
    }

    fn change_pair_rates(
        mut self,
        rows: &mut [Reaction],
        extra: Document,
        raw: &str,
    ) -> Result<Self> {
        if !self.editable_points(rows) {
            return Err("rate updates require supported point pairs".into());
        }
        let previous_rows = rows.to_vec();
        let pair = self.rules.pair.as_ref().unwrap();
        let independent = pair.population.active() || !pair.free_changes.is_empty();
        self.replace_rates(rows, extra.reactions, independent)?;
        let next = self.updated_pairs(rows, &self.templates)?;
        let old = self.rules.pair.replace(next).unwrap();
        self.before_rates = Some(Box::new(PreviousRates {
            rows: previous_rows,
            history_only: false,
            fingerprint: self.fingerprint,
            rules: old,
            previous: self.before_rates.take(),
        }));
        let mut bytes = b"nerdss-rates-v1".to_vec();
        bytes.extend_from_slice(&self.fingerprint.to_le_bytes());
        bytes.extend_from_slice(raw.as_bytes());
        self.fingerprint = checksum(&bytes);
        if !extra.parameters.is_empty() {
            self = self.apply_schedule(extra.parameters)?;
        }
        Ok(self)
    }

    /// Apply schedules and point-pair or rigid-body rate updates in declaration order.
    /// In a bulk rigid assembly an existing free switch, whole-body source
    /// or removal accepts a replacement `rate`, preserving its original labels.
    /// Uncoupled point pairs accept the same field for parent-dependent
    /// creation and removal, including creation from a bound parent.
    /// A release-coupled point or rigid pair accepts `kcat` on the pair
    /// and a separate `rate` on the existing free transition.
    /// Added point partners may refer to a parent's action by label.
    /// Existing bulk, planar and axial points can gain new binding products.
    /// A point batch can also declare contact conversions and new free
    /// transitions on resident states. A new free transition can also
    /// be added by itself. Apply rate replacements separately.
    /// Added soluble rigid partners can reuse a labeled parent state change.
    /// The new binding supplies its own ordinary and catalytic rates.
    /// A rigid addition may also introduce transitions on previously
    /// declared parent states. These begin on the next simulation step.
    /// Existing soluble rigid types can gain bindings, including during turnover.
    /// Compartment residents can gain same-side bonds or a matching
    /// opposite-side passage. Supply the contact distance on addition.
    /// An implicit surface batch can link rods declared in the same file.
    /// On an explicit plane, a conversion takes only onRate3Dka.
    /// A rate file only replaces the reactions it names. Native snapshots
    /// can be resumed with the same list or with further updates appended.
    pub fn load_with_additions(
        path: impl AsRef<Path>,
        additions: &[impl AsRef<Path>],
    ) -> Result<Self> {
        Self::load_inputs(path.as_ref(), additions, false, &InputOptions::default())
    }

    pub(crate) fn load_inputs(
        path: &Path,
        additions: &[impl AsRef<Path>],
        archived: bool,
        options: &InputOptions,
    ) -> Result<Self> {
        if archived {
            return Self::from_cpp_in(path, additions, options);
        }
        let text = read(path)?;
        let mut doc = Document::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        doc.expand_free_changes(options.optimized)?;
        let rows = doc.reactions.clone();
        Self::compile_resolved(path, text, doc, options, None)?
            .apply_additions(rows, additions, options)
    }

    /// Reconstruct declarations from a self-contained C++ serial restart.
    /// Import its dynamic state separately with Simulation::import_cpp or
    /// Simulation::import_cpp_with_rng. The archive also identifies this
    /// model for subsequent native restarts.
    pub fn from_cpp_restart(
        path: impl AsRef<Path>,
        additions: &[impl AsRef<Path>],
    ) -> Result<Self> {
        Self::from_cpp_in(path.as_ref(), additions, &InputOptions::default())
    }

    fn from_cpp_in(
        path: &Path,
        additions: &[impl AsRef<Path>],
        options: &InputOptions,
    ) -> Result<Self> {
        let source = crate::archive::read(path)?;
        let content = &source.text;
        let optimized = options.optimized || source.optimized;
        let mut archive = crate::legacy::model::reconstruct(content)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        source.declarations(&mut archive.input);
        let mut doc = Document::parse(&archive.input)?;
        doc.expand_free_changes(optimized)?;
        let rows = doc.reactions.clone();
        let mut model = Self::compile_with_templates(archive.input, doc, optimized, |name| {
            let raw = archive
                .templates
                .remove(name)
                .ok_or_else(|| format!("missing archived template {name}"))?;
            Ok((format!("{} template {name}", path.display()), raw))
        })?;
        if source.format != crate::archive::Format::Historical {
            model.exchange = source.format;
        }
        model.archive_step = Some(archive.step);
        model.archive_text = Some(checksum(content.as_bytes()));
        model.archive_anchors = crate::legacy::archived_anchors(&model, content, archive.step)?;
        model.apply_additions(rows, additions, options)
    }

    fn apply_additions(
        self,
        mut rows: Vec<Reaction>,
        additions: &[impl AsRef<Path>],
        options: &InputOptions,
    ) -> Result<Self> {
        let mut model = self;
        for file in additions {
            let raw = read(file.as_ref())?;
            let mut extra = Document::parse_add(&raw)?;
            extra.expand_free_changes(model.optimized)?;
            extra.resolve(file.as_ref(), &options.templates)?;
            // A new binding condition can inherit the resident product's
            // geometry. An exact expression still selects the rate editor.
            let rigid_switch = |r: &Reaction| {
                r.is_free_change()
                    && r.expression
                        .split_once("->")
                        .is_some_and(|(left, right)| left.contains('~') && right.contains('~'))
            };
            let point_addition = model.rules.pair.is_some()
                && (extra.reactions.iter().all(Reaction::is_free_change)
                    || extra
                        .reactions
                        .iter()
                        .any(|r| r.fields.contains_key("sigma")));
            let surface_addition = model.state_plane() || model.rod_assembly();
            let new_resident_rules = !extra.reactions.is_empty()
                && (point_addition || model.editable_bulk_assembly() || surface_addition)
                && extra.reactions.iter().all(|r| {
                    (if surface_addition {
                        r.is_pair()
                    } else if model.rules.pair.is_some() {
                        r.is_pair() || r.is_free_change()
                    } else {
                        r.expression.contains("<->") || rigid_switch(r)
                    }) && !rows.iter().any(|old| old.expression == r.expression)
                });
            let align = extra.molecule_block;
            model = if !extra.molecules.is_empty() || new_resident_rules {
                if model.rules.pair.is_some() {
                    Self::extend_points(model, &mut rows, extra, &raw)?
                } else if model.editable_bulk_assembly() || model.state_plane() {
                    Self::extend_bodies(model, &mut rows, extra, &raw)?
                } else {
                    Self::extend_surface(model, &mut rows, extra, &raw)?
                }
            } else if extra.reactions.is_empty() {
                model.apply_schedule(extra.parameters)?
            } else if model.editable_assembly() || model.implicit.is_some() {
                model.change_body_rates(&mut rows, extra, &raw)?
            } else {
                model.change_pair_rates(&mut rows, extra, &raw)?
            };
            if align {
                model.align_restart();
            }
        }
        Ok(model)
    }

    // Only a batch declaring templates reserves IDs. Binding additions
    // have a distinct writer but may occur arbitrarily often between births.
    pub(crate) fn point_batches(&self) -> impl Iterator<Item = std::ops::Range<usize>> + '_ {
        std::iter::successors(Some(self), |m| m.before_add.as_deref()).filter_map(|m| {
            let parent = m.before_add.as_deref()?;
            let kinds = parent.templates.len()..m.templates.len();
            (!kinds.is_empty()).then_some(kinds)
        })
    }

    pub(crate) fn point_writer_ids(&self) -> Vec<u64> {
        let mut versions = Vec::new();
        for model in std::iter::successors(Some(self), |m| m.before_add.as_deref()) {
            versions.push(model.fingerprint);
            versions.extend(
                model
                    .before_rates
                    .as_deref()
                    .into_iter()
                    .flat_map(PreviousRates::iter)
                    .filter(|r| !r.history_only)
                    .map(|r| r.fingerprint),
            );
        }
        versions.reverse();
        versions
    }

    // Point rate changes store only their earlier rule tables. Recompile
    // the writer on rank zero when a serial origin precedes later edits.
    // Reconstructed history tables never identify a saved model.
    pub(crate) fn point_writer(
        &self,
        path: &Path,
        additions: &[impl AsRef<Path>],
        saved: Option<u64>,
        stage: Option<usize>,
        archived: bool,
        options: &InputOptions,
    ) -> Result<Option<Self>> {
        let versions = self.point_writer_ids();
        let last = versions.len() - 1;
        if stage.is_some_and(|n| n > last) {
            return Err(format!("--cpp-stage must be in 0..={last}"));
        }
        let position = if let Some(writer) = saved {
            let index = versions
                .iter()
                .position(|&v| v == writer)
                .ok_or("checkpoint input mismatch")?;
            if stage.is_some_and(|n| n != index) {
                return Err("--cpp-stage disagrees with PC1 writer".into());
            }
            index
        } else {
            stage.unwrap_or(0)
        };
        if position == last {
            return Ok(None);
        }
        // Include schedule-only files until the first unconsumed edit.
        let mut count = 0;
        let mut files = 0;
        for file in additions {
            let doc = Document::parse_add(&read(file.as_ref())?)?;
            if !doc.molecules.is_empty() || !doc.reactions.is_empty() {
                if count == position {
                    break;
                }
                count += 1;
            }
            files += 1;
        }
        let mut writer = Self::load_inputs(path, &additions[..files], archived, options)?;
        if self.mpi_inclusive {
            writer = writer.with_mpi_endpoint();
        }
        if self.independent_fibers && writer.has_axial_rule() {
            writer = writer.with_independent_fibers()?;
        }
        if writer.fingerprint != versions[position] {
            return Err("point origin declaration mismatch".into());
        }
        Ok(Some(writer))
    }

    /// Apply a schedule, replace reversible point or rigid-body rates
    /// or add centered points, soluble bodies, compartment residents or transfer
    /// pairs, explicit plane catalysts or surface rods.
    /// Only a schedule by itself keeps the original model identity.
    /// Molecule templates are resolved beside the file declaring their type.
    pub fn load_with_add(path: impl AsRef<Path>, addition: impl AsRef<Path>) -> Result<Self> {
        Self::load_with_additions(path, &[addition])
    }

    // Extend a point population without changing the meaning or numbering
    // of any existing reaction, species, bond or encounter.
    fn extend_points(
        base: Self,
        rows: &mut Vec<Reaction>,
        extra: Document,
        raw: &str,
    ) -> Result<Self> {
        if !base.editable_points(rows) {
            return Err("point additions require supported point pairs".into());
        }
        let parent = base.rules.pair.as_ref().unwrap();
        if extra
            .reactions
            .iter()
            .any(|row| !row.is_pair() && (!row.is_free_change() || parent.population.active()))
        {
            return Err("expected point pairs or free changes on fixed types".into());
        }
        let has_tracks = base.templates.iter().any(|t| t.fiber);
        // A fixed point population in a box can gain its first membrane
        // partner on the lower face. Existing centers and histories stay put.
        let allow_plane =
            !has_tracks && base.sphere_radius().is_none() && !parent.population.active();
        let mut templates = base.templates.clone();
        let mut bytes = b"nerdss-add-points-v1".to_vec();
        bytes.extend_from_slice(&base.fingerprint.to_le_bytes());
        let mut identify = |s: &str| {
            bytes.extend_from_slice(&(s.len() as u64).to_le_bytes());
            bytes.extend_from_slice(s.as_bytes());
        };
        identify(raw);
        for (name, count) in extra.molecules {
            if templates.iter().any(|t| t.name == name) {
                return Err(format!("duplicate add type {name}"));
            }
            let file = extra
                .mol_files
                .get(&name)
                .ok_or_else(|| format!("missing template path for {name}"))?;
            let text = read(file)?;
            identify(&text);
            let t = Template::parse(
                name,
                &count,
                &text,
                true,
                false,
                base.templates[0].numerics,
                None,
            )
            .map_err(|e| format!("{}: {e}", file.display()))?;
            if t.copies == 0
                || (parent.population.active() && t.sites.iter().any(|s| !s.states.is_empty()))
                || (t.fiber && !has_tracks)
                || (has_tracks && !t.valid_track_point())
                || (t.planar && !allow_plane)
                || (has_tracks && (t.check_overlap || t.transitions.is_some()))
                || t.d
                    .iter()
                    .chain(&t.dr)
                    .any(|d| !(2. * base.dt * d).is_finite())
            {
                return Err(
                    "expected a nonempty point type compatible with the parent geometry".into(),
                );
            }
            templates.push(t);
        }
        let first_new = rows.len();
        rows.extend(extra.reactions);
        let pair = base.updated_pairs(rows, &templates)?;
        if base.sphere_radius().is_some() {
            Self::check_sphere_pairs(&pair, base.size[0])?;
        }
        // A new free transition may start on a resident, even when its
        // catalyst is new. Compilation above rejects duplicate source
        // states and competing pairs across the whole declaration list.
        if templates.len() == base.templates.len()
            && pair.entries.len() == parent.entries.len()
            && pair.free_changes.len() == parent.free_changes.len()
        {
            return Err("expected new point bindings, contacts or free changes".into());
        }
        let fingerprint = checksum(&bytes);
        let mut history = None;
        if let Some(prior) = &base.before_rates {
            // These reconstructed rates describe old probabilities only.
            // No checkpoint was written with the new species at these rates.
            for old in prior.iter().collect::<Vec<_>>().into_iter().rev() {
                let mut historical = old.rows.clone();
                historical.extend_from_slice(&rows[first_new..]);
                let mut id = b"nerdss-add-history-v1".to_vec();
                id.extend_from_slice(&fingerprint.to_le_bytes());
                id.extend_from_slice(&old.fingerprint.to_le_bytes());
                history = Some(Box::new(PreviousRates {
                    rules: base.updated_pairs(&historical, &templates)?,
                    rows: historical,
                    fingerprint: checksum(&id),
                    history_only: true,
                    previous: history,
                }));
            }
        }
        let n = base.n;
        let transition_write = base.transition_write.or_else(|| {
            templates
                .iter()
                .any(|t| t.transitions.is_some())
                .then(|| (n / 10).max(1))
        });
        let mut model = Self::extended(
            base,
            n,
            templates,
            Rules {
                pair: Some(pair),
                ..Default::default()
            },
            None,
            fingerprint,
        );
        model.before_rates = history;
        model.transition_write = transition_write;
        if extra.parameters.is_empty() {
            Ok(model)
        } else {
            model.apply_schedule(extra.parameters)
        }
    }

    fn check_sphere_pairs(pair: &crate::reaction::PairRules, diameter: f64) -> Result<()> {
        if pair.max_radius >= diameter {
            return Err("spherical pair contact distance must be smaller than the diameter".into());
        }
        Ok(())
    }

    fn check_sphere_assembly(
        rule: &crate::site_rules::Assembly,
        templates: &[Template],
        diameter: f64,
    ) -> Result<()> {
        if rule.radius >= diameter {
            return Err(
                "assembly contact distance must be smaller than the sphere diameter".into(),
            );
        }
        for t in templates {
            for (i, site) in t.sites.iter().enumerate() {
                if crate::sphere::length(site.offset) >= diameter
                    || t.sites[..i].iter().any(|other| {
                        crate::spatial::distance(site.offset, other.offset) >= diameter
                    })
                {
                    return Err(format!("{} cannot fit inside the sphere", t.name));
                }
            }
        }
        Ok(())
    }

    fn body_switches(
        rows: &mut Vec<Reaction>,
        templates: &[Template],
        dt: f64,
        volume: f64,
        labels: &mut BTreeMap<String, Reaction>,
        wall: Option<&crate::compartment::Compartment>,
    ) -> Result<Rules> {
        let (mut switches, products): (Vec<_>, Vec<_>) = std::mem::take(rows)
            .into_iter()
            .partition(|r| !r.expression.contains("<->") && !r.is_pair());
        *rows = products;
        for row in &mut switches {
            if let Some(label) = row.fields.get("rxnlabel").cloned() {
                if label.is_empty() || labels.insert(label, row.clone()).is_some() {
                    return Err("ambiguous state change label".into());
                }
                row.fields.remove("rxnlabel");
            }
        }
        Self::compile_body_edits(switches, templates, dt, volume, wall, false)
    }

    fn compile_body_edits(
        mut switches: Vec<Reaction>,
        templates: &[Template],
        dt: f64,
        volume: f64,
        wall: Option<&crate::compartment::Compartment>,
        independent: bool,
    ) -> Result<Rules> {
        let mut births = BTreeMap::new();
        let mut sinks = BTreeMap::new();
        for row in &mut switches {
            let Some((create, body)) = population_body(&row.expression) else {
                continue;
            };
            if templates
                .iter()
                .any(|t| t.transitions.is_some() || t.implicit || t.planar)
            {
                return Err(
                    "body population changes require soluble types without transition tables"
                        .into(),
                );
            }
            let kind = body
                .split_once('(')
                .and_then(|(name, _)| templates.iter().position(|t| t.name == name))
                .ok_or("expected a known whole-body template")?;
            let t = &templates[kind];
            if independent && t.sites.len() == 1 {
                // Preserve single-site labels and per-state rates.
                row.expression = if create {
                    format!("NULL->{body}")
                } else {
                    format!("{body}->NULL")
                };
                continue;
            }
            let states = population_sites(body, templates, kind)?;
            // Delegate rate parsing and volume conversion to the existing
            // population compiler after resolving the site patterns.
            let point = format!("{}({})", t.name, t.sites[0].name);
            if create {
                let state = states.into_iter().map(Option::unwrap_or_default).collect();
                if births.insert(kind, state).is_some() {
                    return Err("multiple body sources for the same template".into());
                }
                row.expression = format!("NULL->{point}");
            } else {
                if sinks.insert(kind, states).is_some() {
                    return Err("multiple body removals for the same template".into());
                }
                row.expression = format!("{point}->NULL");
            }
        }
        let mut rules = Rules::compile_with_wall(switches, templates, dt, volume, wall)?;
        rules.body_births = births;
        rules.body_sinks = sinks;
        Ok(rules)
    }

    fn extend_bodies(
        base: Self,
        rows: &mut Vec<Reaction>,
        extra: Document,
        raw: &str,
    ) -> Result<Self> {
        let prior = base.assembly.as_ref().unwrap();
        let mut boundary = base.compartment.as_ref().map(|c| c.boundary());
        let mut templates = base.templates.clone();
        let mut bytes = b"nerdss-add-bodies-v1".to_vec();
        bytes.extend_from_slice(&base.fingerprint.to_le_bytes());
        let mut identify = |s: &str| {
            bytes.extend_from_slice(&(s.len() as u64).to_le_bytes());
            bytes.extend_from_slice(s.as_bytes());
        };
        identify(raw);
        for (name, count) in extra.molecules {
            if templates.iter().any(|t| t.name == name) {
                return Err(format!("duplicate add type {name}"));
            }
            let file = extra
                .mol_files
                .get(&name)
                .ok_or_else(|| format!("missing template path for {name}"))?;
            let text = read(file)?;
            identify(&text);
            let t = Template::parse(
                name,
                &count,
                &text,
                true,
                false,
                base.templates[0].numerics,
                boundary.as_mut(),
            )
            .map_err(|e| format!("{}: {e}", file.display()))?;
            if (boundary.is_none() && (t.copies == 0 || !(2..=64).contains(&t.sites.len())))
                || t.fiber
                || t.planar
                || t.d
                    .iter()
                    .chain(&t.dr)
                    .any(|d| !(2. * base.dt * d).is_finite())
            {
                return Err("expected a populated rigid bulk body with 2 to 64 sites".into());
            }
            templates.push(t);
        }
        if base.state_plane() {
            // This grammar requires the full anchor/adapter/coat prefix.
            // Each new template must supply one or more conversions and
            // one adapter link. The ordered prefix stays at its old indices.
            rows.extend(extra.reactions);
            let assembly = crate::site_rules::Assembly::localization(
                Self::ordered_rows(rows),
                &templates,
                base.dt,
                base.size,
                false,
            )?;
            let n = base.n;
            let mut model = Self::extended(
                base,
                n,
                templates,
                Rules::default(),
                Some(assembly),
                checksum(&bytes),
            );
            if !extra.parameters.is_empty() {
                model = model.apply_schedule(extra.parameters)?;
            }
            return Ok(model);
        }
        // Compile the complete ordered declarations once. The original
        // products remain first, with any additional guards merged into
        // their rate lists. A new product still needs its own geometry.
        let compile = |products, labels| {
            crate::site_rules::Assembly::compile(
                products,
                &templates,
                base.dt,
                (prior.separation, prior.max_move),
                labels,
                base.compartment.is_some(),
                base.optimized,
            )
        };
        let volume = match base.radius {
            Some(r) => 4. * std::f64::consts::PI * r.powi(3) / 3.,
            None => base.size.iter().product(),
        };
        rows.extend(extra.reactions);
        let mut products = Self::ordered_rows(rows);
        let compartment = if let Some(boundary) = boundary {
            // Keep the original passages first. Full compilation checks
            // matching geometry, opposite sides and one partner per type,
            // including a resident gaining a newly declared counterpart.
            Some(boundary.compile(&mut products, &templates, base.dt)?)
        } else {
            None
        };
        let (rules, assembly) = if templates.len() == base.templates.len() {
            // Like a rate change, a new binding on resident types must
            // preserve the parent's source and removal sampling order.
            base.updated_bulk_bodies(products)?
        } else {
            let mut labels = BTreeMap::new();
            let rules = Self::body_switches(
                &mut products,
                &templates,
                base.dt,
                volume,
                &mut labels,
                compartment.as_ref(),
            )?;
            (rules, compile(products, labels)?)
        };
        if let Some(c) = &compartment {
            c.check_bonds(&assembly)?;
        }
        if base.radius.is_some() {
            Self::check_sphere_assembly(&assembly, &templates, base.size[0])?;
        }
        let n = base.n;
        let mut model = Self::extended(base, n, templates, rules, Some(assembly), checksum(&bytes));
        model.compartment = compartment;
        if extra.parameters.is_empty() {
            Ok(model)
        } else {
            model.apply_schedule(extra.parameters)
        }
    }

    fn extend_surface(
        base: Self,
        reactions: &mut Vec<Reaction>,
        mut extra: Document,
        raw: &str,
    ) -> Result<Self> {
        if !base.uses_implicit_surface()
            || base.two_sources()
            || base.templates.iter().skip(1).any(|t| t.sites.len() != 2)
        {
            return Err("addition requires a two-site implicit surface restart".into());
        }
        let n = extra
            .parameters
            .remove("nitr")
            .as_deref()
            .map(interval)
            .transpose()?
            .unwrap_or(base.n);
        if !extra.molecules.is_empty() && extra.reactions.len() < 2 {
            return Err("expected new rod types with attachments and soluble partners".into());
        }
        let batch = extra.molecules.len() > 1;
        // Retain the v1 identity for single-template files. In a batch
        // each template contributes a separate length and body in file order.
        let mut bytes = if batch {
            b"nerdss-add-rods-v2".to_vec()
        } else {
            b"nerdss-add-v1".to_vec()
        };
        bytes.extend_from_slice(&base.fingerprint.to_le_bytes());
        bytes.extend_from_slice(&(raw.len() as u64).to_le_bytes());
        bytes.extend_from_slice(raw.as_bytes());
        let mut templates = base.templates.clone();
        for (name, count) in extra.molecules {
            if templates.iter().any(|t| t.name == name) {
                return Err("duplicate type in add file".into());
            }
            let file = extra
                .mol_files
                .get(&name)
                .ok_or_else(|| format!("missing template path for {name}"))?;
            let template = read(file)?;
            let new = Template::parse(
                name,
                &count,
                &template,
                false,
                false,
                base.templates[0].numerics,
                None,
            )
            .map_err(|e| format!("{}: {e}", file.display()))?;
            if new.copies == 0
                || new.transitions.is_some()
                || new.check_overlap
                || !(n as f64 * base.dt).is_finite()
            {
                return Err("invalid add population or duration".into());
            }
            if batch {
                bytes.extend_from_slice(&(template.len() as u64).to_le_bytes());
            }
            bytes.extend_from_slice(template.as_bytes());
            templates.push(new);
        }
        // An independent soluble pair on two existing tips needs no
        // new rod. The full graph still validates each attachment.
        reactions.extend(extra.reactions);
        let assembly = crate::site_rules::Assembly::localization(
            reactions.clone(),
            &templates,
            base.dt,
            base.size,
            base.sphere_radius().is_some(),
        )?;
        let model = Self::extended(
            base,
            n,
            templates,
            Rules::default(),
            Some(assembly),
            checksum(&bytes),
        );
        if extra.parameters.is_empty() {
            Ok(model)
        } else {
            model.apply_schedule(extra.parameters)
        }
    }

    fn extended(
        base: Self,
        n: u64,
        templates: Vec<Template>,
        rules: Rules,
        assembly: Option<crate::site_rules::Assembly>,
        fingerprint: u64,
    ) -> Self {
        Self {
            n,
            mpi_inclusive: base.mpi_inclusive,
            dt: base.dt,
            size: base.size,
            radius: base.radius,
            compartment: None,
            optimized: base.optimized,
            exchange: base.exchange,
            time_write: base.time_write,
            traj_write: base.traj_write,
            restart_write: base.restart_write,
            pdb_write: base.pdb_write,
            bonded_write: base.bonded_write,
            checkpoint: base.checkpoint,
            rng_write: base.rng_write,
            initial_stream: base.initial_stream,
            bond_log: base.bond_log,
            histogram_mol_states: base.histogram_mol_states,
            transition_write: base.transition_write,
            templates,
            rules,
            implicit: None,
            assembly,
            system_info: false,
            force_assoc: false,
            force_dissoc: false,
            workers: None,
            serial_neighbors: false,
            archive_step: None,
            archive_text: None,
            archive_anchors: BTreeMap::new(),
            cluster_overlap: base.cluster_overlap,
            point_limits: base.point_limits,
            fingerprint,
            serial_add: None,
            independent_fibers: false,
            before_add: Some(Box::new(base)),
            before_rates: None,
        }
    }

    fn compile(path: &Path, text: String, doc: Document) -> Result<Self> {
        Self::compile_resolved(path, text, doc, &InputOptions::default(), None)
    }
    fn compile_resolved(
        path: &Path,
        text: String,
        mut doc: Document,
        options: &InputOptions,
        mapped: Option<(&str, &Path)>,
    ) -> Result<Self> {
        if mapped.is_some() {
            doc.expand_free_changes(options.optimized)?;
        }
        doc.resolve(path, &options.templates)?;
        let mut files = std::mem::take(&mut doc.mol_files);
        if let Some((name, file)) = mapped {
            files.insert(name.into(), file.into());
        }
        let mut model = Self::compile_with_templates(text, doc, options.optimized, |name| {
            let file = files
                .get(name)
                .ok_or_else(|| format!("missing template path for {name}"))?;
            Ok((file.display().to_string(), read(file)?))
        })?;
        model.align_restart();
        Ok(model)
    }

    fn compile_with_templates(
        text: String,
        mut doc: Document,
        optimized: bool,
        mut template: impl FnMut(&str) -> Result<(String, String)>,
    ) -> Result<Self> {
        let mut bytes = text.into_bytes();
        if optimized {
            bytes.extend_from_slice(b"\0nerdss-optimized-1.4");
        }
        let mut p = doc.parameters;
        let numerics = crate::numerics::Numerics::parse(&mut p, optimized)?;
        let mut b = doc.boundaries;
        let n = interval(&take(&mut p, "nitr")?)?;
        let dt = finite(&take(&mut p, "timestep")?)?;
        if dt <= 0. || !(dt * n as f64).is_finite() {
            return Err("invalid timeStep or duration".into());
        }
        model_declarations(&mut p)?;
        let exchange = crate::archive::Format::selected(
            p.remove("legacyrestartformat").as_deref(),
            optimized,
        )?;
        let periods = Periods { optimized, n };
        let time_write = periods.parse(p.remove("timewrite").as_deref().unwrap_or("10"), false)?;
        let traj_write = periods.parse(p.remove("trajwrite").as_deref().unwrap_or("10"), false)?;
        let restart_write =
            periods.parse(p.remove("restartwrite").as_deref().unwrap_or("10"), false)?;
        let pdb_write = periods.optional(p.remove("pdbwrite").as_deref().unwrap_or("-1"))?;
        let bonded_write =
            periods.optional(p.remove("bondedcomplexwrite").as_deref().unwrap_or("-1"))?;
        let rng_write = output_flag(
            "RNGwrite",
            p.remove("rngwrite").as_deref().unwrap_or("false"),
        )?;
        let histogram_mol_states = output_flag(
            "histogramMolStates",
            p.remove("histogrammolstates").as_deref().unwrap_or("false"),
        )?;
        let bond_log = output_flag(
            "assocDissocWrite",
            p.remove("assocdissocwrite").as_deref().unwrap_or("false"),
        )?;
        let checkpoint = p
            .remove("checkpoint")
            .map(|x| periods.parse(&x, true))
            .transpose()?;
        let initial_stream = output_flag(
            "fromRestart",
            p.remove("fromrestart").as_deref().unwrap_or("false"),
        )?;
        let cluster_overlap = output_flag(
            "clusterOverlapCheck",
            p.remove("clusteroverlapcheck")
                .as_deref()
                .unwrap_or("false"),
        )?;
        let mut transition_write = p
            .remove("transitionwrite")
            .map(|v| periods.parse(&v, true))
            .transpose()?
            .or_else(|| optimized.then_some(n / 10));
        let has_compartment = b
            .remove("hascompartment")
            .map(|v| output_flag("hascompartment", &v))
            .transpose()?
            .unwrap_or_else(|| b.contains_key("compartmentr"));
        let geometry = if has_compartment
            || p.contains_key("overlapseplimit")
            || p.contains_key("scalemaxdisplace")
        {
            let limit = p
                .remove("overlapseplimit")
                .map(|v| nonnegative(&v))
                .transpose()?
                .unwrap_or(0.1);
            let scale = p
                .remove("scalemaxdisplace")
                .map(|s| nonnegative(&s))
                .transpose()?
                .unwrap_or(100.);
            transition_write.get_or_insert((n / 10).max(1));
            Some((limit, scale))
        } else {
            None
        };
        // The original option readers warn about unknown annotations.
        // Known options have already been parsed, including invalid values.
        for key in p.keys() {
            editor::warning(format!("warning: ignoring unknown parameter {key}"));
        }
        let spherical = b
            .remove("issphere")
            .map(|v| output_flag("isSphere", &v))
            .transpose()?
            .unwrap_or_else(|| b.contains_key("spherer"));
        let size = if spherical {
            let radius = nonnegative(&take(&mut b, "spherer")?)?;
            [2. * radius; 3]
        } else {
            array(&take(&mut b, "waterbox")?)?
        };
        let radius = spherical.then_some(size[0] / 2.);
        let volume = match radius {
            Some(r) => 4. * std::f64::consts::PI * r.powi(3) / 3.,
            None => size.iter().product::<f64>(),
        };
        if volume <= 0. || !volume.is_finite() || size.iter().any(|x| !(2. * x).is_finite()) {
            return Err("invalid waterBox dimensions".into());
        }
        let mut boundary = if has_compartment {
            if spherical || doc.molecules.len() < 2 {
                return Err("expected rigid compartment types in a box".into());
            }
            Some(crate::compartment::Boundary::parse(&mut b, size)?)
        } else {
            None
        };
        // The template is the authority for the implicit reservoir. A
        // boundary declaration alone cannot turn a soluble type into one.
        let implicit_flag = b
            .remove("implicitlipid")
            .map(|v| output_flag("implicitLipid", &v))
            .transpose()?;
        let possible_rotating = spherical
            && geometry.is_some()
            && doc.molecules.len() == 2
            && implicit_flag != Some(false);
        for key in ["xbctype", "ybctype", "zbctype"] {
            if b.get(key)
                .is_some_and(|v| v.eq_ignore_ascii_case("reflect"))
            {
                b.remove(key);
            }
        }
        // A known but unconsumed geometry field is a conflict. Never
        // ignore, for example, a box supplied together with a sphere.
        for key in b.keys() {
            match key.as_str() {
                "waterbox" | "spherer" | "compartmentr" | "compartmentsited"
                | "compartmentsiterho" | "xbctype" | "ybctype" | "zbctype" => {
                    return Err(format!("unsupported boundary setting {key}"));
                }
                _ => editor::warning(format!("warning: ignoring unknown boundary option {key}")),
            }
        }
        let mut templates = vec![];
        // Parse template capabilities before selecting a solver. A malformed
        // rule list must not switch the interpretation of template fields.
        let possible_plane = geometry.is_none() && !spherical && doc.molecules.len() >= 3;
        let allow_implicit =
            !has_compartment && (!spherical || geometry.is_none() || possible_rotating);
        let flat_free = geometry.is_none()
            && !spherical
            && doc.reactions.iter().all(|r| !r.expression.contains('<'));
        for (name, num) in doc.molecules {
            let (source, raw) = template(&name)?;
            bytes.push(0);
            bytes.extend_from_slice(raw.as_bytes());
            let t = Template::parse(
                name,
                &num,
                &raw,
                geometry.is_some() || possible_plane || optimized,
                allow_implicit && templates.is_empty(),
                numerics,
                boundary.as_mut(),
            )
            .map_err(|e| format!("{source}: {e}"))?;
            if t.d.iter().chain(&t.dr).any(|d| !(2. * dt * d).is_finite()) {
                return Err("diffusion variance overflow".into());
            }
            templates.push(t);
        }
        if implicit_flag == Some(true) && !templates[0].implicit {
            return Err("implicitLipid=true requires an implicit first template".into());
        }
        let rotating = possible_rotating && templates[0].implicit;
        if templates.iter().any(|t| t.fiber)
            && (templates.len() < 2
                || geometry.is_some()
                || spherical
                || boundary.is_some()
                || doc.reactions.is_empty()
                || doc.reactions.iter().any(|r| !r.is_pair())
                || templates.iter().any(|t| !t.valid_track_point()))
        {
            return Err(
                "fiber support requires populated point types and pair rules in a box".into(),
            );
        }
        let explicit =
            possible_plane && templates[0].planar && templates[0].sites[0].offset[2] > 0.;
        // GUI overlap parameters also appear on centered membrane
        // points. A positive site offset still selects localization.
        let centered_points = !has_compartment
            && templates.iter().all(|t| {
                !t.implicit
                    && !t.fiber
                    && t.sites.len() == 1
                    && t.numerics.same_point(t.sites[0].offset, [0.; 3])
            });
        // An omitted overlap or displacement parameter still has its
        // NERDSS default. Determine the solver from the actual templates
        // so this does not redirect point, membrane or fiber inputs.
        let lipid_states = optimized
            && !spherical
            && templates[0].implicit
            && templates[0]
                .sites
                .first()
                .is_some_and(|s| s.offset == [0.; 3] && !s.states.is_empty())
            && doc.reactions.len() > 1;
        let geometry = geometry.or_else(|| {
            let two_anchors = !spherical
                && templates.len() == 2
                && templates[0].implicit
                && templates[1].sites.len() == 2
                && doc.reactions.iter().filter(|r| r.is_pair()).count() == 2;
            (optimized
                && (two_anchors
                    || lipid_states
                    || (!centered_points
                        && templates
                            .iter()
                            .all(|t| !t.planar && !t.implicit && !t.fiber)
                        && doc.reactions.iter().any(Reaction::is_pair))))
            .then_some((0.1, 100.))
        });
        if templates.iter().any(|t| t.transitions.is_some()) {
            if geometry.is_none() && !explicit && !centered_points {
                return Err("transition settings require centered points or rigid assembly".into());
            }
            transition_write.get_or_insert((n / 10).max(1));
        }
        if geometry.is_none()
            && !explicit
            && !centered_points
            && templates.iter().any(|t| t.check_overlap)
        {
            return Err("overlap settings require rigid assembly".into());
        }
        if !flat_free
            && !centered_points
            && !explicit
            && templates
                .iter()
                .any(|t| t.planar && !t.sites[0].states.is_empty())
        {
            return Err("unsupported stateful planar particle".into());
        }
        let compartment = boundary
            .map(|b| b.compile(&mut doc.reactions, &templates, dt))
            .transpose()?;
        // The localizing membrane is a real particle. Its group stays
        // anchored for both the two-site rods and wider assemblies.
        let localization = templates
            .iter()
            .any(|t| t.planar && t.sites[0].offset[2] > 0.);
        let implicit_rods = templates.len() >= 3 && templates[0].implicit && geometry.is_none();
        let planar = templates.iter().any(|t| t.planar);
        if spherical && !templates.iter().any(|t| t.implicit) && planar {
            return Err("spherical confinement requires bulk particles".into());
        }
        let mut implicit = None;
        // The GUI writes contact parameters for every form. A centered
        // single site uses either independent rules or point contacts.
        // Keep all rule and template validation on the selected path.
        let gui_points = centered_points && geometry.is_some();
        let (rules, assembly) = if lipid_states {
            (
                Rules::default(),
                Some(crate::site_rules::Assembly::lipid_network(
                    doc.reactions,
                    &templates,
                    dt,
                    size,
                    geometry.unwrap_or((0.1, 100.)),
                )?),
            )
        } else if implicit_rods {
            if planar {
                return Err("expected one implicit surface and soluble rods".into());
            }
            (
                Rules::default(),
                Some(crate::site_rules::Assembly::localization(
                    doc.reactions,
                    &templates,
                    dt,
                    size,
                    spherical,
                )?),
            )
        } else if let Some((limit, scale)) = geometry.filter(|_| {
            templates.len() == 3 && templates[0].implicit && templates[0].sites[0].offset[2] == 0.
        }) {
            if spherical || planar {
                return Err("expected two soluble sources in a box".into());
            }
            let (changes, products) = split_population(doc.reactions);
            if changes.len() != 2 {
                return Err("expected one source per soluble type".into());
            }
            // The order of the source declarations controls Poisson draws
            // and serial reaction IDs. Resolve the template by product name
            // without regrouping the declarations by molecule type.
            let mut population = Rules::default();
            for change in changes {
                let kind = population_body(&change.expression)
                    .filter(|&(birth, _)| birth)
                    .and_then(|(_, body)| body.split_once('('))
                    .and_then(|(name, _)| (1..=2).find(|&k| templates[k].name == name))
                    .ok_or("expected a soluble whole-body source")?;
                if population
                    .sources
                    .iter()
                    .any(|(pattern, _)| pattern.kind == kind)
                {
                    return Err("expected one source per soluble type".into());
                }
                let rules = body_population(vec![change], &templates, kind, dt, volume, false)?;
                if rules.sources.len() != 1 {
                    return Err("expected one source per soluble type".into());
                }
                population.target_sources.extend(rules.target_sources);
                population.sources.extend(rules.sources);
                population.population_rows.extend(rules.population_rows);
            }
            (
                population,
                Some(crate::site_rules::Assembly::two_sources(
                    products, &templates, dt, size, limit, scale,
                )?),
            )
        } else if let Some((limit, scale)) = geometry.filter(|_| rotating) {
            (
                Rules::default(),
                Some(crate::site_rules::Assembly::rotating_sphere(
                    doc.reactions,
                    &templates,
                    dt,
                    size,
                    limit,
                    scale,
                )?),
            )
        } else if let Some((limit, scale)) = geometry.filter(|_| templates[0].implicit) {
            if spherical || planar {
                return Err("expected a rigid body and an implicit plane in a box".into());
            }
            let (changes, products) = split_population(doc.reactions);
            let assembly = crate::site_rules::Assembly::surface_pair(
                products, &templates, dt, size, limit, scale,
            )?;
            let population = if templates[1].sites.len() > 2
                && assembly.reservoir.as_ref().is_some_and(|r| r.multi())
            {
                body_population(changes, &templates, 1, dt, volume, true)?
            } else if changes.is_empty() {
                Rules::default()
            } else {
                return Err("population changes require a multi-anchor surface body".into());
            };
            (population, Some(assembly))
        } else if templates.iter().any(|t| t.implicit) {
            implicit = Some(crate::implicit::Surface::compile(
                &templates,
                doc.reactions,
                dt,
                size,
                spherical,
                optimized,
            )?);
            (Rules::default(), None)
        } else if localization {
            if geometry.is_some() {
                return Err("unexpected assembly parameters for a membrane network".into());
            }
            (
                Rules::default(),
                Some(crate::site_rules::Assembly::localization(
                    doc.reactions,
                    &templates,
                    dt,
                    size,
                    false,
                )?),
            )
        } else if doc.reactions.is_empty()
            && geometry.is_some_and(|(_, scale)| scale > 0.)
            && !planar
            && compartment.is_none()
        {
            // The GUI always emits contact parameters. Without any reaction
            // there is no join to test or reversible rule to compile.
            (Rules::default(), None)
        } else if gui_points {
            (
                Rules::compile_points(doc.reactions, &templates, dt, volume, optimized)?,
                None,
            )
        } else if let Some((limit, scale)) = geometry {
            let mut labels = BTreeMap::new();
            let mixed_edits = templates.len() > 1
                && doc
                    .reactions
                    .iter()
                    .any(|r| population_body(&r.expression).is_some());
            let population = if templates
                .iter()
                .any(|t| t.sites.iter().any(|s| !s.states.is_empty()))
                || mixed_edits
            {
                Self::body_switches(
                    &mut doc.reactions,
                    &templates,
                    dt,
                    volume,
                    &mut labels,
                    compartment.as_ref(),
                )?
            } else if templates.len() == 1
                && templates[0].sites.len() >= 2
                && templates[0].transitions.is_none()
            {
                let (changes, products) = split_population(doc.reactions);
                doc.reactions = products;
                body_population(changes, &templates, 0, dt, volume, false)?
            } else {
                Rules::default()
            };
            (
                population,
                Some(crate::site_rules::Assembly::compile(
                    doc.reactions,
                    &templates,
                    dt,
                    (limit, scale),
                    labels,
                    compartment.is_some(),
                    optimized,
                )?),
            )
        } else if !centered_points
            && !doc.reactions.iter().any(Reaction::is_pair)
            && doc
                .reactions
                .iter()
                .any(|row| population_body(&row.expression).is_some())
        {
            // Independent rigid bodies can have whole-molecule source
            // and sink rows without declaring an association geometry.
            (
                Self::compile_body_edits(doc.reactions, &templates, dt, volume, None, true)?,
                None,
            )
        } else {
            (
                Rules::compile_points(doc.reactions, &templates, dt, volume, optimized)?,
                None,
            )
        };
        if let Some(pair) = rules.pair.as_ref().filter(|_| spherical) {
            Self::check_sphere_pairs(pair, size[0])?;
        }
        if let Some(rule) = assembly.as_ref().filter(|a| spherical && !a.local) {
            Self::check_sphere_assembly(rule, &templates, size[0])?;
        }
        if let Some(c) = &compartment {
            c.check_bonds(assembly.as_ref().ok_or("missing compartment assembly")?)?;
        }
        if flat_free && planar {
            templates
                .iter()
                .try_fold(0usize, |n, t| n.checked_add(t.copies))
                .ok_or("planar population overflow")?;
            if templates
                .iter()
                .any(|t| t.sites.len() != 1 || !t.numerics.same_point(t.sites[0].offset, [0.; 3]))
                || !rules.population_rows.is_empty()
                || !rules.sources.is_empty()
                || !rules.removal.is_empty()
            {
                return Err(
                    "independent planar points require a centered site and fixed population".into(),
                );
            }
        } else if planar && !localization && rules.pair.is_none() {
            return Err("planar points require reversible pair rules".into());
        }
        Ok(Self {
            n,
            optimized,
            exchange,
            mpi_inclusive: false,
            dt,
            time_write,
            traj_write,
            restart_write,
            checkpoint,
            rng_write,
            initial_stream,
            bond_log,
            histogram_mol_states,
            transition_write,
            pdb_write,
            bonded_write,
            size,
            radius,
            compartment,
            templates,
            rules,
            assembly,
            implicit,
            system_info: false,
            force_assoc: false,
            force_dissoc: false,
            workers: None,
            serial_neighbors: false,
            archive_step: None,
            archive_text: None,
            archive_anchors: BTreeMap::new(),
            cluster_overlap,
            point_limits: geometry.unwrap_or((0.1, 100.)),
            fingerprint: checksum(&bytes),
            serial_add: None,
            independent_fibers: false,
            before_add: None,
            before_rates: None,
        })
    }
    /// Mixed-dimensional model with membrane and soluble products.
    pub fn uses_localization(&self) -> bool {
        self.assembly.as_ref().is_some_and(|a| a.local)
    }
    /// A short site-order record encodes a permutation of exactly two
    /// sites. A single arm and wider bodies use the general representation.
    pub(crate) fn variable_site_count(&self) -> bool {
        self.wide_sites()
            || (self.optimized
                && self.spatial_bulk_assembly()
                && self.templates.iter().any(|t| t.sites.len() == 1))
    }
    pub(crate) fn wide_sites(&self) -> bool {
        self.uses_assembly() && self.templates.iter().any(|t| t.sites.len() > 2)
    }
    pub(crate) fn side_anchor(&self) -> bool {
        self.reservoir().is_some_and(|p| p.side_anchor)
    }
    pub(crate) fn bulk_population(&self) -> bool {
        self.bulk_edit_kinds().is_some()
    }
    // The compact one-source/one-sink event schema needs two kinds.
    // For a one-way edit both fields refer to the same template.
    pub(crate) fn bulk_edit_kinds(&self) -> Option<(usize, usize)> {
        if !self.uses_assembly() || self.templates[0].implicit {
            return None;
        }
        let source = self.rules.sources.first().map(|(pat, _)| pat.kind);
        let sink = self.rules.removal.first().map(|(pat, _)| pat.kind);
        Some((source.or(sink)?, sink.or(source)?))
    }
    pub(crate) fn ordered_body_sink(&self, kind: usize) -> bool {
        self.rules.body_sinks.contains_key(&kind)
    }
    pub(crate) fn two_sources(&self) -> bool {
        self.reservoir().is_some() && self.rules.sources.len() == 2
    }
    pub(crate) fn two_site_box(&self) -> bool {
        self.templates.len() == 1
            && self
                .assembly
                .as_ref()
                .is_some_and(|a| a.products.len() == 1)
            && self.fixed_two_site_box()
    }
    pub(crate) fn fixed_two_site_box(&self) -> bool {
        self.sphere_radius().is_none() && self.fixed_two_site_bulk()
    }
    pub(crate) fn fixed_two_site_bulk(&self) -> bool {
        self.fixed_bulk_assembly() && self.templates.iter().all(|t| t.sites.len() == 2)
    }
    // Rate files keep the same number of templates. Only species
    // additions reset the placement clock used by the serial diagnostic.
    pub(crate) fn last_rod_parent(&self) -> Option<&Self> {
        if !self.rod_assembly() {
            return None;
        }
        std::iter::successors(self.before_add.as_deref(), |m| m.before_add.as_deref())
            .find(|p| p.templates.len() < self.templates.len())
    }
    pub(crate) fn rod_assembly(&self) -> bool {
        self.reservoir().is_some()
            && !self.lipid_network()
            && !self.two_sources()
            && !self.multi_anchor()
            && self.templates.iter().skip(1).all(|t| t.sites.len() == 2)
    }
    pub(crate) fn explicit_plane(&self) -> bool {
        self.uses_localization() && self.reservoir().is_none()
    }
    pub(crate) fn editable_assembly(&self) -> bool {
        self.editable_bulk_assembly() || self.rod_assembly() || self.explicit_plane()
    }
    /// A spatial region owns complete connected bodies. Explicit membrane
    /// points travel with the same bodies as their soluble partners.
    pub(crate) fn distributed_assembly(&self) -> bool {
        self.editable_bulk_assembly() || self.explicit_plane()
    }
    pub(crate) fn editable_bulk_assembly(&self) -> bool {
        self.templates.iter().all(|t| !t.planar && !t.implicit)
            && self
                .assembly
                .as_ref()
                .is_some_and(|a| !a.local && a.reservoir.is_none())
            && (!self.changing_assembly() || self.bulk_population())
    }
    // Fixed IDs retain the initial template, except for reversible
    // passage to their own partner after the first physical step.
    pub(crate) fn assembly_kind_at(&self, step: u64, initial: usize, current: usize) -> bool {
        initial == current
            || (step > 0
                && self
                    .compartment
                    .as_ref()
                    .and_then(|c| c.destination(initial))
                    == Some(current))
    }

    pub(crate) fn fixed_bulk_assembly(&self) -> bool {
        self.spatial_bulk_assembly() && !self.bulk_population()
    }
    pub(crate) fn spatial_bulk_assembly(&self) -> bool {
        self.editable_bulk_assembly() && self.compartment.is_none()
    }
    pub(crate) fn changing_assembly(&self) -> bool {
        (self.multi_anchor() && !self.two_anchors()) || self.bulk_population() || self.two_sources()
    }
    pub(crate) fn two_anchors(&self) -> bool {
        self.multi_anchor() && self.templates[1].sites.len() == 2
    }
    pub(crate) fn multi_anchor(&self) -> bool {
        self.reservoir().is_some_and(|r| r.multi())
    }
    pub(crate) fn serial_rod_pose(&self, kind: usize) -> bool {
        self.initial_rod_carrier()
            || (self.serial_neighbors
                && self.state_plane()
                && self.templates[kind].sites.len() == 2)
    }
    pub(crate) fn state_plane(&self) -> bool {
        self.explicit_network() && !self.templates[0].sites[0].states.is_empty()
    }
    pub(crate) fn bulk_contact_labels(&self) -> impl Iterator<Item = &str> {
        self.assembly
            .iter()
            .filter(|a| !a.local)
            .flat_map(|a| &a.products)
            .filter(|p| p.contact_change.is_some())
            .filter_map(|p| p.observable.as_deref())
    }
    /// Only a single conversion with all points initially in state zero
    /// can recover its observable directly from the product population.
    pub(crate) fn tracks_plane_conversions(&self) -> bool {
        self.state_plane()
            && self.assembly.as_ref().is_some_and(|a| {
                self.templates[0]
                    .groups
                    .iter()
                    .any(|(n, s)| *n > 0 && s[0] != 0)
                    || a.products
                        .iter()
                        .filter(|p| p.contact_change.is_some())
                        .nth(1)
                        .is_some()
            })
    }
    pub(crate) fn explicit_network(&self) -> bool {
        self.surface_network() && self.reservoir().is_none()
    }
    pub(crate) fn rotating_sphere(&self) -> bool {
        self.sphere_radius().is_some() && self.wide_sites() && self.reservoir().is_some()
    }
    pub(crate) fn lipid_network(&self) -> bool {
        self.reservoir().is_some_and(|r| r.stateful)
    }
    pub(crate) fn surface_network(&self) -> bool {
        self.lipid_network()
            || (self.wide_sites() || self.two_anchors())
                && self.uses_localization()
                && (self.templates.len() >= 3
                    || self.side_anchor()
                    || self.multi_anchor()
                    || self.rotating_sphere())
    }
    // v9 and v10 localized dimers use three size bins per dimension.
    pub(crate) fn event_stride(&self) -> usize {
        if self.uses_localization() && !self.surface_network() {
            3
        } else {
            20
        }
    }
    pub(crate) fn event_bins(&self) -> usize {
        if self.surface_network() {
            60
        } else {
            20
        }
    }
    pub(crate) fn point_transitions(&self) -> bool {
        self.rules.pair.is_some() && self.records_transitions()
    }
    pub(crate) fn records_transitions(&self) -> bool {
        self.templates.iter().any(|t| t.transitions.is_some())
    }
    /// Whether all particles are constrained to the lower face of the box.
    pub fn is_planar(&self) -> bool {
        self.templates.iter().all(|t| t.planar)
    }
    // The serial TwoD header also covers axial promoters with frozen z.
    // Keep it distinct from lower-face placement and pair counters.
    pub(crate) fn serial_two_d(&self) -> bool {
        self.is_planar() || self.templates.iter().all(|t| t.fiber)
    }
    pub(crate) fn independent_plane(&self) -> bool {
        self.rules.pair.is_none()
            && self.assembly.is_none()
            && self.implicit.is_none()
            && self.templates.iter().any(|t| t.planar)
    }
    /// True for models with explicit particles both in solution and on the plane.
    pub fn is_mixed(&self) -> bool {
        self.uses_implicit_surface()
            || (self.templates.iter().any(|t| t.planar) && !self.is_planar())
    }
    /// True for the experimental rigid assembly engine.
    pub fn uses_assembly(&self) -> bool {
        self.assembly.is_some()
    }
    // Native checkpoints must keep the same diagnostic dynamics, including
    // when loading a pre-addition or pre-rate-change snapshot.
    pub(crate) fn force_events(&mut self, assoc: bool, dissoc: bool) {
        let mut mask = 0;
        if self.force_assoc != assoc {
            mask ^= checksum(b"debug-force-assoc");
        }
        if self.force_dissoc != dissoc {
            mask ^= checksum(b"debug-force-dissoc");
        }
        self.force_assoc = assoc;
        self.force_dissoc = dissoc;
        self.fingerprint ^= mask;
        if let Some(previous) = &mut self.before_rates {
            previous.adjust_fingerprints(mask);
        }
        if let Some(previous) = &mut self.before_add {
            previous.force_events(assoc, dissoc);
        }
    }
    fn has_axial_rule(&self) -> bool {
        self.rules.pair.as_ref().is_some_and(|rules| {
            rules
                .entries
                .iter()
                .any(|entry| matches!(entry.kernel, crate::pair::Kernel::Fiber(_)))
        })
    }

    /// Treat each distinct pair of fixed (y,z) coordinates as a separate
    /// axial track, including when the legacy 3D search regions intersect.
    /// A bulk partner still reacts by its full spatial distance.
    pub fn with_independent_fibers(mut self) -> Result<Self> {
        if !self.has_axial_rule() {
            return Err("--independent-fibers requires an axial pair rule".into());
        }
        if !self.independent_fibers {
            // A prefix with only bulk-to-track rules can first gain
            // an axial pair during an addition. Keep its original identity.
            if let Some(parent) = self.before_add.take() {
                self.before_add = Some(if parent.has_axial_rule() {
                    Box::new(parent.with_independent_fibers()?)
                } else {
                    parent
                });
            }
            self.independent_fibers = true;
            let mask = checksum(b"independent-fibers-v1");
            self.fingerprint ^= mask;
            if let Some(previous) = &mut self.before_rates {
                previous.adjust_fingerprints(mask);
            }
        }
        Ok(self)
    }
    /// Reproduce historical serial restart placement (x=0 in boxes) and draw reuse.
    pub fn with_serial_add(self) -> Result<Self> {
        self.with_rod_placement(SerialAdd::Legacy)
    }
    /// Compare a serial addition using the full box interval restored by the
    /// current C++ reader. Placement draws are still reused by that program.
    pub fn with_current_serial_add(self) -> Result<Self> {
        self.with_rod_placement(SerialAdd::Current)
    }
    pub(crate) fn with_rod_placement(mut self, mode: SerialAdd) -> Result<Self> {
        if self.last_rod_parent().is_none() {
            return Err("serial placement requires a surface species addition".into());
        }
        if let Some(existing) = self.serial_add {
            if existing != mode {
                return Err("conflicting serial placement modes".into());
            }
        } else {
            if self
                .before_add
                .as_deref()
                .is_some_and(|p| p.last_rod_parent().is_some())
            {
                self.before_add = Some(Box::new(
                    self.before_add.take().unwrap().with_rod_placement(mode)?,
                ));
            }
            self.serial_add = Some(mode);
            self.fingerprint ^= mode.mask();
        }
        Ok(self)
    }
    /// Restrict point pair and assembly candidates to C++ serial neighbor cells for comparison.
    /// This can omit reachable contacts in thin cells. Restarts require the same mode.
    pub fn with_serial_neighbors(mut self) -> Result<Self> {
        if !self.uses_assembly() && self.rules.pair.is_none() {
            return Err("--serial-neighbors requires point pairs or a rigid assembly".into());
        }
        if !self.serial_neighbors {
            if self
                .before_add
                .as_deref()
                .is_some_and(|p| p.rules.pair.is_some() || p.uses_assembly())
            {
                if let Some(parent) = self.before_add.take() {
                    self.before_add = Some(Box::new(parent.with_serial_neighbors()?));
                }
            }
            self.serial_neighbors = true;
            if self.planar_rod_carrier() || self.assembly_rod_sphere().is_some() {
                if let Some(plane) = self.assembly.as_mut().and_then(|a| a.reservoir.as_mut()) {
                    plane.serial_rod_offsets(&self.templates);
                }
            }
            self.fingerprint ^= checksum(b"serial-neighbors");
            if let Some(previous) = &mut self.before_rates {
                previous.adjust_fingerprints(checksum(b"serial-neighbors"));
            }
        }
        Ok(self)
    }
    /// Whether independent particles can appear through a nonzero source.
    pub fn has_independent_sources(&self) -> bool {
        !self.rules.target_sources.is_empty()
            || self.rules.sources.iter().any(|(_, mean)| *mean > 0.)
    }
    /// Radius in nm for a spherical simulation.
    pub fn sphere_radius(&self) -> Option<f64> {
        self.radius
    }
    /// Whether the model has a shared implicit surface.
    pub fn uses_implicit_surface(&self) -> bool {
        self.implicit.is_some() || self.reservoir().is_some()
    }
    pub(crate) fn reservoir(&self) -> Option<&crate::reservoir::Reservoir> {
        self.assembly.as_ref()?.reservoir.as_ref()
    }
    /// True for a dynamic binding engine.
    pub fn uses_dynamic_pairs(&self) -> bool {
        self.rules.pair.is_some() || self.uses_assembly() || self.uses_implicit_surface()
    }

    /// Use the original MPI loop's inclusive endpoint for this model and
    /// all earlier edit stages. Output intervals and the checkpoint identity
    /// still use the original declarations. No reaction or RNG rule changes.
    pub fn with_mpi_endpoint(mut self) -> Self {
        let mut stage = Some(&mut self);
        while let Some(m) = stage {
            m.mpi_inclusive = true;
            stage = m.before_add.as_deref_mut();
        }
        self
    }

    /// The initial state is step zero. The default follows the C++ serial
    /// loop. Use [Self::with_mpi_endpoint] to include the final MPI step.
    pub fn last_iteration(&self) -> u64 {
        if self.mpi_inclusive {
            self.n
        } else {
            self.n - 1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_are_local_to_arrays() {
        let pi = std::f64::consts::PI;
        assert_eq!(array("(pi, Pi, m_PI)").unwrap(), [pi; 3]);
        assert_eq!(normal("[-1,PI,0]").unwrap(), [-1., pi, 0.]);
        assert_eq!(
            association_angles("( -m_pi, pi, M_PI, nAN, 1e-2 )").unwrap(),
            [Some(-pi), Some(pi), Some(pi), None, Some(0.01)]
        );
        for raw in [
            "[nan,nan,nan,nan,inf]",
            "[0,0,0,0,pi/2]",
            "[0,0,0,0,-pi]",
            "0,0,0,0,0",
            "[0,0,0,0,0,0]",
        ] {
            assert!(association_angles(raw).is_err(), "{raw}");
        }
        assert!(finite("pi").is_err());
    }

    fn branches(text: &str) -> Result<Model> {
        let path = Path::new("../sample_inputs/VALIDATE_SUITE/clathrin/short.inp");
        Model::compile(path, text.to_owned(), Document::parse(text)?)
    }

    #[test]
    fn macro_conversion_matches_serial_rate_records() {
        let text = include_str!("../tests/fixtures/branches/macro-same.inp");
        let model = branches(text).unwrap();
        let rules = model.assembly.as_ref().unwrap();
        // The encounter kernel doubles the intrinsic on rate for a same-site pair.
        // Compare against individual serial records before that factor.
        for (i, factor, on, off) in [
            (0, 2., 168.83514146930895, 2033500.1016481658),
            (3, 1., 111.31383168756264, 1340696.5284691805),
        ] {
            let p = &rules.products[i];
            assert!((p.base_rate() / factor / on - 1.).abs() < 1e-13);
            assert!((p.off / off - 1.).abs() < 1e-13);
            assert_eq!(p.surface_length, 3.5);
        }
        let explicit = branches(&text.replace("offRateMacro = 1000000", "offRatekb = 5")).unwrap();
        assert_eq!(explicit.assembly.unwrap().products[0].off, 5.);
        let default = branches(&text.replace("length3Dto2D = 3.5", "")).unwrap();
        assert_eq!(
            default.assembly.as_ref().unwrap().products[0].surface_length,
            2.
        );
        let mut a = crate::Simulation::new(&model, 123).unwrap();
        let mut b = crate::Simulation::new(&default, 123).unwrap();
        for _ in 0..10 {
            a.step().unwrap();
            b.step().unwrap();
        }
        assert!(a
            .snapshot()
            .split_whitespace()
            .skip(4)
            .eq(b.snapshot().split_whitespace().skip(4)));
    }

    #[test]
    fn reject_ambiguous_and_invalid_site_rates() {
        let text = include_str!("../tests/fixtures/branches/macro-same.inp");
        for (from, to) in [
            ("length3Dto2D = 3.5", "length3Dto2D = 0"),
            ("length3Dto2D = 3.5", "length3Dto2D = -1"),
            ("length3Dto2D = 3.5", "length3Dto2D = nan"),
            ("onRate3DMacro = 50", "onRate3DMacro = 99"),
            ("onRate3DMacro = 50", "onRate3DMacro = 50\nonRate3Dka = 1"),
            ("offRateMacro = 1000000", "offRateMacro = 1\noffRatekb = 1"),
        ] {
            assert!(text.contains(from));
            assert!(branches(&text.replacen(from, to, 1)).is_err(), "{to}");
        }
    }
}
