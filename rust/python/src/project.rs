//! Thin Python handle to the checked Rust snapshot. No temporary files or solver processes.
use super::{error, model::file_view};
use nerdss_rs::{
    editor::{Edit, Scope},
    ModelProject,
};
use pyo3::{
    prelude::*,
    types::{PyDict, PyList},
};
use std::{collections::BTreeMap, path::PathBuf};

/// An immutable model, its referenced templates and optional initial centers.
/// Pass an .inp file to the constructor, or use open() for a saved JSON snapshot.
#[pyclass(name = "ModelProject", module = "groove", frozen)]
pub(super) struct Project(ModelProject);

#[pymethods]
impl Project {
    #[new]
    #[pyo3(signature=(path, *, coordinates=None, optimized=false))]
    fn new(
        py: Python<'_>,
        path: PathBuf,
        coordinates: Option<PathBuf>,
        optimized: bool,
    ) -> PyResult<Self> {
        py.detach(|| ModelProject::capture(&path, coordinates.as_deref(), optimized))
            .map(Self)
            .map_err(error)
    }
    #[staticmethod]
    fn open(py: Python<'_>, path: PathBuf) -> PyResult<Self> {
        py.detach(|| ModelProject::open(&path))
            .map(Self)
            .map_err(error)
    }
    #[staticmethod]
    fn from_json(py: Python<'_>, text: String) -> PyResult<Self> {
        py.detach(|| ModelProject::from_json(&text))
            .map(Self)
            .map_err(error)
    }
    fn to_json(&self, py: Python<'_>) -> String {
        py.detach(|| self.0.to_json())
    }
    /// Save to a new .json file without modifying the input directory.
    fn save(&self, py: Python<'_>, path: PathBuf) -> PyResult<()> {
        py.detach(|| self.0.save(&path)).map_err(error)
    }
    /// Create a new directory. Returns the extracted .inp path.
    fn export(&self, py: Python<'_>, directory: PathBuf) -> PyResult<PathBuf> {
        py.detach(|| self.0.export(&directory)).map_err(error)
    }
    #[getter]
    fn files(&self) -> BTreeMap<String, String> {
        self.0.files().clone()
    }
    #[getter]
    fn input(&self) -> &str {
        self.0.input()
    }
    #[getter]
    fn coordinates(&self) -> Option<&str> {
        self.0.coordinates()
    }
    #[getter]
    fn optimized(&self) -> bool {
        self.0.optimized()
    }
    #[getter]
    fn last_iteration(&self) -> u64 {
        self.0.last_iteration()
    }
    #[getter]
    fn step_us(&self) -> f64 {
        self.0.step_us()
    }
    #[getter]
    fn reaction_count(&self) -> usize {
        self.0.reaction_count()
    }

    /// A copy of local template geometry in nm. Edge zero is COM.
    #[getter]
    fn geometry<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyList>> {
        let result = PyList::empty(py);
        for geom in self.0.geometry() {
            let row = PyDict::new(py);
            row.set_item("name", &geom.name)?;
            row.set_item("file", &geom.file)?;
            row.set_item("copies", geom.copies)?;
            row.set_item("bonds", geom.bonds.clone())?;
            let sites = PyList::empty(py);
            for site in &geom.sites {
                let value = PyDict::new(py);
                value.set_item("name", &site.name)?;
                value.set_item("offset_nm", site.offset)?;
                value.set_item("states", &site.states)?;
                sites.append(value)?;
            }
            row.set_item("sites", sites)?;
            result.append(row)?;
        }
        Ok(result)
    }
    #[pyo3(signature=(file=None))]
    fn inventory(&self, file: Option<&str>) -> PyResult<super::model::FileView> {
        self.0
            .inventory(file.unwrap_or(self.0.input()))
            .map(file_view)
            .map_err(error)
    }
    /// Validate and return a copy with one assignment. Supply a section or reaction to resolve duplicates.
    #[pyo3(signature=(name,value,*,file=None,section=None,reaction=None))]
    fn edit(
        &self,
        py: Python<'_>,
        name: String,
        value: String,
        file: Option<String>,
        section: Option<String>,
        reaction: Option<String>,
    ) -> PyResult<Self> {
        let scope = match (section, reaction) {
            (Some(s), None) => Scope::Section(s),
            (None, Some(r)) => Scope::Reaction(r),
            (None, None) => Scope::Unique,
            _ => return Err(error("choose either section or reaction")),
        };
        py.detach(|| {
            self.0.edited(
                file.as_deref().unwrap_or(self.0.input()),
                &[Edit::Set { name, scope, value }],
            )
        })
        .map(Self)
        .map_err(error)
    }
    /// Validate and return a copy with a replacement text file.
    fn with_text(&self, py: Python<'_>, file: String, text: String) -> PyResult<Self> {
        py.detach(|| self.0.with_text(&file, text))
            .map(Self)
            .map_err(error)
    }
    fn __repr__(&self) -> String {
        format!(
            "ModelProject({:?}, files={}, last_iteration={})",
            self.0.input(),
            self.0.files().len(),
            self.0.last_iteration()
        )
    }
}
