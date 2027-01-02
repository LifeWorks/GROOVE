//! Typed Python translations of the shared GROOVE workflow library.
mod batch;
mod display;
mod events;
mod frames;
mod model;
mod project;
use nerdss_rs::analysis::{self, Composition, Histogram, Matrix};
use pyo3::{exceptions::PyValueError, prelude::*};
use std::path::PathBuf;

fn error(e: impl std::fmt::Display) -> PyErr {
    PyValueError::new_err(e.to_string())
}

/// Return one versioned Rust document without launching any processes.
#[pyfunction]
fn read_experiment(py: Python<'_>, path: PathBuf, kind: String, partial: bool) -> PyResult<String> {
    use nerdss_rs::experiment::{Plan, Selection};
    py.detach(move || {
        let plan = Plan::open(&path).map_err(error)?;
        match kind.as_str() {
            "plan" => Ok(plan.json()),
            "status" => plan.status_json(&path).map_err(error),
            "columns" => plan.columns_json(&path).map_err(error),
            "bundle" => plan.read_review(&path).map_err(error),
            "comparison" => plan
                .compare(&path, &Selection::All, partial)
                .map(|r| r.json())
                .map_err(error),
            _ => Err(error(
                "Expected plan, status, columns, comparison or bundle.",
            )),
        }
    })
}

/// Use the same reader lease, trajectory joins and multi-field moments as the CLI.
#[pyfunction(signature = (path, columns, partial, row=None, time=None, last=false))]
fn review_experiment(
    py: Python<'_>,
    path: PathBuf,
    columns: Vec<String>,
    partial: bool,
    row: Option<usize>,
    time: Option<String>,
    last: bool,
) -> PyResult<String> {
    use nerdss_rs::experiment::{Plan, Selection};
    let selection = match (row, time, last) {
        (None, None, false) => Selection::All,
        (Some(n), None, false) => Selection::Row(n),
        (None, Some(t), false) => Selection::Time(t),
        (None, None, true) => Selection::Last,
        _ => return Err(error("Choose only one of row, time or last.")),
    };
    py.detach(move || {
        let plan = Plan::open(&path).map_err(error)?;
        plan.review_columns(&path, &columns, &selection, partial)
            .map(|view| view.json())
            .map_err(error)
    })
}

/// Run a historical reader in process and return its text output.
#[pyfunction]
fn analyze(py: Python<'_>, args: Vec<String>) -> PyResult<String> {
    py.detach(move || {
        let mut bytes = Vec::new();
        analysis::write(&args, &mut bytes).map_err(error)?;
        String::from_utf8(bytes).map_err(error)
    })
}

#[pyfunction(signature=(root,max_depth=3))]
fn discover(
    py: Python<'_>,
    root: PathBuf,
    max_depth: usize,
) -> PyResult<Vec<(PathBuf, String, String)>> {
    py.detach(move || {
        Ok(analysis::discover(&root, max_depth)
            .map_err(error)?
            .into_iter()
            .map(|r| (r.path, r.id, r.relative))
            .collect())
    })
}

type Estimate = (f64, String, usize, f64, f64, f64);
#[pyfunction]
fn ensemble(py: Python<'_>, paths: Vec<String>, columns: Vec<String>) -> PyResult<Vec<Estimate>> {
    py.detach(move || {
        let mut rows = Vec::new();
        let names: Vec<_> = columns.iter().map(String::as_str).collect();
        analysis::ensemble(&paths, &names, |stamp, field, stat| {
            rows.push((
                stamp.parse()?,
                field.to_owned(),
                stat.n,
                stat.mean,
                stat.sample_sd,
                stat.sem,
            ));
            Ok(())
        })
        .map_err(error)?;
        Ok(rows)
    })
}

#[derive(IntoPyObject)]
enum TimeColumn {
    Integer(Vec<u64>),
    Seconds(Vec<f64>),
}
type Counts = (Vec<String>, TimeColumn, Vec<Vec<u64>>);
#[pyfunction]
fn counts(py: Python<'_>, path: String) -> PyResult<Counts> {
    py.detach(move || {
        let t = analysis::copy_numbers(&path).map_err(error)?;
        let times = match t.integer_times {
            Some(v) => TimeColumn::Integer(v),
            None => TimeColumn::Seconds(t.times),
        };
        Ok((t.fields, times, t.columns))
    })
}

type Record = (f64, Matrix, Vec<Vec<f64>>);
#[pyfunction(signature=(path,kind=None))]
fn history(py: Python<'_>, path: String, kind: Option<String>) -> PyResult<Vec<Record>> {
    py.detach(move || {
        let records = analysis::transition_history(&path, kind.as_deref()).map_err(error)?;
        Ok(records
            .into_iter()
            .map(|t| (t.time, t.matrix, t.lifetimes))
            .collect())
    })
}

#[pyfunction]
fn difference(start: Matrix, end: Matrix) -> PyResult<Matrix> {
    analysis::difference(&start, end).map_err(error)
}

type Row = (usize, u128, f64, f64, f64);
#[pyfunction]
fn stats(matrix: Matrix, symmetric: bool) -> PyResult<Vec<Row>> {
    Ok(analysis::statistics(&matrix, symmetric)
        .map_err(error)?
        .into_iter()
        .map(|r| (r.size, r.count, r.probability, r.growth_prob, r.shrink_prob))
        .collect())
}

#[pyfunction]
fn energies(probabilities: Vec<f64>, temperature: f64) -> PyResult<Vec<f64>> {
    if !temperature.is_finite() || temperature <= 0. {
        return Err(error("kT must be finite and positive"));
    }
    Ok(probabilities
        .into_iter()
        .map(|p| analysis::free_energy(p, temperature))
        .collect())
}

#[pyclass(frozen, module = "groove._native", name = "Histogram")]
struct Sparse(Histogram);

type SparseTable = (Vec<f64>, Vec<Composition>, Vec<usize>, Vec<usize>, Vec<u64>);
#[pymethods]
impl Sparse {
    #[new]
    fn new(py: Python<'_>, path: String) -> PyResult<Self> {
        py.detach(move || Histogram::read(&path).map(Self).map_err(error))
    }
    fn data(&self) -> SparseTable {
        let (mut times, mut columns, mut values) = (Vec::new(), Vec::new(), Vec::new());
        for (t, c, n) in self.0.entries() {
            times.push(t);
            columns.push(c);
            values.push(n);
        }
        (
            self.0.times().to_vec(),
            self.0.compositions().to_vec(),
            times,
            columns,
            values,
        )
    }
    fn series(&self, py: Python<'_>, queries: Vec<Composition>) -> Vec<Vec<u64>> {
        py.detach(|| self.0.series(&queries))
    }
    #[pyo3(signature=(include,exclude,count=None))]
    fn sizes(
        &self,
        py: Python<'_>,
        include: Vec<String>,
        exclude: Vec<String>,
        count: Option<Vec<String>>,
    ) -> PyResult<(Vec<u64>, Vec<f64>)> {
        py.detach(|| {
            self.0
                .sizes(&include, &exclude, count.as_deref())
                .map_err(error)
        })
    }
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    model::register(m)?;
    batch::register(m)?;
    display::register(m)?;
    events::register(m)?;
    frames::register(m)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add_class::<Sparse>()?;
    m.add_class::<project::Project>()?;
    m.add_function(wrap_pyfunction!(read_experiment, m)?)?;
    m.add_function(wrap_pyfunction!(review_experiment, m)?)?;
    m.add_function(wrap_pyfunction!(analyze, m)?)?;
    m.add_function(wrap_pyfunction!(discover, m)?)?;
    m.add_function(wrap_pyfunction!(ensemble, m)?)?;
    m.add_function(wrap_pyfunction!(counts, m)?)?;
    m.add_function(wrap_pyfunction!(history, m)?)?;
    m.add_function(wrap_pyfunction!(difference, m)?)?;
    m.add_function(wrap_pyfunction!(stats, m)?)?;
    m.add_function(wrap_pyfunction!(energies, m)?)?;
    Ok(())
}
