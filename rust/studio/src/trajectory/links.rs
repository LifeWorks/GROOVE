//! Use explicit evidence at the selected step only. Neither closeness nor
//! membership in one PDB component proves a particular site pair.
use super::study::load_model;
use crate::task::{Result, check, io};
use nerdss_rs::analysis::motion::{Checkpoint, Format, Frame, Point};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    path::Path,
    sync::atomic::AtomicBool,
};

#[derive(Clone, Debug)]
pub struct Link {
    pub a: [usize; 2],
    pub b: [usize; 2],
    pub label: String,
}
#[derive(Debug)]
pub struct Details {
    pub groups: Vec<Option<usize>>,
    pub sizes: Vec<usize>,
    pub links: Vec<Link>,
    pub bond_data_recorded: bool,
    pub ids: Vec<Option<u64>>,
    pub states: Vec<Vec<String>>,
    pub evidence: String,
    pub warning: String,
}

type Key = (String, [i64; 3]);
struct Lookup<'a> {
    frame: &'a Frame,
    format: Format,
    rows: HashMap<Key, Option<usize>>,
}

impl<'a> Lookup<'a> {
    fn new(frame: &'a Frame, format: Format) -> Self {
        let mut map = Self {
            frame,
            format,
            rows: HashMap::new(),
        };
        for (i, m) in frame.molecules.iter().enumerate() {
            let key = map.key(&m.name, m.center);
            map.rows
                .entry(key)
                .and_modify(|v| *v = None)
                .or_insert(Some(i));
        }
        map
    }
    // Match the written precision (PDB coordinates at the box corner
    // have one decimal, centered XYZ coordinates have six). For ambiguous
    // rows an index cannot be assigned honestly, even for equal types.
    fn key(&self, name: &str, mut p: Point) -> Key {
        let scale = match self.format {
            Format::Pdb => {
                for (x, d) in p.iter_mut().zip(self.frame.cell.lengths) {
                    *x += d * 0.5;
                }
                10.
            }
            Format::Xyz => 1_000_000.,
        };
        (
            name.to_owned(),
            p.map(|x| (x * scale).round_ties_even() as i64),
        )
    }
    fn locate(&self, name: &str, p: Point) -> Result<usize> {
        match self.rows.get(&self.key(name, p)) {
            Some(Some(row)) => Ok(*row),
            Some(None) => Err(format!(
                "Multiple {name} centers share this saved coordinate."
            )),
            None => Err(format!("Missing {name} center at the recorded precision.")),
        }
    }
}

impl Details {
    pub fn bond_label(&self, show: bool, drawn: usize) -> String {
        if !self.bond_data_recorded {
            "No bond data".into()
        } else if !show {
            "Bonds hidden".into()
        } else if drawn == 1 {
            "1 bond shown".into()
        } else {
            format!("{drawn} bonds shown")
        }
    }
    fn from_frame(f: &Frame) -> Self {
        let n = f.molecules.len();
        let known = f.molecules.iter().any(|m| m.group.is_some());
        Self {
            groups: f.molecules.iter().map(|m| m.group).collect(),
            sizes: vec![0; n],
            links: vec![],
            bond_data_recorded: false,
            ids: vec![None; n],
            states: vec![vec![]; n],
            evidence: if known {
                "PDB groups · no site pairs"
            } else {
                "No binding record"
            }
            .into(),
            warning: String::new(),
        }
    }
    pub fn read(
        frame: &Frame,
        format: Format,
        data: &Path,
        input: Option<&Path>,
        optimized: bool,
        stop: &AtomicBool,
    ) -> Result<Self> {
        let json = data.join(format!("COMPLEXES/{}.json", frame.step));
        let checkpoint = data.join("restart.rsdat");
        let mut result = Self::from_frame(frame);
        let mut errors = vec![];
        let mut lookup = None;
        if json.is_file() {
            check(stop)?;
            let read = || -> Result<Value> {
                serde_json::from_slice(&fs::read(&json).map_err(io)?).map_err(|e| e.to_string())
            };
            let index = lookup.get_or_insert_with(|| Lookup::new(frame, format));
            match read().and_then(|value| Self::complexes(index, &value, stop)) {
                Ok(d) => result = d,
                Err(e) => errors.push(format!("Skipped inconsistent COMPLEXES snapshot. {e}")),
            }
        }
        if let Some(input) = input
            && checkpoint.is_file()
        {
            check(stop)?;
            let mut merge = || -> Result<Self> {
                let model = load_model(input, optimized)?;
                let cp = Checkpoint::read(&model, &checkpoint).map_err(|e| e.to_string())?;
                if cp.step != frame.step {
                    return Err(format!(
                        "Checkpoint step {} differs from {}.",
                        cp.step, frame.step
                    ));
                }
                let index = lookup.get_or_insert_with(|| Lookup::new(frame, format));
                Self::checkpoint(index, cp, stop)
            };
            match merge() {
                Ok(d) if result.bond_data_recorded => {
                    if edges(&d) != edges(&result) {
                        errors.push(
                            "Checkpoint and complex links differ. Hiding site pairs and states."
                                .into(),
                        );
                        result = Self::from_frame(frame);
                    } else {
                        result.ids = d.ids;
                        result.states = d.states;
                        result.evidence = "COMPLEXES + checkpoint".into();
                    }
                }
                Ok(d) => result = d,
                Err(e) => errors.push(format!("No state labels from checkpoint. {e}")),
            }
        }
        check(stop)?;
        let mut counts = BTreeMap::new();
        for &g in result.groups.iter().flatten() {
            *counts.entry(g).or_insert(0) += 1;
        }
        for (i, g) in result.groups.iter().enumerate() {
            if let Some(g) = g {
                result.sizes[i] = counts[g]
            }
        }
        result.warning = errors.join(" ");
        Ok(result)
    }

    fn checkpoint(index: &Lookup<'_>, data: Checkpoint, stop: &AtomicBool) -> Result<Self> {
        let f = index.frame;
        if data.particles.len() != f.molecules.len() {
            return Err("Population differs from the saved frame.".into());
        }
        let mut d = Self::from_frame(f);
        let mut slots = BTreeMap::new();
        let mut owners = BTreeMap::new();
        for p in data.particles {
            check(stop)?;
            let i = index.locate(&p.name, p.center)?;
            if d.ids[i].replace(p.id).is_some() {
                return Err("Repeated particle row.".into());
            }
            slots.insert(p.id, i);
            let next = owners.len();
            d.groups[i] = Some(*owners.entry(p.group).or_insert(next));
            d.states[i] = p
                .states
                .into_iter()
                .map(|(name, v)| format!("{name}~{v}"))
                .collect();
        }
        validate_partition(f, &d.groups)?;
        for [a, b] in data.links {
            let i = *slots.get(&a.id).ok_or("Missing link origin.")?;
            let j = *slots.get(&b.id).ok_or("Missing link target.")?;
            if a.site >= f.molecules[i].sites.len() || b.site >= f.molecules[j].sites.len() {
                return Err("Missing saved site.".into());
            }
            d.links.push(Link {
                a: [i, a.site],
                b: [j, b.site],
                label: "checkpoint".into(),
            });
        }
        d.bond_data_recorded = true;
        d.evidence = "Native checkpoint".into();
        Ok(d)
    }

    fn complexes(index: &Lookup<'_>, value: &Value, stop: &AtomicBool) -> Result<Self> {
        let f = index.frame;
        let mut d = Self::from_frame(f);
        let mut members = BTreeSet::new();
        let mut used = BTreeSet::new();
        let groups = value.as_array().ok_or("Expected a component list.")?;
        let mut assigned = (0..f.molecules.len())
            .map(|i| Some(groups.len() + i))
            .collect::<Vec<_>>();
        for (group, complex) in groups.iter().enumerate() {
            check(stop)?;
            let names = complex["names"].as_array().ok_or("Missing names.")?;
            let coords = complex["coords"].as_array().ok_or("Missing coordinates.")?;
            if coords.len() != names.len() || names.is_empty() {
                return Err("Inconsistent component length.".into());
            }
            let mut local = vec![];
            for (name, pos) in names.iter().zip(coords) {
                let name = name.as_str().ok_or("Missing member name.")?;
                let v = serde_json::from_value::<Point>(pos.clone()).map_err(|e| e.to_string())?;
                if !v.iter().all(|x| x.is_finite()) {
                    return Err("Expected finite coordinates.".into());
                }
                let i = index.locate(name, f.cell.center(v))?;
                if !members.insert(i) {
                    return Err("Repeated component member.".into());
                }
                assigned[i] = Some(group);
                local.push(i);
            }
            let mut connected = vec![vec![]; local.len()];
            for bond in complex["bonds"].as_array().ok_or("Missing bond records.")? {
                let mut endpoint = |key: &str, site: &str| -> Result<(usize, [usize; 2])> {
                    let n = bond[key]
                        .as_u64()
                        .and_then(|v| usize::try_from(v).ok())
                        .ok_or("Missing local member number.")?;
                    let i = *local.get(n).ok_or("Unknown local member number.")?;
                    let s = bond[site].as_str().ok_or("Missing site name.")?;
                    let pos = f.molecules[i]
                        .sites
                        .iter()
                        .position(|(k, _)| k == s)
                        .ok_or_else(|| format!("Unknown site {s}."))?;
                    if !used.insert([i, pos]) {
                        return Err("Repeated bond endpoint.".into());
                    }
                    Ok((n, [i, pos]))
                };
                let (i, a) = endpoint("molindex1", "site1")?;
                let (j, b) = endpoint("molindex2", "site2")?;
                connected[i].push(j);
                connected[j].push(i);
                d.links.push(Link {
                    a,
                    b,
                    label: bond["type"].as_str().unwrap_or("saved").to_owned(),
                });
            }
            let mut pending = vec![0];
            let mut seen = vec![false; local.len()];
            while let Some(i) = pending.pop() {
                if !seen[i] {
                    seen[i] = true;
                    pending.extend(connected[i].iter().copied());
                }
            }
            if seen.contains(&false) {
                return Err("Disconnected component in snapshot.".into());
            }
        }
        validate_partition(f, &assigned)?;
        d.groups = assigned;
        d.bond_data_recorded = true;
        d.evidence = "COMPLEXES snapshot".into();
        Ok(d)
    }
}

fn edges(d: &Details) -> BTreeSet<[[usize; 2]; 2]> {
    d.links
        .iter()
        .map(|e| [e.a.min(e.b), e.a.max(e.b)])
        .collect()
}
fn validate_partition(f: &Frame, g: &[Option<usize>]) -> Result<()> {
    let mut left = BTreeMap::new();
    let mut right = BTreeMap::new();
    for (m, &new) in f.molecules.iter().zip(g) {
        if let (Some(a), Some(b)) = (m.group, new)
            && (left.insert(a, b).is_some_and(|x| x != b)
                || right.insert(b, a).is_some_and(|x| x != a))
        {
            return Err("PDB and annotated component memberships differ.".into());
        }
    }
    Ok(())
}
