//! Operations on unsaved text. The target path determines template lookup.
use super::{
    io, molecule, read, save, validate_mol, Document, InputOptions, Inventory, Model, Result,
};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
};

thread_local! {
    static NOTES: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

/// Keep console diagnostics for all ordinary loads. Only a scoped draft
/// check captures warnings, and only on the requesting worker.
pub(crate) fn warning(message: String) {
    NOTES.with_borrow_mut(|sink| match sink {
        Some(lines) => lines.push(message),
        None => eprintln!("{message}"),
    });
}

struct Capture(Option<Vec<String>>);
impl Drop for Capture {
    fn drop(&mut self) {
        NOTES.set(self.0.take());
    }
}

#[derive(Clone, Debug)]
pub struct Check {
    pub types: usize,
    pub reactions: usize,
    pub last_step: Option<u64>,
    pub step_us: Option<f64>,
    pub notes: Vec<String>,
}

pub fn check_draft(path: &Path, text: &str, optimized: bool) -> Result<Check> {
    let _guard = Capture(NOTES.replace(Some(Vec::new())));
    if molecule(path)? {
        validate_mol(text)?;
        return Ok(Check {
            types: 1,
            reactions: 0,
            last_step: None,
            step_us: None,
            notes: NOTES.take().unwrap_or_default(),
        });
    }
    let mut doc = Document::parse(text)?;
    let types = doc.molecule_count();
    let reactions = doc.reaction_count();
    doc.expand_free_changes(optimized)?;
    let options = InputOptions {
        optimized,
        ..Default::default()
    };
    let model = Model::compile_resolved(path, text.to_owned(), doc, &options, None)?;
    let mut notes = NOTES.take().unwrap_or_default();
    notes.extend(model.compatibility_notes());
    Ok(Check {
        types,
        reactions,
        last_step: Some(model.last_iteration()),
        step_us: Some(model.dt),
        notes,
    })
}

/// Select the exact occurrence, even for repeated reaction fields. Reparse
/// the current text so that a previous edit cannot invalidate field offsets.
pub fn replace_value(text: &str, mol: bool, line: usize, value: &str) -> Result<String> {
    let value = value.trim();
    if value.is_empty() || value.contains(['\r', '\n', '#']) {
        return Err(format!(
            "line {line}: enter a nonempty single-line value without comments"
        ));
    }
    let inventory = Inventory::parse(text, mol)?;
    let field = inventory
        .fields
        .iter()
        .find(|f| f.line == line)
        .ok_or_else(|| format!("line {line}: select an editable value"))?;
    let mut lines = text
        .split_inclusive('\n')
        .map(str::to_owned)
        .collect::<Vec<_>>();
    field.replace(&mut lines, value);
    Ok(lines.concat())
}

/// A new path never replaces any file. None is an explicit, previously
/// confirmed update. Keep a unique sibling backup and reject stale edits.
pub fn save_draft(
    source: &Path,
    destination: Option<&Path>,
    original: &str,
    draft: &str,
    optimized: bool,
) -> Result<Option<PathBuf>> {
    let source = source.canonicalize().map_err(io)?;
    if read(&source)? != original {
        return Err("Input changed on disk. Reload before saving.".into());
    }
    let target = destination.unwrap_or(&source);
    if molecule(&source)? != molecule(target)? {
        return Err("Keep the original .inp or .mol extension.".into());
    }
    if destination.is_some() && target.try_exists().map_err(io)? {
        return Err(format!(
            "{} already exists. Choose an unused path or confirm replacement of the open file.",
            target.display()
        ));
    }
    check_draft(target, draft, optimized)?;
    let mut backup = None;
    if destination.is_none() {
        let mut i = 1;
        loop {
            let mut name = source.file_name().ok_or("Expected a file")?.to_owned();
            name.push(format!(".groove-{i}.bak"));
            let p = source.with_file_name(name);
            if !p.try_exists().map_err(io)? {
                save(&source, &p, false, original, original)?;
                backup = Some(p);
                break;
            }
            i += 1;
        }
    }
    save(&source, target, destination.is_none(), original, draft)?;
    Ok(backup)
}
