//! Lossless editing of existing NERDSS files. The editor records the
//! spelling of each field and delegates simulation checks to the input parser.
use super::{Document, InputOptions, Model, Template};
use crate::{read, Result};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    sync::atomic::{AtomicUsize, Ordering},
};

mod changes;
mod draft;
mod project;
pub use changes::{Edit, Scope};
pub(crate) use draft::warning;
pub use draft::{check_draft, replace_value, save_draft, Check};
pub use project::{Geometry, ModelProject, SiteGeometry};

#[derive(Debug)]
pub struct Field {
    pub line: usize,
    pub section: String,
    pub reaction: Option<String>,
    pub name: String,
    pub value: String,
    start: usize,
}

#[derive(Debug)]
pub struct Inventory {
    pub fields: Vec<Field>,
    pub molecule: bool,
    pub reactions: Vec<String>,
}

fn molecule(path: &Path) -> Result<bool> {
    match path
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("mol") => Ok(true),
        Some("inp") => Ok(false),
        _ => Err(format!("{}: use an .inp or .mol file", path.display())),
    }
}

fn compact(text: &str) -> String {
    text.split_whitespace().collect()
}

impl Inventory {
    pub fn read(path: &Path) -> Result<Self> {
        Self::parse(&read(path)?, molecule(path)?)
    }

    /// Keep field order and line numbers, even for repeated state declarations.
    pub fn parse(text: &str, molecule: bool) -> Result<Self> {
        let mut section = if molecule {
            "template".to_owned()
        } else {
            String::new()
        };
        let mut reaction = None;
        let mut reactions = Vec::new();
        let mut fields = Vec::new();
        let mut coordinates = false;
        for (index, line) in text.lines().enumerate() {
            let code = line.split('#').next().unwrap().trim();
            if code.is_empty() {
                continue;
            }
            let normalized = compact(code).to_ascii_lowercase();
            if !molecule {
                if section.is_empty() {
                    section = normalized
                        .strip_prefix("start")
                        .ok_or_else(|| format!("line {}: expected a section", index + 1))?
                        .to_string();
                    continue;
                }
                if normalized == format!("end{section}") {
                    section.clear();
                    reaction = None;
                    continue;
                }
                if section == "reactions"
                    && (normalized.contains("->")
                        || normalized.contains("=>")
                        || normalized.contains("<-"))
                {
                    reaction = Some(code.to_owned());
                    reactions.push(code.to_owned());
                    continue;
                }
            }
            let pair = if molecule && !code.contains('=') {
                let mut words = code.split_whitespace();
                let is_coord = words.clone().count() == 4;
                if words.next().is_some_and(|w| w.eq_ignore_ascii_case("COM")) {
                    coordinates = true;
                }
                if !coordinates || !is_coord {
                    continue;
                }
                code.split_once(char::is_whitespace)
            } else {
                let separator = if section == "molecules" { ':' } else { '=' };
                code.split_once(separator)
            };
            if let Some((name, rest)) = pair {
                let value = rest.trim();
                let end = line.len() - line.trim_start().len() + code.len();
                let label = if molecule && !code.contains('=') {
                    "sites"
                } else {
                    &section
                };
                fields.push(Field {
                    line: index + 1,
                    section: label.to_owned(),
                    reaction: reaction.clone(),
                    name: name.trim().to_owned(),
                    value: value.to_owned(),
                    start: end - value.len(),
                });
            }
        }
        if !molecule && !section.is_empty() {
            return Err(format!("missing end {section}"));
        }
        Ok(Self {
            fields,
            molecule,
            reactions,
        })
    }
}

fn validate_mol(text: &str) -> Result<Template> {
    let inventory = Inventory::parse(text, true)?;
    let name = inventory
        .fields
        .iter()
        .find(|f| f.name.eq_ignore_ascii_case("name"))
        .ok_or("missing Name")?;
    Template::parse(
        name.value.clone(),
        "1",
        text,
        true,
        true,
        Default::default(),
        None,
    )
}

/// Verify the edited deck in place, resolving files relative to its destination.
/// Only an explicitly requested 1.4 profile can change the input dialect.
fn validate_deck(path: &Path, text: &str, optimized: bool) -> Result<()> {
    let mut doc = Document::parse(text)?;
    doc.expand_free_changes(optimized)?;
    let options = InputOptions {
        optimized,
        ..Default::default()
    };
    Model::compile_resolved(path, text.to_owned(), doc, &options, None)?;
    Ok(())
}

/// Create a sibling copy by default at the caller's explicit destination.
/// Passing None requests replacement of the source after successful validation.
pub fn edit(
    source: &Path,
    destination: Option<&Path>,
    edits: &[Edit],
    optimized: bool,
) -> Result<()> {
    let mol = molecule(source)?;
    let physical = source
        .canonicalize()
        .map_err(|e| format!("{}: {e}", source.display()))?;
    let target = destination.unwrap_or(&physical);
    if destination.is_some() && (molecule(target)? != mol || target.try_exists().map_err(io)?) {
        return Err(format!(
            "{}: choose an unused destination of the same type",
            target.display()
        ));
    }
    let original = read(source)?;
    let data = Inventory::parse(&original, mol)?;
    let result = data.changed(&original, edits)?;
    if mol {
        validate_mol(&result)?;
    } else {
        validate_deck(target, &result, optimized)?;
    }
    save(&physical, target, destination.is_none(), &original, &result)
}

fn io(e: std::io::Error) -> String {
    e.to_string()
}

fn save(source: &Path, target: &Path, replace: bool, original: &str, result: &str) -> Result<()> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let tmp = target.with_file_name(format!(".groove-edit-{}-{id}", std::process::id()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(io)?;
    let saved = (|| {
        file.write_all(result.as_bytes()).map_err(io)?;
        file.set_permissions(fs::metadata(source).map_err(io)?.permissions())
            .map_err(io)?;
        file.sync_all().map_err(io)?;
        if replace {
            if read(source)? != original {
                return Err("input changed during edit, reload and retry".into());
            }
            fs::rename(&tmp, target).map_err(io)
        } else {
            fs::hard_link(&tmp, target).map_err(io)
        }
    })();
    if !replace || saved.is_err() {
        let _ = fs::remove_file(tmp);
    }
    saved
}
