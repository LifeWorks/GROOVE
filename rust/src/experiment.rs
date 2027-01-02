//! Frozen, independent parameter studies. An experiment owns selection and
//! provenance. Editing, simulation and sample moments stay in their original modules.
mod bundle;
mod compare;
#[cfg(test)]
mod controls;
mod design;
pub use compare::{Group, Observation, Point, Report, Review, Selection};
mod execute;
mod export;
mod history;
mod review;
mod trajectory;
use crate::{archive::J, Result};
pub use design::{Change, Condition, Plan};
pub use execute::{Action, Execution};
pub use history::{Attempt, Task};
use std::{fs, io::Write, path::Path};
pub use trajectory::{Segment, Trace};

fn object<const N: usize>(entries: [(&str, J); N]) -> J {
    J::Object(
        entries
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

fn string(value: impl ToString) -> J {
    J::Str(value.to_string())
}
fn integer(value: usize) -> J {
    J::Int(value as i128)
}
fn parse(text: &str) -> Result<J> {
    J::parse(text).map_err(|e| e.replace("JSON restart", "experiment JSON"))
}
fn identity(value: &J) -> String {
    format!("{:016x}", crate::checksum(value.to_string().as_bytes()))
}
fn create(path: &Path, data: &str) -> Result<()> {
    let write = || {
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?;
        writeln!(f, "{}", data.trim_end())?;
        f.sync_all()
    };
    write()
        .map_err(|e: std::io::Error| format!("{}: choose a new destination ({e})", path.display()))
}
fn checked<'a>(node: &'a J, allowed: &[&str]) -> Result<&'a std::collections::BTreeMap<String, J>> {
    let fields = node.fields()?;
    if let Some(key) = fields.keys().find(|k| !allowed.contains(&k.as_str())) {
        return Err(format!("unknown experiment field {key:?}"));
    }
    Ok(fields)
}
fn label(value: &str) -> Result<String> {
    if value.trim() != value || value.is_empty() || value.chars().any(char::is_control) {
        return Err(format!(
            "expected a nonempty, single-line label, got {value:?}"
        ));
    }
    Ok(value.to_owned())
}
fn message(error: std::io::Error) -> String {
    error.to_string()
}
