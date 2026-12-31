use super::{checked, create, identity, integer, label, object, parse, string, Result, J};
use crate::{
    batch::{self, Batch, Seeds},
    editor::{Edit, Scope},
    read, ModelProject,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

const FORMAT: &str = "groove-experiment/1";
const DESIGN: &str = "groove-design/1";

#[derive(Clone, Debug)]
pub struct Change {
    pub file: String,
    pub line: usize,
    pub field: String,
    pub section: String,
    pub reaction: Option<String>,
    pub before: String,
    pub value: String,
    pub unit: Option<&'static str>,
}
impl Change {
    fn json(&self) -> J {
        object([
            ("file", string(&self.file)),
            ("line", integer(self.line)),
            ("field", string(&self.field)),
            ("section", string(&self.section)),
            ("reaction", self.reaction.as_ref().map_or(J::Null, string)),
            ("before", string(&self.before)),
            ("value", string(&self.value)),
            ("unit", self.unit.map_or(J::Null, string)),
        ])
    }
}
#[derive(Clone, Debug)]
pub struct Condition {
    pub name: String,
    pub changes: Vec<Change>,
    pub seeds: Vec<u32>,
    pub model: ModelProject,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub(super) groups: Vec<Condition>,
    pub(super) baseline: usize,
    pub(super) jobs: usize,
    pub(super) until: u64,
    pub(super) column: String,
    pub(super) id: String,
    pub(super) document: J,
}

fn as_seed(x: &J) -> Result<u32> {
    u32::try_from(x.int()?).map_err(|_| "seeds must be integers from 0 through 4294967295".into())
}
fn allocate(design: &J, n: usize, saved: Option<&J>) -> Result<(&'static str, Vec<u32>)> {
    let fields = design.fields()?;
    let mut b = Batch::new(PathBuf::new(), PathBuf::new());
    b.indices = (1..=u32::try_from(n).map_err(|_| "too many experiment tasks")?).collect();
    let (strategy, seeds) = match (fields.get("seed"), fields.get("seeds")) {
        (Some(_), Some(_)) => return Err("choose seed or seeds, not both".into()),
        (Some(seed), None) => ("first", Seeds::First(as_seed(seed)?)),
        (None, Some(seeds)) => (
            "explicit",
            Seeds::Explicit(seeds.array()?.iter().map(as_seed).collect::<Result<_>>()?),
        ),
        (None, None) => {
            let seeds = if let Some(values) = saved {
                values.array()?.iter().map(as_seed).collect::<Result<_>>()?
            } else {
                // RandomState is independently seeded by the platform. Only the
                // frozen u32 values are passed to the existing solver.
                use std::hash::{BuildHasher, RandomState};
                let generator = RandomState::new();
                let mut seen = BTreeSet::new();
                (0u64..)
                    .map(|i| generator.hash_one(i) as u32)
                    .filter(|&v| v != 0 && seen.insert(v))
                    .take(n)
                    .collect()
            };
            ("automatic", Seeds::Explicit(seeds))
        }
    };
    b.seeds = seeds;
    let resolved = b
        .streams()?
        .into_iter()
        .map(|v| v.expect("fresh stream"))
        .collect();
    Ok((strategy, resolved))
}

type Edits = BTreeMap<String, Vec<Edit>>;

fn parameter_unit(file: &str, f: &crate::editor::Field) -> Result<Option<&'static str>> {
    let unit=match(f.section.as_str(),f.name.to_ascii_lowercase().as_str()){
        ("reactions","offratekb"|"offratemacro")=>Some("s^-1"),
        ("reactions","sigma")=>Some("nm"),
        ("reactions","loopcoopfactor")=>Some("1"),
        ("reactions","onrate3dka"|"onrate3dmacro")|("template","mass")=>None,
        _=>return Err(format!("unsupported study field {file}:{} {}. Choose an existing scalar reaction rate, sigma, loopCoopFactor or template mass",f.line,f.name)),
    };
    Ok(unit)
}

fn change(model: &ModelProject, target: &J, value: &J) -> Result<(Change, Edit)> {
    let fields = target.fields()?;
    let file = fields
        .get("file")
        .map(J::string)
        .transpose()?
        .unwrap_or(model.input());
    let name = target.get("field")?.string()?;
    let scope = match (fields.get("section"), fields.get("reaction")) {
        (Some(_), Some(_)) => return Err("choose section or reaction for a field".into()),
        (Some(s), None) => Scope::Section(s.string()?.into()),
        (None, Some(s)) => Scope::Reaction(s.string()?.into()),
        _ => Scope::Unique,
    };
    let inventory = model.inventory(file)?;
    let f = inventory.matching(&scope, name)?;
    let unit = parameter_unit(file, f)?;
    let before = finite(&f.value)?;
    let next = value.real()?;
    if next < 0. || (f.name.eq_ignore_ascii_case("sigma") && next == 0.) {
        return Err(format!("invalid {name} value {next}"));
    }
    let value = if before == next {
        f.value.clone()
    } else {
        value.to_string()
    };
    let change = Change {
        file: file.into(),
        line: f.line,
        field: f.name.clone(),
        section: f.section.clone(),
        reaction: f.reaction.clone(),
        before: f.value.clone(),
        value: value.clone(),
        unit,
    };
    Ok((
        change,
        Edit::Set {
            scope,
            name: name.into(),
            value,
        },
    ))
}

fn finite(raw: &str) -> Result<f64> {
    raw.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("expected a finite scalar, found {raw:?}"))
}

fn conditions(model: &ModelProject, design: &J) -> Result<Vec<Condition>> {
    let fields = design.fields()?;
    let mut groups = vec![];
    let mut names = BTreeSet::new();
    let mut signatures = BTreeSet::new();
    let mut add = |name: String, entries: Vec<(Change, Edit)>| -> Result<()> {
        label(&name)?;
        if !names.insert(name.clone()) {
            return Err(format!("duplicate condition name {name:?}"));
        }
        let mut edits = Edits::new();
        let mut signature = BTreeMap::new();
        let mut changes = vec![];
        for (c, e) in entries {
            if c.value == c.before {
                return Err(format!(
                    "{name}: unchanged {}. Use an empty edits list for the baseline",
                    c.field
                ));
            }
            let key = (c.file.clone(), c.line);
            let x = finite(&c.value)?;
            if signature
                .insert(key, if x == 0. { 0 } else { x.to_bits() })
                .is_some()
            {
                return Err(format!("{name}: conflicting edits for {}", c.field));
            }
            edits.entry(c.file.clone()).or_default().push(e);
            changes.push(c);
        }
        if !signatures.insert(signature) {
            return Err(format!("duplicate condition {name:?}"));
        }
        let mut variant = model.clone();
        for (file, items) in edits {
            variant = variant
                .edited(&file, &items)
                .map_err(|e| format!("{name}, {file}: {e}"))?;
        }
        groups.push(Condition {
            name,
            changes,
            seeds: vec![],
            model: variant,
        });
        Ok(())
    };
    match (fields.get("conditions"), fields.get("scan")) {
        (Some(list), None) => {
            for entry in list.array()? {
                checked(entry, &["name", "edits"])?;
                let edits = entry
                    .get("edits")?
                    .array()?
                    .iter()
                    .map(|edit| {
                        checked(edit, &["file", "section", "reaction", "field", "value"])?;
                        change(model, edit, edit.get("value")?)
                    })
                    .collect::<Result<_>>()?;
                add(entry.get("name")?.string()?.to_string(), edits)?;
            }
        }
        (None, Some(scan)) => {
            let spec = checked(
                scan,
                &["file", "section", "reaction", "field", "values", "names"],
            )?;
            let values = scan.get("values")?.array()?;
            let labels = spec.get("names").map(J::array).transpose()?;
            if labels.is_some_and(|v| v.len() != values.len()) {
                return Err("provide one name for each scan value".into());
            }
            for (i, value) in values.iter().enumerate() {
                let (c, e) = change(model, scan, value)?;
                let original = c.before == c.value;
                let name = if let Some(labels) = labels {
                    labels[i].string()?.to_owned()
                } else if original {
                    "baseline".into()
                } else {
                    format!("{}={value}", c.field)
                };
                add(name, if original { vec![] } else { vec![(c, e)] })?;
            }
        }
        _ => return Err("provide exactly one of scan or conditions".into()),
    }
    if groups.len() < 2 {
        return Err("include a baseline and at least one different condition".into());
    }
    Ok(groups)
}

impl Plan {
    /// Existing numeric parameters available to a form editor. The scope and
    /// model validation rules are identical to those of a hand-written design.
    pub fn scan_fields(model: &ModelProject) -> Result<Vec<Change>> {
        let mut candidates = vec![];
        for file in model
            .files()
            .keys()
            .filter(|s| Some(s.as_str()) != model.coordinates())
        {
            let inventory = model.inventory(file)?;
            for f in &inventory.fields {
                let Ok(unit) = parameter_unit(file, f) else {
                    continue;
                };
                let scope = f.reaction.as_ref().map_or_else(
                    || Scope::Section(f.section.clone()),
                    |eq| Scope::Reaction(eq.clone()),
                );
                if inventory.matching(&scope, &f.name).is_err() || finite(&f.value).is_err() {
                    continue;
                }
                candidates.push(Change {
                    file: file.clone(),
                    line: f.line,
                    field: f.name.clone(),
                    section: f.section.clone(),
                    reaction: f.reaction.clone(),
                    before: f.value.clone(),
                    value: f.value.clone(),
                    unit,
                });
            }
        }
        candidates.sort_by_key(|c| {
            (
                c.unit.is_none(),
                c.unit == Some("1"),
                c.file != model.input(),
            )
        });
        Ok(candidates)
    }

    /// Freeze a reviewed model with the same experiment settings as a design,
    /// without reopening the live files. Use the snapshot for every condition.
    pub fn from_model(model: ModelProject, settings: &str) -> Result<Self> {
        Self::build(model, parse(settings)?, None)
    }

    /// Open the exact CLI plan, a study folder, or a design for review in Studio.
    pub fn review(file: &Path) -> Result<Self> {
        if file.is_dir() {
            return Self::open(file);
        }
        let text = read(file)?;
        if parse(&text)?.get("format")?.string()? == DESIGN {
            Self::from_design(&text, file.parent().unwrap_or(Path::new(".")))
        } else {
            Self::load(&text)
        }
    }

    /// Resolve files relative to the design once. A frozen plan has no external model inputs.
    pub fn from_design(text: &str, base: &Path) -> Result<Self> {
        Self::prepare(text, base, None)
    }
    fn prepare(text: &str, base: &Path, saved: Option<&J>) -> Result<Self> {
        let mut doc = parse(text)?;
        if doc.get("format")?.string()? != DESIGN {
            return Err(format!("expected {DESIGN}"));
        }
        let path = |v: J| -> Result<PathBuf> {
            let p = Path::new(v.string()?);
            if p.is_absolute() || p.as_os_str().is_empty() {
                return Err("choose a relative model or coordinate file in the design".into());
            }
            Ok(base.join(p))
        };
        let fields = doc.fields_mut()?;
        fields.remove("format");
        let input = path(fields.remove("input").ok_or("missing input file")?)?;
        let coords = fields.remove("coordinates").map(path).transpose()?;
        let profile = fields.remove("optimized").map(|v| v.flag()).transpose()?;
        let model = if input
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("json"))
        {
            if coords.is_some() || profile.is_some() {
                return Err("a model snapshot already contains its coordinates and profile".into());
            }
            ModelProject::open(&input)?
        } else {
            ModelProject::capture(&input, coords.as_deref(), profile.unwrap_or(false))?
        };
        Self::build(model, doc, saved)
    }
    fn build(model: ModelProject, design: J, saved: Option<&J>) -> Result<Self> {
        let f = checked(
            &design,
            &[
                "column",
                "replicas",
                "jobs",
                "seed",
                "seeds",
                "until",
                "scan",
                "conditions",
                "baseline",
            ],
        )?;
        let column = label(design.get("column")?.string()?)?;
        if model
            .count_columns()
            .iter()
            .filter(|v| *v == &column)
            .count()
            != 1
        {
            return Err(format!(
                "missing or ambiguous count column {column:?}. Choose a unique heading from {}",
                model.count_columns().join(", ")
            ));
        }
        let replicas = design.get("replicas")?.count()?;
        let jobs = f.get("jobs").map(J::count).transpose()?.unwrap_or(1);
        let until = match f.get("until") {
            Some(x) => u64::try_from(x.int()?).map_err(|_| "invalid final step")?,
            None => model.last_iteration(),
        };
        if until > model.last_iteration() {
            return Err(format!(
                "until exceeds model endpoint {}",
                model.last_iteration()
            ));
        }
        let mut groups = conditions(&model, &design)?;
        if groups
            .iter()
            .any(|g| g.model.count_columns() != model.count_columns())
        {
            return Err("parameter edits must preserve the copy number header".into());
        }
        let baseline = groups
            .iter()
            .position(|g| g.changes.is_empty())
            .ok_or("include the unmodified baseline exactly once")?;
        if let Some(b) = f.get("baseline") {
            if b.string()? != groups[baseline].name {
                return Err("baseline must name the unmodified condition".into());
            }
        }
        let n = groups.len().checked_mul(replicas).ok_or("too many tasks")?;
        if jobs == 0 || jobs > n || replicas == 0 {
            return Err(
                "provide positive replicas and a job cap between one and the number of tasks"
                    .into(),
            );
        }
        let (strategy, seeds) = allocate(&design, n, saved)?;
        let mut summaries = vec![];
        for (index, (group, chunk)) in groups
            .iter_mut()
            .zip(seeds.chunks_exact(replicas))
            .enumerate()
        {
            group.seeds = chunk.to_vec();
            let tasks = chunk
                .iter()
                .enumerate()
                .map(|(r, &seed)| {
                    let task = Self::task_id(index, r);
                    object([
                        ("id", string(&task)),
                        ("seed", seed_json(seed)),
                        ("effective_seed", seed_json(batch::effective(seed))),
                        (
                            "initial_directory",
                            string(format!("tasks/{task}/attempt-1/{}", r + 1)),
                        ),
                    ])
                })
                .collect();
            let snapshot = parse(&group.model.to_json())?;
            summaries.push(object([
                ("name", string(&group.name)),
                ("model_id", string(identity(&snapshot))),
                ("baseline", J::Bool(index == baseline)),
                (
                    "changes",
                    J::Array(group.changes.iter().map(Change::json).collect()),
                ),
                ("tasks", J::Array(tasks)),
            ]));
        }
        let snapshot = parse(&model.to_json())?;
        let mut document = object([
            ("format", string(FORMAT)),
            ("model_id", string(identity(&snapshot))),
            ("model", snapshot),
            ("design", design),
            ("baseline", string(&groups[baseline].name)),
            ("column", string(&column)),
            ("jobs", integer(jobs)),
            ("replicas", integer(replicas)),
            ("until", J::Int(until.into())),
            ("task_count", integer(n)),
            ("seed_policy", string(strategy)),
            (
                "seeds",
                J::Array(seeds.into_iter().map(seed_json).collect()),
            ),
            ("conditions", J::Array(summaries)),
        ]);
        let id = identity(&document);
        document.set("id", string(&id))?;
        Ok(Self {
            groups,
            baseline,
            jobs,
            until,
            column,
            id,
            document,
        })
    }

    pub fn verify_design(&self, file: &Path) -> Result<()> {
        let candidate = Self::prepare(
            &read(file)?,
            file.parent().unwrap_or(Path::new(".")),
            Some(self.document.get("seeds")?),
        )?;
        if candidate.document != self.document {
            return Err("source or design differs from this snapshot. Freeze a new plan or use the saved snapshot explicitly".into());
        }
        Ok(())
    }
    pub fn load(text: &str) -> Result<Self> {
        let doc = parse(text)?;
        if doc.get("format")?.string()? != FORMAT {
            return Err(format!("expected {FORMAT}"));
        }
        let model = ModelProject::from_json(&doc.get("model")?.to_string())?;
        let plan = Self::build(model, doc.get("design")?.clone(), Some(doc.get("seeds")?))?;
        if plan.document != doc {
            return Err(
                "frozen plan changed. Recreate it from the design and review the new ID".into(),
            );
        }
        Ok(plan)
    }
    pub fn open(file: &Path) -> Result<Self> {
        let path = if file.is_dir() {
            file.join("plan.json")
        } else {
            file.to_owned()
        };
        Self::load(&read(&path)?).map_err(|e| format!("{}: {e}", path.display()))
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn conditions(&self) -> &[Condition] {
        &self.groups
    }
    pub fn baseline(&self) -> usize {
        self.baseline
    }
    pub fn column(&self) -> &str {
        &self.column
    }
    pub fn until(&self) -> u64 {
        self.until
    }
    pub fn jobs(&self) -> usize {
        self.jobs
    }
    pub fn task_id(group: usize, rep: usize) -> String {
        format!("c{:03}-r{:03}", group + 1, rep + 1)
    }
    pub fn json(&self) -> String {
        self.document.to_string()
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        create(path, &self.json())
    }
    pub fn preview(&self, dest: Option<&Path>) -> Result<String> {
        if let Some(path) = dest {
            if path.try_exists().map_err(super::message)? || path.is_symlink() {
                return Err(format!(
                    "{} already exists. Choose a fresh experiment directory or inspect its status",
                    path.display()
                ));
            }
            if !std::path::absolute(path)
                .map_err(super::message)?
                .parent()
                .is_some_and(Path::is_dir)
            {
                return Err(format!(
                    "create the parent of {} before launching",
                    path.display()
                ));
            }
        }
        let mut info = self.document.clone();
        info.fields_mut()?.remove("model");
        info.set("output", dest.map_or(J::Null, |d| string(d.display())))?;
        info.set("required_cores", integer(self.jobs))?;
        info.set(
            "source",
            string("frozen snapshot only. Use --check-source DESIGN to detect later edits."),
        )?;
        Ok(info.to_string())
    }
}
fn seed_json(v: u32) -> J {
    J::Int(v.into())
}
