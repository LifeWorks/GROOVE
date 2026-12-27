//! Reconstruct the input declarations needed for the ordinary serial reader.
//! The archived molecules and reaction lists remain authoritative. Parsing
//! the declarations does not replace importing positions, partners, counters,
//! pending encounters or the generator through the existing state reader.
use super::{finite, index, Rows};
use crate::{input::output_flag, Result};
use std::{collections::BTreeMap, fmt::Write};

struct Template<'a> {
    name: &'a str,
    copies: &'a str,
    raw: String,
    sites: usize,
    centered: bool,
    surface: bool,
    lipid: bool,
    track: bool,
    needs_geometry: bool,
}

fn flag(value: &str) -> Result<bool> {
    output_flag("serial flag", value)
}

fn symbol(s: &str) -> Result<&str> {
    if !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        Ok(s)
    } else {
        Err(format!("invalid archived name {s:?}"))
    }
}

fn state(s: &str) -> Result<&str> {
    if s == "\0" || s.is_empty() {
        Ok("")
    } else {
        symbol(s)
    }
}

fn number(rows: &mut Rows<'_>) -> Result<usize> {
    index(rows.row()?)
}

fn templates<'a>(mut rows: Rows<'a>, kinds: usize) -> Result<Vec<Template<'a>>> {
    if rows.indices()?.len() != kinds {
        return Err("C++ template count mismatch".into());
    }
    rows.indices()?;
    number(&mut rows)?;
    let mut result = vec![];
    for kind in 0..kinds {
        let [id, name] = rows.fields()?;
        if index(id)? != kind {
            return Err("C++ template order mismatch".into());
        }
        let name = symbol(name)?;
        let [copies, mass, _radius] = rows.fields()?;
        index(copies)?;
        let [lipid, implicit, _, _, overlap, transitions, width, outside, inside, _, _] =
            rows.fields()?;
        let (lipid, surface) = (flag(lipid)?, flag(implicit)?);
        let (tracking, check) = (flag(transitions)?, flag(overlap)?);
        let width = index(width)?;
        let com = rows.vector()?;
        let diffusion = rows.vector()?;
        let rotation = rows.vector()?;
        let track = diffusion[0] > 0. && diffusion[1] == 0. && diffusion[2] == 0.;
        rows.indices()?;
        let mut bonds = Vec::new();
        for _ in 0..number(&mut rows)? {
            let [a, b] = rows.fields()?;
            bonds.push((index(a)?, index(b)?));
        }
        let sites = number(&mut rows)?;
        let mut raw = format!(
            "Name={name}\nmass={}\nD={diffusion:?}\nDr={rotation:?}\n",
            finite(mass)?
        );
        if surface {
            raw.push_str("isImplicitLipid=true\n");
        } else if lipid {
            raw.push_str("isLipid=true\n");
        }
        if track {
            raw.push_str("isPromoter=true\n");
        }
        if check {
            raw.push_str("checkOverlap=true\n");
        }
        if tracking || width != 500 {
            writeln!(
                raw,
                "countTransition={tracking}\ntransitionMatrixSize={width}"
            )
            .unwrap();
        }
        if flag(outside)? {
            raw.push_str("outsideCompartment=true\n");
        }
        if flag(inside)? {
            raw.push_str("insideCompartment=true\n");
        }
        writeln!(raw, "COM {} {} {}", com[0], com[1], com[2]).unwrap();
        let mut names = vec!["COM"];
        let mut labels = String::new();
        let mut centered = sites == 1;
        for site in 0..sites {
            let [id, label] = rows.fields()?;
            if index(id)? != site {
                return Err("C++ site order mismatch".into());
            }
            names.push(symbol(label)?);
            let xyz = rows.vector()?;
            centered &= xyz == [0.; 3];
            writeln!(raw, "{label} {} {} {}", xyz[0], xyz[1], xyz[2]).unwrap();
            let mut states = Vec::new();
            for _ in 0..number(&mut rows)? {
                let line = rows.row()?;
                let mut parts = line.split_whitespace();
                index(parts.next().ok_or("missing species index")?)?;
                let value = state(parts.next().unwrap_or(""))?;
                if !value.is_empty() {
                    states.push(value);
                }
                rows.indices()?;
                rows.indices()?;
                rows.indices()?;
                rows.row()?; // ordered pairs of reaction references
            }
            if !states.is_empty() {
                writeln!(labels, "state={label}~{}", states.join("~")).unwrap();
            }
        }
        writeln!(raw, "bonds={}", bonds.len()).unwrap();
        for (a, b) in bonds {
            let endpoint = |i: usize| names.get(i).copied().ok_or("unknown archived bond site");
            writeln!(raw, "{} {}", endpoint(a)?, endpoint(b)?).unwrap();
        }
        raw.push_str(&labels);
        rows.indices()?;
        rows.indices()?;
        if tracking {
            for _ in 0..width {
                rows.row()?;
            }
            rows.expect("")?;
            for _ in 0..width {
                rows.row()?;
            }
            rows.expect("")?;
        }
        result.push(Template {
            name,
            copies,
            raw,
            sites,
            centered,
            surface,
            lipid,
            track,
            needs_geometry: check || tracking || width != 500,
        });
    }
    rows.finish()?;
    Ok(result)
}

#[derive(Clone)]
struct Endpoint<'a> {
    kind: usize,
    site: &'a str,
    state: &'a str,
    bound: bool,
}

impl<'a> Endpoint<'a> {
    fn read(rows: &mut Rows<'a>) -> Result<Self> {
        let kind = number(rows)?;
        let [site, _, _] = rows.fields()?;
        let fields = rows.row()?.split_whitespace().collect::<Vec<_>>();
        let (name, bound) = match fields.as_slice() {
            [label, bound] => (state(label)?, flag(bound)?),
            [bound] => ("", flag(bound)?),
            _ => return Err("invalid archived site state".into()),
        };
        Ok(Self {
            kind,
            site: symbol(site)?,
            state: name,
            bound,
        })
    }

    fn name(&self, aux: bool) -> String {
        let mut value = self.site.to_owned();
        if !self.state.is_empty() {
            write!(value, "~{}", self.state).unwrap();
        }
        if self.bound {
            value.push_str(if aux { "!*" } else { "!1" });
        }
        value
    }
}

struct Rate<'a> {
    value: f64,
    guards: Vec<Vec<Endpoint<'a>>>,
}

fn rates<'a>(rows: &mut Rows<'a>) -> Result<Vec<Rate<'a>>> {
    let mut values = vec![];
    for _ in 0..number(rows)? {
        let value = finite(rows.row()?)?;
        let mut guards = vec![];
        for _ in 0..number(rows)? {
            let mut list = vec![];
            for _ in 0..number(rows)? {
                let fields = rows.row()?.split_whitespace().collect::<Vec<_>>();
                let (kind, site, label, bound) = match fields.as_slice() {
                    [k, s, _, _, l, b] => (*k, *s, state(l)?, *b),
                    [k, s, _, _, b] => (*k, *s, "", *b),
                    _ => return Err("invalid auxiliary interface record".into()),
                };
                list.push(Endpoint {
                    kind: index(kind)?,
                    site: symbol(site)?,
                    state: label,
                    bound: flag(bound)?,
                });
            }
            guards.push(list);
        }
        values.push(Rate { value, guards });
    }
    if values.is_empty() {
        return Err("no archived reaction rates".into());
    }
    Ok(values)
}

fn participants<'a>(rows: &mut Rows<'a>, whole: bool) -> Result<Vec<Vec<Endpoint<'a>>>> {
    let mut list = vec![];
    for _ in 0..number(rows)? {
        let sites = if whole {
            let [_, _, width] = rows.fields()?;
            index(width)?
        } else {
            1
        };
        let mut group = vec![];
        for _ in 0..sites {
            group.push(Endpoint::read(rows)?);
        }
        list.push(group);
    }
    Ok(list)
}

fn expression(
    types: &[Template<'_>],
    groups: &[Vec<Endpoint<'_>>],
    rate: &Rate<'_>,
    join: &str,
) -> Result<String> {
    if groups.is_empty() {
        return Ok("NULL".into());
    }
    let mut result = vec![];
    for (i, group) in groups.iter().enumerate() {
        let kind = group
            .first()
            .ok_or("missing archived reaction endpoint")?
            .kind;
        let name = types.get(kind).ok_or("unknown reaction participant")?.name;
        let mut labels = group.iter().map(|s| s.name(false)).collect::<Vec<_>>();
        if let Some(guards) = rate.guards.get(i) {
            for extra in guards {
                if extra.kind != kind {
                    return Err("conditional site belongs to another participant".into());
                }
                labels.push(extra.name(true));
            }
        }
        result.push(format!("{name}({})", labels.join(",")));
    }
    Ok(result.join(join))
}

// Reaction numbers are absolute across the three sections. The separate
// forward and backward indices refer to their respective lists.
struct Rule<'a> {
    absolute: usize,
    class: usize,
    label: Option<&'a str>,
    observed: Option<&'a str>,
    sides: [Vec<Vec<Endpoint<'a>>>; 2],
    forward: Vec<Rate<'a>>,
    reverse: Option<usize>,
    properties: String,
    coupling: Option<(&'a str, f64)>,
}

fn observation<'a>(rows: &mut Rows<'a>) -> Result<Option<&'a str>> {
    let mut parts = rows.row()?.split_whitespace();
    if flag(parts.next().ok_or("missing observation flag")?)? {
        Ok(Some(symbol(
            parts.next().ok_or("missing observation label")?,
        )?))
    } else {
        Ok(None)
    }
}

fn coupling<'a>(rows: &mut Rows<'a>) -> Result<Option<(&'a str, f64)>> {
    let values = rows.row()?.split_whitespace().collect::<Vec<_>>();
    match values.as_slice() {
        ["0"] => Ok(None),
        ["1", _, _, _, name, chance] => Ok(Some((symbol(name)?, finite(chance)?))),
        _ => Err("invalid C++ coupling declaration".into()),
    }
}

fn forward<'a>(rows: &mut Rows<'a>, expected: usize) -> Result<Rule<'a>> {
    let [absolute, relative, label] = rows.fields()?;
    if index(relative)? != expected {
        return Err("forward reaction order mismatch".into());
    }
    let [class, _, _, _] = rows.fields()?;
    let class = index(class)?;
    let observed = observation(rows)?;
    let [rev, back, irreversible_loop, range, cooperation] = rows.fields()?;
    let reverse = if flag(rev)? { Some(index(back)?) } else { None };
    if flag(irreversible_loop)? {
        return Err("irreversible loop closure requires the original model".into());
    }
    let length = finite(rows.row()?)?;
    let area = finite(rows.row()?)?;
    let [sigma, a, b, c, d, e] = rows.fields()?;
    let sigma = finite(sigma)?;
    let normals = [rows.vector()?, rows.vector()?];
    let exclude = flag(rows.row()?)?;
    let coupling = coupling(rows)?;
    rows.indices()?;
    rows.indices()?;
    let sides = [participants(rows, false)?, participants(rows, false)?];
    let forward = rates(rows)?;
    let mut properties = String::new();
    if matches!(class, 1 | 2) {
        writeln!(
            properties,
            "sigma={sigma}\nassocAngles=[{a},{b},{c},{d},{e}]\nnorm1={:?}\nnorm2={:?}",
            normals[0], normals[1]
        )
        .unwrap();
        for (key, value, default) in [
            ("bindRadSameCom", finite(range)?, 1.1),
            ("loopCoopFactor", finite(cooperation)?, 1.),
            ("length3Dto2D", length, 2. * sigma),
            (
                "area3Dto1D",
                area,
                4. * std::f64::consts::PI * sigma * sigma,
            ),
        ] {
            if value != default && value != -1. {
                writeln!(properties, "{key}={value}").unwrap();
            }
        }
        if exclude {
            properties.push_str("excludeVolumeBound=true\n");
        }
    } else if class != 0 {
        return Err(format!("unsupported archived reaction type {class}"));
    }
    Ok(Rule {
        absolute: index(absolute)?,
        class,
        label: (label != "nonspecified").then_some(label),
        observed,
        sides,
        forward,
        reverse,
        properties,
        coupling,
    })
}

fn population<'a>(rows: &mut Rows<'a>, expected: usize) -> Result<Rule<'a>> {
    let [absolute, relative] = rows.fields()?;
    if index(relative)? != expected {
        return Err("population reaction order mismatch".into());
    }
    let [class, _] = rows.fields()?;
    let class = index(class)?;
    let observed = observation(rows)?;
    let radius = finite(rows.row()?)?;
    rows.indices()?;
    rows.indices()?;
    let sides = [participants(rows, true)?, participants(rows, true)?];
    let forward = rates(rows)?;
    let properties = if radius != 1. && !sides[1].is_empty() {
        let field = if sides[0].is_empty() {
            "sigma"
        } else {
            "creationRadius"
        };
        format!("{field}={radius}\n")
    } else {
        String::new()
    };
    Ok(Rule {
        absolute: index(absolute)?,
        class,
        label: None,
        observed,
        sides,
        forward,
        reverse: None,
        properties,
        coupling: None,
    })
}

// Each TX1 pair records the selected sites and radius. The legacy
// transfer lists enumerate *all* sites and cannot identify the active site.
fn transfer(
    rows: &mut Rows<'_>,
    types: &[Template<'_>],
    tx: &[&str; 6],
) -> Result<(usize, String)> {
    let mut sides = Vec::new();
    let mut coefficients = Vec::new();
    let mut first = 0;
    for (i, direction) in tx.as_chunks::<3>().0.iter().enumerate() {
        let [absolute, _] = rows.fields()?;
        if i == 0 {
            first = index(absolute)?;
        }
        if index(absolute)? != first + i
            || rows.fields::<2>()? != ["7", "0"]
            || observation(rows)?.is_some()
        {
            return Err("invalid transmission declaration".into());
        }
        rows.indices()?;
        rows.indices()?;
        for &site in &direction[..2] {
            let groups = participants(rows, true)?;
            let [group] = groups.as_slice() else {
                return Err("expected one transmission molecule".into());
            };
            let active = group
                .iter()
                .find(|s| s.site == site)
                .ok_or("unknown TX1 site")?;
            let name = types.get(active.kind).ok_or("unknown TX1 template")?.name;
            sides.push(format!("{name}({})+compartment()", active.name(false)));
        }
        let list = rates(rows)?;
        if list.len() != 1 || list[0].guards.iter().any(|g| !g.is_empty()) {
            return Err("expected one unconditional transfer rate".into());
        }
        coefficients.push(list[0].value);
    }
    let sigma = finite(tx[2])?;
    if sides[0] != sides[3] || sides[1] != sides[2] || sigma != finite(tx[5])? {
        return Err("inconsistent TX1 transfer directions".into());
    }
    Ok((
        first,
        format!(
            "{}<->{}\nonRate3Dka={}\noffRatekb={}\nsigma={sigma}\n",
            sides[0], sides[1], coefficients[0], coefficients[1]
        ),
    ))
}

fn declarations(mut rows: Rows<'_>, types: &[Template<'_>], tx: &[&str]) -> Result<(String, bool)> {
    let [_, f, b, p, t, _] = rows.fields()?;
    if index(t)? != tx.len() / 3 || !tx.len().is_multiple_of(6) {
        return Err("transmission count disagrees with TX1".into());
    }
    let mut rules = vec![];
    for i in 0..index(f)? {
        rules.push(forward(&mut rows, i)?);
    }
    let mut reverse = vec![];
    for i in 0..index(b)? {
        let [_, relative] = rows.fields()?;
        let [class, _, _, _] = rows.fields()?;
        let observed = observation(&mut rows)?;
        let conjugate = number(&mut rows)?;
        let rule = rules.get(conjugate).ok_or("unknown C++ forward reaction")?;
        if index(relative)? != i
            || rule.reverse != Some(i)
            || index(class)? != rule.class
            || observed != rule.observed
            || coupling(&mut rows)? != rule.coupling
        {
            return Err("inconsistent conjugate reaction".into());
        }
        rows.indices()?;
        rows.indices()?;
        participants(&mut rows, false)?;
        participants(&mut rows, false)?;
        let values = rates(&mut rows)?;
        if values.len() != rule.forward.len() {
            return Err("different numbers of forward and reverse conditions".into());
        }
        reverse.push(values);
    }
    for i in 0..index(p)? {
        rules.push(population(&mut rows, i)?);
    }
    let mut ordered = Vec::new();
    for pair in tx.as_chunks::<6>().0 {
        ordered.push(transfer(&mut rows, types, pair)?);
    }
    rows.finish()?;
    let mut contacts = false;
    for rule in rules {
        let mut out = String::new();
        let pair = matches!(rule.class, 1 | 2);
        contacts |= pair;
        for (i, rate) in rule.forward.iter().enumerate() {
            let lhs = expression(types, &rule.sides[0], rate, "+")?;
            let rhs = expression(
                types,
                &rule.sides[1],
                rate,
                if rule.class == 1 { "." } else { "+" },
            )?;
            let arrow = if rule.reverse.is_some() { "<->" } else { "->" };
            writeln!(out, "{lhs}{arrow}{rhs}").unwrap();
            // Variant rows inherit the first declaration's geometry and
            // observation. Repeating the label makes them full declarations.
            let inherited =
                i > 0 && rule.class == 1 && rate.guards.iter().any(|sites| !sites.is_empty());
            if !inherited {
                if let Some(name) = rule.label {
                    writeln!(out, "rxnLabel={}", symbol(name)?).unwrap();
                }
                if let Some(name) = rule.observed {
                    writeln!(out, "observeLabel={name}").unwrap();
                }
            }
            let key = if pair { "onRate3Dka" } else { "rate" };
            writeln!(out, "{key}={}", rate.value).unwrap();
            if let Some(back) = rule.reverse {
                let mut off = reverse
                    .get(back)
                    .and_then(|list| list.get(i))
                    .ok_or("missing reverse rate")?
                    .value;
                if let Some((name, chance)) = rule.coupling {
                    let catalytic = off * chance;
                    off -= catalytic;
                    writeln!(out, "coupledRxnLabel={name}\nkcat={catalytic}").unwrap();
                }
                writeln!(out, "offRatekb={off}").unwrap();
            }
            if !inherited {
                out.push_str(&rule.properties);
            }
        }
        ordered.push((rule.absolute, out));
    }
    ordered.sort_by_key(|row| row.0);
    Ok((
        ordered.into_iter().map(|(_, text)| text).collect(),
        contacts,
    ))
}

pub(crate) struct Archive {
    pub step: u64,
    pub input: String,
    pub templates: BTreeMap<String, String>,
}

// A serial template stores the total number of lipids. The header
// supplies the current state populations. For one reversible catalytic
// reaction its net observable recovers the starting populations exactly.
// Without an observable, the current pool is a sufficient new origin.
fn starting_lipids(
    t: &Template<'_>,
    mut rows: Rows<'_>,
    params: &Rows<'_>,
    text: &str,
) -> Result<Option<String>> {
    let Some(labels) = t.raw.lines().find_map(|s| s.strip_prefix("state=")) else {
        return Ok(None);
    };
    let [_, f, _, _, _, _] = rows.fields()?;
    if f != "1" {
        return Ok(None);
    }
    let rule = forward(&mut rows, 0)?;
    if rule.class != 2 || rule.reverse.is_none() {
        return Ok(None);
    }
    let mut names = labels.split('~');
    let site = names.next().ok_or("missing implicit site")?;
    let mut counts = params
        .parameter("implicitLipidStates")
        .ok_or("missing implicit lipid counts")?
        .split_whitespace()
        .map(index)
        .map(|v| v.map(|n| n as i128))
        .collect::<Result<Vec<_>>>()?;
    let states = names.collect::<Vec<_>>();
    if counts.len() != states.len() {
        return Err("inconsistent implicit lipid states".into());
    }
    if let Some(name) = rule.observed {
        let mut labels = Rows(
            text.split_once("#Observables\n")
                .ok_or("missing lipid observable")?
                .1
                .lines(),
        );
        labels.expect("1")?;
        let [label, raw] = labels.fields()?;
        if label != name {
            return Err("wrong lipid observable".into());
        }
        let extent = raw.parse::<i64>().map_err(|_| "invalid lipid observable")? as i128;
        for (group, delta) in rule.sides.iter().zip([extent, -extent]) {
            let leg = group
                .iter()
                .flatten()
                .find(|leg| leg.kind == 0 && leg.site == site)
                .ok_or("missing implicit lipid endpoint")?;
            let i = states
                .iter()
                .position(|&s| s == leg.state)
                .ok_or("missing implicit lipid state")?;
            counts[i] += delta;
        }
    }
    if counts.iter().any(|&n| n < 0) || counts.iter().sum::<i128>() != index(t.copies)? as i128 {
        return Err("inconsistent initial lipid populations".into());
    }
    let groups = counts
        .into_iter()
        .zip(states)
        .filter(|(n, _)| *n > 0)
        .map(|(n, s)| format!("{n}({site}~{s})"))
        .collect::<Vec<_>>();
    Ok((!groups.is_empty()).then(|| groups.join(",")))
}

pub(crate) fn reconstruct(text: &str) -> Result<Archive> {
    let mut sections = text.split('#');
    if sections.next() != Some("") {
        return Err(
            "expected a C++ text archive. Native restarts require -f or --cpp-model".into(),
        );
    }
    let mut section = |heading: &str| -> Result<Rows<'_>> {
        let mut rows = Rows(
            sections
                .next()
                .ok_or("missing C++ restart section")?
                .lines(),
        );
        rows.expect(heading)?;
        Ok(rows)
    };
    let params = section("Parameters--update these for restart")?;
    let field = |name: &str| {
        params
            .parameter(name)
            .ok_or_else(|| format!("missing C++ restart parameter {name}"))
    };
    let geom = field("implicitLipidsParams")?
        .split_whitespace()
        .collect::<Vec<_>>();
    let [_, _, _, sphere, radius, compartment, cr, trailer @ ..] = geom.as_slice() else {
        return Err(
            "pre-compartment C++ archive lacks the seven geometry fields required by read_restart"
                .into(),
        );
    };
    let mut layer = String::new();
    let tx = if flag(compartment)? {
        let ["TX1", diffusion, density, n, records @ ..] = trailer else {
            return Err("archive omits the active site, radius and wall parameters (#25). Supply -f and --import-cpp with the matching compartment input".into());
        };
        if !records.len().is_multiple_of(6) || records.len() / 3 != index(n)? {
            return Err("incomplete TX1 transfer data".into());
        }
        writeln!(
            layer,
            "hasCompartment=true\ncompartmentR={}\ncompartmentSiteD={}\ncompartmentSiteRho={}",
            finite(cr)?,
            finite(diffusion)?,
            finite(density)?
        )
        .unwrap();
        records
    } else {
        &[][..]
    };
    let kinds = index(field("numMolTypes")?)?;
    let types = templates(section("MolTemplates")?, kinds)?;
    let reactions = section("Reactions")?;
    let initial = if let Some(lipid) = types.first().filter(|t| t.surface) {
        starting_lipids(lipid, Rows(reactions.0.clone()), &params, text)?
    } else {
        None
    };
    let (rules, contacts) = declarations(reactions, &types, tx)?;
    section("All Molecules and coordinates")?;
    let mut text = String::from("start parameters\n");
    for (saved, key) in [
        ("numItr", "nItr"),
        ("timestep", "timeStep"),
        ("timeWrite", "timeWrite"),
        ("trajWrite", "trajWrite"),
        ("restartWrite", "restartWrite"),
        ("pdbWrite", "pdbWrite"),
        ("accocDissocWrite", "assocDissocWrite"),
        ("checkPoint", "checkPoint"),
        ("transitionWrite", "transitionWrite"),
        ("clusterOverlapCheck", "clusterOverlapCheck"),
        ("RNGwrite", "RNGwrite"),
        ("bondedComplexWrite", "bondedComplexWrite"),
    ] {
        writeln!(text, "{key}={}", field(saved)?).unwrap();
    }
    let surface = types.first().is_some_and(|t| t.surface);
    // Rod localization declares A, B, M. The membrane is often the
    // last template, unlike the first-position implicit reservoir.
    let explicit = types.iter().any(|t| t.lipid && !t.surface && !t.centered);
    // C++ stores the overlap defaults even for point models. The Rust
    // compiler selects rigid joins from the actual archived templates.
    let geometry = if surface {
        types
            .iter()
            .skip(1)
            .any(|t| t.sites > 2 || t.needs_geometry)
    } else {
        !explicit
            && !types.iter().any(|t| t.track)
            && (types.iter().any(|t| t.needs_geometry)
                || (contacts
                    && (types.iter().any(|t| !t.centered)
                        || finite(field("ifaceOverlapSepLimit")?)? != 0.1
                        || finite(field("scaleMaxDisplace")?)? != 100.)))
    };
    if geometry {
        writeln!(
            text,
            "overlapSepLimit={}\nscaleMaxDisplace={}",
            field("ifaceOverlapSepLimit")?,
            field("scaleMaxDisplace")?
        )
        .unwrap();
    }
    text.push_str("end parameters\nstart boundaries\n");
    if flag(sphere)? {
        writeln!(text, "isSphere=true\nsphereR={radius}").unwrap();
        if geometry && surface {
            text.push_str("implicitLipid=true\n");
        }
    } else {
        let size = Rows(field("simulDimensions")?.lines()).vector()?;
        writeln!(text, "waterBox={size:?}").unwrap();
    }
    text.push_str(&layer);
    text.push_str("end boundaries\nstart molecules\n");
    let mut files = BTreeMap::new();
    for t in types {
        let counts = if t.surface {
            initial.as_deref().unwrap_or(t.copies)
        } else {
            t.copies
        };
        writeln!(text, "{}:{}", t.name, counts).unwrap();
        files.insert(t.name.to_owned(), t.raw);
    }
    text.push_str("end molecules\nstart reactions\n");
    text.push_str(&rules);
    text.push_str("end reactions\n");
    Ok(Archive {
        step: field("currItr")?.parse().map_err(|_| "invalid C++ step")?,
        input: text,
        templates: files,
    })
}
