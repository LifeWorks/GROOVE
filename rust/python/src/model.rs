use super::error;
use nerdss_rs::editor::{self, Edit, Inventory, Scope};
use pyo3::{exceptions::PyFileNotFoundError, prelude::*};
use std::path::{Path, PathBuf};

type Field = (usize, String, Option<String>, String, String);
pub(super) type FileView = (Vec<String>, Vec<Field>);

fn check(path: &Path) -> PyResult<()> {
    if !path.is_file() {
        return Err(PyFileNotFoundError::new_err(format!(
            "no model file {}",
            path.display()
        )));
    }
    Ok(())
}

#[pyfunction]
fn inventory(path: PathBuf) -> PyResult<FileView> {
    check(&path)?;
    let view = Inventory::read(&path).map_err(error)?;
    Ok(file_view(view))
}

pub(super) fn file_view(view: Inventory) -> FileView {
    (
        view.reactions,
        view.fields
            .into_iter()
            .map(|f| (f.line, f.section, f.reaction, f.name, f.value))
            .collect(),
    )
}

#[pyfunction(signature=(path, *, optimized=false))]
fn check_model(py: Python<'_>, path: PathBuf, optimized: bool) -> PyResult<u64> {
    check(&path)?;
    py.detach(move || {
        let model = if optimized {
            nerdss_rs::Model::load_optimized(&path)
        } else {
            nerdss_rs::Model::load(&path)
        };
        model
            .map(|m| m.last_iteration())
            .map_err(|message| error(format!("{}: {message}", path.display())))
    })
}

type Assignment = (Option<String>, String, String);

#[pyfunction(signature=(path,edits,states,optimized=false,output=None))]
fn edit(
    py: Python<'_>,
    path: PathBuf,
    edits: Vec<Assignment>,
    states: Vec<(String, Vec<String>)>,
    optimized: bool,
    output: Option<PathBuf>,
) -> PyResult<()> {
    check(&path)?;
    let edits: Vec<_> = edits
        .into_iter()
        .map(|(reaction, name, value)| Edit::Set {
            scope: reaction.map_or(Scope::Unique, Scope::Reaction),
            name,
            value,
        })
        .chain(
            states
                .into_iter()
                .map(|(site, labels)| Edit::AddStates { site, labels }),
        )
        .collect();
    py.detach(move || editor::edit(&path, output.as_deref(), &edits, optimized).map_err(error))
}

pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(check_model, m)?)?;
    m.add_function(wrap_pyfunction!(inventory, m)?)?;
    m.add_function(wrap_pyfunction!(edit, m)?)?;
    Ok(())
}
