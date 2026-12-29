use super::error;
use nerdss_rs::batch::{self, Batch, Resume, Seeds};
use pyo3::{exceptions::PyFileNotFoundError, prelude::*};
use std::{collections::BTreeMap, path::PathBuf};

#[pyfunction(signature=(program=None,prefix=None,legacy=false))]
fn resolve(program: Option<PathBuf>, prefix: Option<PathBuf>, legacy: bool) -> PyResult<PathBuf> {
    batch::resolve(program.as_deref(), prefix.as_deref(), legacy)
        .map_err(PyFileNotFoundError::new_err)
}

#[pyfunction]
fn status(root: PathBuf) -> PyResult<Vec<String>> {
    batch::status(&root).map_err(error)
}

#[pyclass(get_all, set_all, module = "groove._native")]
#[derive(Default)]
struct Launch {
    input: Option<PathBuf>,
    coordinates: Option<PathBuf>,
    seed: Option<u32>,
    seeds: Option<Vec<u32>>,
    until: Option<u64>,
    optimized: bool,
    resume: Option<String>,
    prior: Option<String>,
    legacy: bool,
    environment: BTreeMap<String, String>,
}

#[pymethods]
impl Launch {
    #[new]
    fn new() -> Self {
        Self::default()
    }

    fn run(
        &self,
        py: Python<'_>,
        executable: PathBuf,
        output: PathBuf,
        indices: Vec<u32>,
        jobs: usize,
    ) -> PyResult<Vec<String>> {
        let mut b = Batch::new(executable, output);
        b.input = self.input.clone();
        b.coordinates = self.coordinates.clone();
        b.seeds = match (self.seed, &self.seeds) {
            (Some(_), Some(_)) => return Err(error("choose seed or seeds")),
            (Some(seed), None) => Seeds::First(seed),
            (None, Some(seeds)) => Seeds::Explicit(seeds.clone()),
            (None, None) => Seeds::ByIndex,
        };
        b.indices = indices;
        b.jobs = jobs;
        b.until = self.until;
        b.optimized = self.optimized;
        b.environment = self.environment.clone();
        b.resume = self.resume.as_ref().map(|name| Resume {
            from: self.prior.clone(),
            name: name.clone(),
            legacy: self.legacy,
        });
        py.detach(move || {
            let records = b.run().map_err(error)?;
            Ok(records.into_iter().map(|r| r.receipt).collect())
        })
    }
}

pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Launch>()?;
    m.add_function(wrap_pyfunction!(resolve, m)?)?;
    m.add_function(wrap_pyfunction!(status, m)?)?;
    Ok(())
}
