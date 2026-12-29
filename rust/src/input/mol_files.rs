//! Model-relative mappings and invocation-wide optional template directories.
use super::{Document, Result};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub(crate) enum MolSearch {
    #[default]
    BesideInput,
    Directory(PathBuf),
    Tree(PathBuf, BTreeMap<String, Vec<PathBuf>>),
}

impl MolSearch {
    pub(crate) fn new(root: &Path, recursive: bool) -> Result<Self> {
        if !root.is_dir() {
            return Err(format!(
                "expected a template directory at {}",
                root.display()
            ));
        }
        if !recursive {
            return Ok(Self::Directory(root.into()));
        }
        let mut index = BTreeMap::<String, Vec<PathBuf>>::new();
        let mut todo = vec![root.to_owned()];
        while let Some(dir) = todo.pop() {
            let entries = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            for entry in entries {
                let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
                let path = entry.path();
                let ty = entry
                    .file_type()
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if ty.is_dir() {
                    if !name.starts_with('.') {
                        todo.push(path);
                    }
                } else if let Some(stem) = name.strip_suffix(".mol") {
                    if !stem.is_empty() && path.is_file() {
                        index.entry(stem.into()).or_default().push(path);
                    }
                }
            }
        }
        for matches in index.values_mut() {
            matches.sort();
        }
        Ok(Self::Tree(root.into(), index))
    }

    fn locate(&self, input: &Path, name: &str) -> Result<PathBuf> {
        match self {
            Self::BesideInput => Ok(input.with_file_name(format!("{name}.mol"))),
            Self::Directory(root) => Ok(root.join(format!("{name}.mol"))),
            Self::Tree(root, index) => match index.get(name).map(Vec::as_slice) {
                Some([file]) => Ok(file.clone()),
                Some(files) => Err(format!(
                    "ambiguous {name}.mol under {}: {}. Select one in molFiles",
                    root.display(),
                    files
                        .iter()
                        .map(|p| p.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                )),
                None => Err(format!("no {name}.mol under {}", root.display())),
            },
        }
    }
}

impl Document {
    pub(super) fn map_file(&mut self, line: &str) -> Result<()> {
        let (name, file) = line.split_once('=').ok_or("expected molName = path")?;
        let name = name.trim();
        let file = file.trim();
        if !super::name_ok(name) || file.is_empty() {
            return Err("expected molName = path".into());
        }
        if self.mol_files.insert(name.into(), file.into()).is_some() {
            return Err(format!("duplicate molFiles entry for {name}"));
        }
        Ok(())
    }

    // Resolve once per declaration. The fingerprint uses input and template
    // contents, so relocating an unchanged directory does not invalidate it.
    pub(super) fn resolve(&mut self, path: &Path, search: &MolSearch) -> Result<()> {
        let parent = path.parent().unwrap_or(Path::new("."));
        let mut mapped = std::mem::take(&mut self.mol_files);
        for (name, _) in &self.molecules {
            let file = match mapped.remove(name) {
                Some(file) => parent.join(file),
                None => search.locate(path, name)?,
            };
            self.mol_files.insert(name.clone(), file);
        }
        for name in mapped.keys() {
            super::editor::warning(format!(
                "warning: {}: unused molFiles entry for {name}",
                path.display()
            ));
        }
        Ok(())
    }
}
