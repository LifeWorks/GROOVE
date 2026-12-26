//! Sections written by src/io/write_restart.cpp. Preserve the source text
//! (including coordinates, site labels, clocks and counters) outside the edit.
use super::Result;
use std::{fs, io::Write, path::Path};

struct Archive<'a> {
    lines: Vec<&'a str>,
    molecules: usize,
    complexes: usize,
    observations: usize,
}

fn section(lines: &[&str], name: &str) -> Result<usize> {
    lines
        .iter()
        .position(|s| s.trim() == name)
        .ok_or_else(|| format!("missing serial section {name}").into())
}
fn number(s: &str) -> Result<usize> {
    Ok(s.trim().parse()?)
}
fn fields<const N: usize>(line: &str) -> Result<[&str; N]> {
    line.split_whitespace()
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| format!("expected {N} fields in serial record").into())
}
fn list(line: &str) -> Result<Vec<&str>> {
    let mut parts = line.split_whitespace();
    let n = number(parts.next().ok_or("missing list size")?)?;
    let values = parts.collect::<Vec<_>>();
    if n != values.len() {
        return Err("serial list count mismatch".into());
    }
    Ok(values)
}
fn items(values: &[String]) -> String {
    format!(
        "{}{}\n",
        values.len(),
        values.iter().map(|x| format!(" {x}")).collect::<String>()
    )
}

struct Rows<'a> {
    rest: &'a [&'a str],
}
impl<'a> Rows<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [&'a str]> {
        let (rows, rest) = self
            .rest
            .split_at_checked(n)
            .ok_or("incomplete serial record")?;
        self.rest = rest;
        Ok(rows)
    }
    fn row(&mut self) -> Result<&'a str> {
        Ok(self.take(1)?[0])
    }
    fn count(&mut self) -> Result<usize> {
        number(self.row()?)
    }
    fn finish(&self) -> Result<()> {
        if self.rest.iter().any(|s| !s.trim().is_empty()) {
            return Err("unexpected serial records".into());
        }
        Ok(())
    }
}

struct Kind<'a> {
    name: &'a str,
    count: usize,
    copies_row: usize,
    monomers_row: usize,
    sites: usize,
    lipid: bool,
    removed: usize,
}

fn templates<'a>(lines: &'a [&str], start: usize, end: usize) -> Result<Vec<Kind<'a>>> {
    let mut rows = Rows {
        rest: &lines[start + 1..end],
    };
    let counts = list(rows.row()?)?;
    rows.take(2)?; // relative site lookup and state count
    let mut kinds = Vec::new();
    for (kind, count) in counts.into_iter().enumerate() {
        let [id, name] = fields(rows.row()?)?;
        let copies_row = end - rows.rest.len();
        let [copies, _, _] = fields(rows.row()?)?;
        let [lipid, implicit, _, _, _, transitions, ..] = fields::<11>(rows.row()?)?;
        if number(id)? != kind
            || number(count)? != number(copies)?
            || implicit != "0"
            || transitions != "0"
        {
            return Err(
                "editing requires fixed explicit populations without transition tables".into(),
            );
        }
        rows.take(4)?; // center, D, Dr, reaction partners
        let bonds = rows.count()?;
        rows.take(bonds)?;
        let sites = rows.count()?;
        for _ in 0..sites {
            rows.take(2)?;
            for _ in 0..rows.count()? {
                rows.take(5)?; // state, partners, forward, population and conversion indices
            }
        }
        rows.row()?; // sites with states
        let monomers_row = end - rows.rest.len();
        rows.row()?;
        kinds.push(Kind {
            name,
            count: number(count)?,
            copies_row,
            monomers_row,
            sites,
            lipid: lipid == "1",
            removed: 0,
        });
    }
    rows.finish()?;
    Ok(kinds)
}

struct Molecule<'a> {
    rows: &'a [&'a str],
    parent: usize,
    partners: Vec<usize>,
    remove: bool,
}

fn molecules<'a>(
    lines: &'a [&str],
    kinds: &mut [Kind<'_>],
    selector: &str,
) -> Result<Vec<Molecule<'a>>> {
    let (name, state) = selector
        .split_once(':')
        .map_or((None, selector), |(k, s)| (Some(k), s));
    if state.chars().count() != 1 || name.is_some_and(|n| !kinds.iter().any(|k| k.name == n)) {
        return Err("expected [TYPE:]STATE with a known type and a single state character".into());
    }
    let mut rows = Rows { rest: lines };
    let [slots, live] = fields(rows.row()?)?;
    if number(slots)? != number(live)? {
        return Err("editing requires fixed molecule slots".into());
    }
    let mut result = Vec::new();
    let mut counts = vec![0; kinds.len()];
    for slot in 0..number(slots)? {
        let start = rows.rest;
        let [id, empty, parent, kind, _] = fields(rows.row()?)?;
        let kind = number(kind)?;
        let template = kinds.get_mut(kind).ok_or("unknown molecule type")?;
        if number(id)? != slot || empty != "0" {
            return Err("expected occupied molecule in slot order".into());
        }
        counts[kind] += 1;
        rows.take(5)?; // flags, center, free/bound sites and bound partners
        let sites = rows.count()?;
        if sites != template.sites {
            return Err("molecule site count mismatch".into());
        }
        let mut matches = false;
        let mut partners = Vec::new();
        for _ in 0..sites {
            let [_, _, _, _, label, bound] = fields(rows.row()?)?;
            matches |= label == state;
            rows.row()?; // site coordinate
            match bound {
                "0" => {}
                "1" => {
                    partners.push(start.len() - rows.rest.len());
                    rows.row()?;
                }
                _ => return Err("invalid binding flag".into()),
            }
        }
        rows.take(6)?; // prior encounters
        let remove = partners.is_empty() && matches && name.is_none_or(|n| n == template.name);
        template.removed += usize::from(remove);
        result.push(Molecule {
            rows: &start[..start.len() - rows.rest.len()],
            parent: number(parent)?,
            partners,
            remove,
        });
    }
    if !list(rows.row()?)?.is_empty() || counts.iter().copied().ne(kinds.iter().map(|k| k.count)) {
        return Err("fixed molecule counts disagree".into());
    }
    rows.finish()?;
    Ok(result)
}

struct Map(Vec<Option<usize>>);
impl Map {
    fn new(keep: impl Iterator<Item = bool>) -> Self {
        let mut next = 0..;
        Self(keep.map(|v| if v { next.next() } else { None }).collect())
    }
    fn lookup(&self, token: &str) -> Result<Option<usize>> {
        self.0
            .get(number(token)?)
            .copied()
            .ok_or_else(|| "unknown serial slot".into())
    }
    fn required(&self, token: &str) -> Result<String> {
        self.lookup(token)?
            .map(|i| i.to_string())
            .ok_or_else(|| "a retained bond refers to a removed slot".into())
    }
    fn mapped(&self, line: &str) -> Result<String> {
        let mut values = Vec::new();
        for token in list(line)? {
            if let Some(i) = self.lookup(token)? {
                values.push(i.to_string());
            }
        }
        Ok(items(&values))
    }
    fn table(&self) -> String {
        self.0
            .iter()
            .enumerate()
            .filter_map(|(old, v)| v.map(|new| format!("{old} {new}\n")))
            .collect()
    }
    fn header(&self) -> String {
        let n = self.0.iter().flatten().count();
        format!("{n} {n}\n")
    }
}

fn complexes(lines: &[&str], mol: &[Molecule<'_>], slots: &Map) -> Result<(Map, String)> {
    let mut rows = Rows { rest: lines };
    let [size, live] = fields(rows.row()?)?;
    let mut keep = Vec::new();
    let mut output = String::new();
    let mut visited = vec![false; mol.len()];
    let mut groups = 0;
    let mut retained = 0;
    for slot in 0..number(size)? {
        let record = rows.take(9)?;
        let [id, empty, radius, mass] = fields(record[0])?;
        if empty == "1" {
            keep.push(false);
            continue;
        }
        groups += 1;
        let members = list(record[6])?;
        if number(id)? != slot || members.is_empty() {
            return Err("invalid live complex".into());
        }
        let mut remove = false;
        for &member in &members {
            let index = number(member)?;
            let particle = mol.get(index).ok_or("unknown complex member")?;
            if particle.parent != slot || visited[index] {
                return Err("inconsistent complex membership".into());
            }
            visited[index] = true;
            remove |= particle.remove;
        }
        if remove && members.len() != 1 {
            return Err("cannot split a complex".into());
        }
        keep.push(!remove);
        if !remove {
            output += &format!("{retained} 0 {radius} {mass}\n");
            output += &record[1..6].concat();
            output += &slots.mapped(record[6])?;
            output += &record[7..].concat();
            retained += 1;
        }
    }
    if visited.contains(&false)
        || groups != number(live)?
        || list(rows.row()?)?.len() != keep.len() - groups
    {
        return Err("inconsistent live complex count".into());
    }
    rows.finish()?;
    let map = Map::new(keep.into_iter());
    Ok((map, output))
}

fn rewrite_particle(p: &Molecule<'_>, slots: &Map, groups: &Map) -> Result<String> {
    let [old, _, parent, kind, cell] = fields(p.rows[0])?;
    let mut out = format!(
        "{} 0 {} {kind} {cell}\n",
        slots.required(old)?,
        groups.required(parent)?
    );
    out += &p.rows[1..5].concat();
    let partners = list(p.rows[5])?
        .into_iter()
        .map(|s| slots.required(s))
        .collect::<Result<Vec<_>>>()?;
    out += &items(&partners);
    let history = p.rows.len() - 6;
    let mut from = 6;
    for &row in &p.partners {
        let [other, site, back] = fields(p.rows[row])?;
        out += &p.rows[from..row].concat();
        out += &format!("{} {site} {back}\n", slots.required(other)?);
        from = row + 1;
    }
    out += &p.rows[from..history].concat();
    // All six history lists refer to the same encounters in the same order.
    let partners = list(p.rows[history])?
        .into_iter()
        .map(|s| slots.lookup(s))
        .collect::<Result<Vec<_>>>()?;
    out += &items(
        &partners
            .iter()
            .flatten()
            .map(|i| i.to_string())
            .collect::<Vec<_>>(),
    );
    for &raw in &p.rows[history + 1..] {
        let values = list(raw)?;
        if values.len() != partners.len() {
            return Err("encounter lists have different lengths".into());
        }
        let kept = values
            .into_iter()
            .zip(&partners)
            .filter(|(_, p)| p.is_some())
            .map(|(s, _)| s.to_string())
            .collect::<Vec<_>>();
        out += &items(&kept);
    }
    Ok(out)
}

fn rewrite_pools(lines: &[&str], slots: &Map) -> Result<String> {
    let mut rows = Rows { rest: lines };
    let mut out = rows.row()?.to_owned();
    let n = number(&out)?;
    for i in 0..n {
        let size = rows.row()?;
        out += size;
        let count = number(size)?;
        // Some archived cuts end on the last zero count (#559).
        if i + 1 == n && count == 0 && rows.rest.is_empty() {
            break;
        }
        let old = rows.row()?;
        let ids = old
            .split_whitespace()
            .map(|s| slots.required(s))
            .collect::<Result<Vec<_>>>()?;
        if ids.len() != count {
            return Err("bind-pair list count mismatch".into());
        }
        if old.split_whitespace().eq(ids.iter()) {
            out += old;
        } else {
            out += &format!(" {}\n", ids.join(" "));
        }
    }
    rows.finish()?;
    out += &rows.rest.concat();
    Ok(out)
}

impl<'a> Archive<'a> {
    fn parse(text: &'a str) -> Result<Self> {
        let lines: Vec<_> = text.split_inclusive('\n').collect();
        if lines.first().map(|x| x.trim()) != Some("#Parameters--update these for restart") {
            return Err("expected a serial text restart".into());
        }
        let molecules = section(&lines, "#All Molecules and coordinates")?;
        let complexes = section(&lines, "#All Complexes and their components")?;
        let observations = section(&lines, "#Observables")?;
        if molecules + 3 > complexes || complexes + 3 > observations {
            return Err("invalid serial section order".into());
        }
        Ok(Self {
            lines,
            molecules,
            complexes,
            observations,
        })
    }

    fn edit(&self, selector: &str) -> Result<Vec<(&'static str, String)>> {
        let lines = &self.lines;
        let templates_start = section(lines, "#MolTemplates")?;
        let reactions = section(lines, "#Reactions")?;
        let pools = section(lines, "#counterArrays.bindPairList")?;
        if !(templates_start < reactions
            && reactions + 1 < self.molecules
            && self.observations < pools)
        {
            return Err("unexpected serial header order".into());
        }
        let [_, _, _, edits, transmissions, _] = fields(lines[reactions + 1])?;
        if edits != "0"
            || transmissions != "0"
            || lines[..templates_start].iter().any(|s| {
                s.split_whitespace()
                    .any(|s| matches!(s, "RX1" | "BR1" | "SA1" | "TX1"))
            })
        {
            return Err(
                "cannot edit archived population changes, compartments or tagged state".into(),
            );
        }
        let mut kinds = templates(lines, templates_start, reactions)?;
        let mol = molecules(
            &lines[self.molecules + 1..self.complexes],
            &mut kinds,
            selector,
        )?;
        let slots = Map::new(mol.iter().map(|p| !p.remove));
        let (groups, components) =
            complexes(&lines[self.complexes + 1..self.observations], &mol, &slots)?;
        let mut header = lines[..self.molecules]
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>();
        let count = |kind: &Kind<'_>| kind.count - kind.removed;
        let total = kinds.iter().map(count).sum::<usize>();
        if total == 0 {
            return Err("no explicit molecules would remain".into());
        }
        let units = kinds
            .iter()
            .map(|t| count(t) * (1 + t.sites))
            .sum::<usize>();
        let lipids = kinds.iter().filter(|t| t.lipid).map(count).sum::<usize>();
        for (field, n) in [
            ("numComplexs", total),
            ("numTotalUnits", units),
            ("numLipids", lipids),
        ] {
            let row = header[..templates_start]
                .iter_mut()
                .find(|row| {
                    row.split_once('=')
                        .is_some_and(|(key, _)| key.trim() == field)
                })
                .ok_or("missing population count")?;
            *row = format!("{field} = {n}\n");
        }
        header[templates_start + 1] = items(
            &kinds
                .iter()
                .map(|k| count(k).to_string())
                .collect::<Vec<_>>(),
        );
        for kind in &kinds {
            let [_, mass, radius] = fields(lines[kind.copies_row])?;
            header[kind.copies_row] = format!("{} {mass} {radius}\n", count(kind));
            header[kind.monomers_row] = slots.mapped(lines[kind.monomers_row])?;
        }
        let mut body = lines[self.molecules].to_string() + &slots.header();
        for p in mol.iter().filter(|p| !p.remove) {
            body += &rewrite_particle(p, &slots, &groups)?;
        }
        body += "0\n";
        body += lines[self.complexes];
        body += &groups.header();
        body += &components;
        body += "0\n";
        let mut edited = header.concat() + &body;
        edited += &lines[self.observations..=pools].concat();
        edited += &rewrite_pools(&lines[pools + 1..], &slots)?;
        Ok(vec![
            ("Original_ReducedMolecule.dat", slots.table()),
            ("Original_thenReducedComplex.dat", groups.table()),
            ("UPDATED_RENUM_cleancrds.dat", body),
            ("new_restart.inp", edited),
        ])
    }
}

pub(super) fn run(args: &[String], out: &mut impl Write) -> Result<()> {
    let (selector, args) = match args {
        [opt, selector, rest @ ..] if opt == "--remove-free" => (Some(selector.as_str()), rest),
        _ => (None, args),
    };
    let [opt, dir, input] = args else {
        return Err(super::HELP.into());
    };
    if opt != "--out" {
        return Err(super::HELP.into());
    }
    let text = fs::read_to_string(input)?;
    let archive = Archive::parse(&text)?;
    let particles = &archive.lines[archive.molecules + 2..archive.complexes];
    let components = &archive.lines[archive.complexes + 2..archive.observations];
    let rows = components.len() - 1;
    let mut files = vec![
        ("crds.inp", particles.concat()),
        ("complex1.inp", components.concat()),
        ("complex.inp", components[..rows].concat()),
    ];
    if let Some(selector) = selector {
        files.extend(archive.edit(selector)?)
    }
    let dir = Path::new(dir);
    fs::create_dir_all(dir)?;
    for (name, _) in &files {
        if dir.join(name).try_exists()? {
            return Err(format!("{} already exists", dir.join(name).display()).into());
        }
    }
    for (name, text) in files {
        fs::File::create_new(dir.join(name))?.write_all(text.as_bytes())?;
    }
    writeln!(out, "{rows}")?;
    Ok(())
}
