//! Portable, source-preserving input projects. Validation and edits work on the
//! snapshot alone. Only capture reads model files and only export materializes them.
use super::{validate_mol, Document, Edit, Inventory, Model, Template};
use crate::{archive::J, coordinates::validate_centers, read, Result};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

const FORMAT: &str = "groove-model/1";
type Files = BTreeMap<String, String>;

#[derive(Debug, Clone, PartialEq)]
pub struct SiteGeometry {
    pub name: String,
    /// Offset in nm in the template's local coordinate system.
    pub offset: [f64; 3],
    pub states: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Geometry {
    /// The resolved member path inside a snapshot, absent for standalone text.
    pub file: Option<String>,
    pub name: String,
    pub copies: usize,
    pub sites: Vec<SiteGeometry>,
    /// Template edges only. Index 0 is COM, sites start at 1.
    pub bonds: Vec<[usize; 2]>,
}

impl Geometry {
    /// A single molecule, using exactly the editor's standalone template check.
    pub fn from_mol(text: &str) -> Result<Self> {
        Ok(Self::from_template(&validate_mol(text)?))
    }
    fn from_template(t: &Template) -> Self {
        Self {
            file: None,
            name: t.name.clone(),
            copies: t.copies,
            sites: t
                .sites
                .iter()
                .map(|s| SiteGeometry {
                    name: s.name.clone(),
                    offset: s.offset,
                    states: s.states.clone(),
                })
                .collect(),
            bonds: t.bonds.clone(),
        }
    }
}

/// Validated source snapshot, independent of the original project's location.
#[derive(Debug, Clone)]
pub struct ModelProject {
    input: String,
    coordinates: Option<String>,
    optimized: bool,
    files: Files,
    geometry: Vec<Geometry>,
    last: u64,
    step_us: f64,
    reactions: usize,
    count_columns: Vec<String>,
}

fn filename(path: &Path) -> Result<String> {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(str::to_owned)
        .ok_or_else(|| format!("{}: expected a UTF-8 file name", path.display()))
}

// The input keeps its spelling (including ./). The manifest uses portable,
// relative components. Refuse references outside the input folder.
fn relative(path: &Path) -> Result<String> {
    let raw = path.to_str().ok_or("expected a UTF-8 model path")?;
    let mut parts = Vec::new();
    for part in raw.split('/') {
        if part == "." {
            continue;
        }
        let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        if part.is_empty()
            || part.ends_with(['.', ' '])
            || part.contains(['\\', ':', '"', '*', '?', '<', '>', '|'])
            || part.chars().any(char::is_control)
            || matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (stem.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.ends_with(|c: char| c.is_ascii_digit()))
        {
            return Err(format!(
                "non-portable model path {raw:?}. Use relative files under the input folder"
            ));
        }
        parts.push(part);
    }
    if parts.is_empty() || raw.ends_with("/.") {
        return Err(format!("expected a model file, got {raw:?}"));
    }
    Ok(parts.join("/"))
}

struct Layout {
    doc: Document,
    paths: Files,
    members: BTreeSet<String>,
}

impl Layout {
    fn new(input: &str, text: &str, coords: Option<&str>) -> Result<Self> {
        let path = Path::new(input);
        if input.contains('/') || super::molecule(path)? {
            return Err("choose a single .inp file as the model root".into());
        }
        if coords.is_some_and(|c| c.contains('/')) {
            return Err("use a file name for initial coordinates".into());
        }
        let mut doc = Document::parse(text)?;
        doc.resolve(path, &Default::default())?;
        let paths = doc
            .mol_files
            .iter()
            .map(|(name, p)| Ok((name.clone(), relative(p)?)))
            .collect::<Result<Files>>()?;
        let mut members = BTreeSet::new();
        let mut names = BTreeSet::new();
        for item in std::iter::once(input)
            .chain(coords)
            .chain(paths.values().map(String::as_str))
        {
            if relative(Path::new(item))? != item || !names.insert(item.to_lowercase()) {
                return Err(format!("conflicting model path {item:?}"));
            }
            members.insert(item.to_string());
        }
        for item in &names {
            if item
                .match_indices('/')
                .any(|(end, _)| names.contains(&item[..end]))
            {
                return Err(format!("file and directory conflict at {item}"));
            }
        }
        Ok(Self {
            doc,
            paths,
            members,
        })
    }
}

impl ModelProject {
    /// Read the input, the templates it actually names, and optionally initial centers.
    pub fn capture(input: &Path, coordinates: Option<&Path>, optimized: bool) -> Result<Self> {
        Self::from_draft(input, read(input)?, coordinates, optimized)
    }

    /// Capture an unsaved input draft. Template paths are relative to its directory.
    pub fn from_draft(
        path: &Path,
        text: String,
        coordinates: Option<&Path>,
        optimized: bool,
    ) -> Result<Self> {
        let input = filename(path)?;
        let coords = coordinates.map(filename).transpose()?;
        let layout = Layout::new(&input, &text, coords.as_deref())?;
        let mut files = Files::new();
        for member in layout.paths.values() {
            files.insert(member.clone(), read(&path.with_file_name(member))?);
        }
        if let (Some(name), Some(file)) = (&coords, coordinates) {
            files.insert(name.clone(), read(file)?);
        }
        files.insert(input.clone(), text);
        Self::checked(input, coords, optimized, files, layout)
    }

    fn checked(
        input: String,
        coordinates: Option<String>,
        optimized: bool,
        files: Files,
        layout: Layout,
    ) -> Result<Self> {
        let Layout {
            mut doc,
            paths,
            members,
        } = layout;
        if files.keys().ne(members.iter()) {
            let present = files.keys().cloned().collect();
            return Err(format!(
                "invalid project members. Missing {:?}, unexpected {:?}",
                members.difference(&present).collect::<Vec<_>>(),
                present.difference(&members).collect::<Vec<_>>()
            ));
        }
        let reactions = doc.reaction_count();
        doc.expand_free_changes(optimized)?;
        let mut model =
            Model::compile_with_templates(files[&input].clone(), doc, optimized, |name| {
                let key = paths
                    .get(name)
                    .ok_or_else(|| format!("missing template {name}"))?;
                Ok((key.clone(), files[key].clone()))
            })?;
        model.align_restart();
        if let Some(name) = &coordinates {
            validate_centers(&model, Path::new(name), &files[name])?;
        }
        // Keep the solver's actual output schema with the validated snapshot.
        // This derived field does not alter the portable model format.
        let mut header = Vec::new();
        model.header(&mut header).map_err(|e| e.to_string())?;
        let count_columns = std::str::from_utf8(&header)
            .map_err(|e| e.to_string())?
            .trim_end_matches('\n')
            .split(',')
            .skip(1)
            .map(String::from)
            .collect();
        Ok(Self {
            count_columns,
            input,
            coordinates,
            optimized,
            files,
            reactions,
            geometry: model
                .templates
                .iter()
                .map(|t| Geometry {
                    file: paths.get(&t.name).cloned(),
                    ..Geometry::from_template(t)
                })
                .collect(),
            last: model.last_iteration(),
            step_us: model.dt,
        })
    }

    pub fn input(&self) -> &str {
        &self.input
    }
    pub fn coordinates(&self) -> Option<&str> {
        self.coordinates.as_deref()
    }
    pub fn optimized(&self) -> bool {
        self.optimized
    }
    pub fn files(&self) -> &BTreeMap<String, String> {
        &self.files
    }
    pub fn geometry(&self) -> &[Geometry] {
        &self.geometry
    }
    pub fn last_iteration(&self) -> u64 {
        self.last
    }
    pub fn step_us(&self) -> f64 {
        self.step_us
    }
    /// Labels from the same header writer used for copy_numbers_time.dat.
    pub fn count_columns(&self) -> &[String] {
        &self.count_columns
    }
    pub fn reaction_count(&self) -> usize {
        self.reactions
    }

    pub fn inventory(&self, member: &str) -> Result<Inventory> {
        if Some(member) == self.coordinates() {
            return Err("coordinate files are not editable model fields".into());
        }
        let text = self
            .files
            .get(member)
            .ok_or_else(|| format!("no model file {member:?}"))?;
        Inventory::parse(text, member != self.input)
    }

    /// Return a checked copy. On failure the previous snapshot remains usable.
    pub fn edited(&self, member: &str, edits: &[Edit]) -> Result<Self> {
        let view = self.inventory(member)?;
        let text = view.changed(&self.files[member], edits)?;
        self.with_text(member, text)
    }
    pub fn with_text(&self, member: &str, text: String) -> Result<Self> {
        let mut files = self.files.clone();
        *files
            .get_mut(member)
            .ok_or_else(|| format!("no project file {member:?}"))? = text;
        let layout = Layout::new(&self.input, &files[&self.input], self.coordinates())?;
        Self::checked(
            self.input.clone(),
            self.coordinates.clone(),
            self.optimized,
            files,
            layout,
        )
    }

    pub fn to_json(&self) -> String {
        let entries = self
            .files
            .iter()
            .map(|(name, raw)| (name.clone(), J::Str(raw.clone())))
            .collect();
        let data = J::Object(BTreeMap::from([
            ("format".into(), J::Str(FORMAT.into())),
            ("input".into(), J::Str(self.input.clone())),
            (
                "coordinates".into(),
                self.coordinates.clone().map_or(J::Null, J::Str),
            ),
            ("optimized".into(), J::Bool(self.optimized)),
            ("files".into(), J::Object(entries)),
        ]));
        format!("{data}\n")
    }

    /// Resolve every reference from JSON alone, even if the original directory exists.
    pub fn from_json(text: &str) -> Result<Self> {
        let doc = J::parse(text).map_err(|e| e.replace("JSON restart", "model JSON"))?;
        if doc.fields()?.get("format") != Some(&J::Str(FORMAT.into())) {
            return Err(format!("expected {FORMAT} JSON. Use Load system for ioNERDSS records or Restart for saved runs."));
        }
        if doc.fields()?.len() != 5 {
            return Err("unexpected or missing project field".into());
        }
        let input = doc.get("input")?.string()?.to_owned();
        let coordinates = match doc.get("coordinates")? {
            J::Null => None,
            name => Some(name.string()?.to_owned()),
        };
        let optimized = doc.get("optimized")?.flag()?;
        let files = doc
            .get("files")?
            .fields()?
            .iter()
            .map(|(name, value)| Ok((name.clone(), value.string()?.to_owned())))
            .collect::<Result<Files>>()?;
        let raw = files
            .get(&input)
            .ok_or_else(|| format!("missing input {input:?}"))?;
        let layout = Layout::new(&input, raw, coordinates.as_deref())?;
        Self::checked(input, coordinates, optimized, files, layout)
    }

    pub fn open(path: &Path) -> Result<Self> {
        Self::from_json(&read(path)?).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if !path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("json"))
        {
            return Err("choose a new .json file for the project".into());
        }
        write_new(path, &self.to_json())
    }

    /// Export to a fresh directory. Write the input last, so an incomplete
    /// export cannot look like a runnable project.
    pub fn export(&self, dir: &Path) -> Result<PathBuf> {
        fs::create_dir(dir)
            .map_err(|e| format!("{}: choose a new directory ({e})", dir.display()))?;
        for (name, raw) in &self.files {
            if name == &self.input {
                continue;
            }
            let path = dir.join(name);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
            }
            write_new(&path, raw)?;
        }
        let path = dir.join(&self.input);
        write_new(&path, &self.files[&self.input])?;
        Ok(path)
    }
}

fn write_new(path: &Path, text: &str) -> Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("{}: choose a new file ({e})", path.display()))?;
    file.write_all(text.as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|e| format!("{}: {e}", path.display()))
}
