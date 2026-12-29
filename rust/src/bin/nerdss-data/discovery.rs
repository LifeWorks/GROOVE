//! Discover simulation roots. The file order of each directory is also
//! the order used by the upstream loader for integer selections.
use super::{fs, PathBuf, Result, Write, HELP};
use crate::fields::{csv, json};
use std::path::Path;

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub path: PathBuf,
    pub id: String,
    /// Unique within this discovery root, including for repeated basenames.
    pub relative: String,
}

fn text(path: &Path) -> Result<&str> {
    path.to_str()
        .ok_or_else(|| format!("non-UTF-8 path: {}", path.display()).into())
}

/// Depth zero inspects only the given root. Do not walk through symlinks
/// or into DATA, which belongs to the containing simulation.
pub fn discover(root: &Path, max_depth: usize) -> Result<Vec<Run>> {
    discover_until(root, max_depth, || false)
}

/// The same directory and ordering contract as `discover`. A cancellation
/// is an error so partial discovery cannot be mistaken for all replicas.
pub fn discover_until(
    root: &Path,
    max_depth: usize,
    mut stopped: impl FnMut() -> bool,
) -> Result<Vec<Run>> {
    let mut pending = vec![(root.to_owned(), 0)];
    let mut results = Vec::new();
    while let Some((path, depth)) = pending.pop() {
        if stopped() {
            return Err("Discovery cancelled".into());
        }
        let entries = fs::read_dir(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut children = Vec::new();
        for entry in entries {
            if stopped() {
                return Err("Discovery cancelled".into());
            }
            let entry = entry?;
            if entry.file_name() == "DATA" && entry.path().is_dir() {
                let name = path.file_name().or_else(|| root.file_name());
                let id = match name {
                    Some(n) => text(Path::new(n))?.to_owned(),
                    None => path
                        .canonicalize()?
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("")
                        .to_owned(),
                };
                let relative = if path == root {
                    ".".to_owned()
                } else {
                    text(path.strip_prefix(root)?)?.to_owned()
                };
                results.push(Run {
                    path: path.clone(),
                    id,
                    relative,
                });
            } else if depth < max_depth && entry.file_type()?.is_dir() {
                children.push((entry.path(), depth + 1));
            }
        }
        pending.extend(children.into_iter().rev());
    }
    Ok(results)
}

pub(super) fn run(args: &[String], out: &mut impl Write) -> Result<()> {
    let (root, opts) = args.split_last().ok_or(HELP)?;
    if root.starts_with("--") {
        return Err("provide a directory to discover".into());
    }
    let mut depth = None;
    let mut as_json = false;
    let mut opts = opts.iter();
    while let Some(opt) = opts.next() {
        match opt.as_str() {
            "--depth" if depth.is_none() => depth = Some(opts.next().ok_or(HELP)?.parse()?),
            "--json" if !as_json => as_json = true,
            _ => return Err(format!("unexpected discover option: {opt}").into()),
        }
    }
    let runs = discover(Path::new(root), depth.unwrap_or(3))?;
    if as_json {
        write!(out, "[")?
    } else {
        writeln!(out, "index,id,relative,path")?
    }
    for (index, r) in runs.iter().enumerate() {
        let path = text(&r.path)?;
        if as_json {
            if index > 0 {
                write!(out, ",")?
            }
            write!(
                out,
                r#"{{"index":{index},"id":{},"relative":{},"path":{}}}"#,
                json(&r.id),
                json(&r.relative),
                json(path)
            )?;
        } else {
            writeln!(
                out,
                "{index},{},{},{}",
                csv(&r.id),
                csv(&r.relative),
                csv(path)
            )?;
        }
    }
    if as_json {
        writeln!(out, "]")?
    }
    Ok(())
}
