//! The native view uses the same project and table readers as the CLI and wheel.
use egui_plot::PlotPoint;
use nerdss_rs::analysis::{CountTable, Run, copy_numbers, discover};
use std::fs::{self, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::Path;

pub type Result<T> = std::result::Result<T, String>;

pub fn scan(root: &Path) -> Result<Vec<Run>> {
    if !root.is_dir() {
        return Err(format!(
            "Choose a results directory. Missing {}",
            root.display()
        ));
    }
    let base = if root.ends_with("DATA") {
        root.parent().unwrap_or(root)
    } else {
        root
    };
    let mut runs = discover(base, 3).map_err(|e| e.to_string())?;
    runs.sort_by(|a, b| a.relative.cmp(&b.relative));
    if runs.is_empty() {
        return Err("No runs found. Open a directory containing DATA or its project.".into());
    }
    Ok(runs)
}

pub struct Snapshot {
    pub source: String,
    pub table: CountTable,
}

impl Snapshot {
    pub fn read(run: &Run) -> Result<Self> {
        let path = run.path.join("DATA/copy_numbers_time.dat");
        let file = path
            .to_str()
            .ok_or("Choose a UTF-8 path for the count table")?;
        let table = copy_numbers(file).map_err(|e| e.to_string())?;
        if table.times.is_empty() || table.fields.is_empty() {
            return Err(format!("No count samples in {file}"));
        }
        Ok(Self {
            source: run.relative.clone(),
            table,
        })
    }

    pub fn select(&self, field: usize) -> Series {
        let values = &self.table.columns[field];
        let scale = if self.table.times.last().copied().unwrap_or_default().abs() < 0.001 {
            (1e6, "Time (µs)")
        } else {
            (1.0, "Time (s)")
        };
        let points = self
            .table
            .times
            .iter()
            .zip(values)
            .map(|(t, y)| PlotPoint::new(t * scale.0, *y as f64))
            .collect();
        Series {
            field,
            points,
            axis: scale.1,
        }
    }

    /// Export the loaded samples, even if the simulation has appended rows since opening.
    pub fn export(&self, series: &Series, destination: &Path) -> Result<()> {
        let index = series.field;
        let name = &self.table.fields[index];
        let folder = destination
            .to_str()
            .ok_or("Choose a UTF-8 path for the export")?;
        if folder.trim().is_empty() {
            return Err("Choose a new export directory.".into());
        }
        fs::create_dir(destination).map_err(|e| format!("Choose a new folder. {folder} ({e})"))?;
        let csv = destination.join("counts.csv");
        let svg = destination.join("counts.svg");
        let write = || -> std::io::Result<()> {
            let mut out =
                BufWriter::new(OpenOptions::new().write(true).create_new(true).open(&csv)?);
            writeln!(out, "Time (s),{name}")?;
            for (t, y) in self.table.times.iter().zip(&self.table.columns[index]) {
                writeln!(out, "{t},{y}")?;
            }
            out.flush()
        };
        write().map_err(|e| format!("CSV export to {folder} failed ({e})"))?;
        nerdss_rs::workflow::run(vec![
            "plot".into(),
            csv.display().to_string(),
            "--y".into(),
            name.clone(),
            "--title".into(),
            format!("{} / {name}", self.source),
            "--y-label".into(),
            "Copies".into(),
            "--out".into(),
            svg.display().to_string(),
        ])
        .map_err(|e| format!("CSV saved in {folder}. SVG export failed ({e})"))
    }
}

#[derive(Default)]
pub struct Series {
    pub field: usize,
    pub points: Vec<PlotPoint>,
    pub axis: &'static str,
}
