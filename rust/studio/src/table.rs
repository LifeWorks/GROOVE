//! Immutable desktop tables. Preserve integer counts and signed observables
//! for data exports. Numeric projection is only used for plotting.
use crate::{
    project::{Record, display, filename},
    task::{Result, check, io, stopped},
};
use nerdss_rs::{
    analysis::{self, Histogram},
    workflow::{csv_field, csv_fields},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Counts,
    Observables,
    Composition,
    Sizes,
    Frequency,
    Matrix,
    Lifetimes,
    Csv,
    Sum,
    Ensemble,
}
impl Kind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Counts => "Copy numbers",
            Self::Observables => "Observables",
            Self::Composition => "Composition",
            Self::Sizes => "Complex sizes",
            Self::Frequency => "Size distribution",
            Self::Matrix => "Transition matrix",
            Self::Lifetimes => "Lifetimes",
            Self::Csv => "Data table",
            Self::Sum => "Sum",
            Self::Ensemble => "Ensemble",
        }
    }
    pub fn stem(self) -> &'static str {
        match self {
            Self::Counts => "counts",
            Self::Observables => "observables",
            Self::Composition => "composition",
            Self::Sizes => "sizes",
            Self::Frequency => "distribution",
            Self::Matrix => "transitions",
            Self::Lifetimes => "lifetimes",
            Self::Csv => "data",
            Self::Sum => "sum",
            Self::Ensemble => "ensemble",
        }
    }
    pub fn filename(self) -> Option<&'static str> {
        match self {
            Self::Counts | Self::Sum | Self::Ensemble => Some("copy_numbers_time.dat"),
            Self::Observables => Some("observables_time.dat"),
            Self::Composition | Self::Sizes | Self::Frequency => {
                Some("histogram_complexes_time.dat")
            }
            Self::Matrix | Self::Lifetimes => Some("transition_matrix_time.dat"),
            Self::Csv => None,
        }
    }
    pub fn from_file(p: &Path) -> Self {
        match filename(p).as_str() {
            "copy_numbers_time.dat" => Self::Counts,
            "observables_time.dat" => Self::Observables,
            "histogram_complexes_time.dat" => Self::Composition,
            "transition_matrix_time.dat" => Self::Matrix,
            _ => Self::Csv,
        }
    }
}

#[derive(Debug)]
pub enum Values {
    Integer(Vec<u64>),
    Signed(Vec<i128>),
    Float(Vec<f64>),
    Cells(Vec<String>),
    Sparse(BTreeMap<usize, u64>),
}
impl Values {
    pub fn value(&self, i: usize) -> f64 {
        match self {
            Self::Integer(v) => v[i] as f64,
            Self::Signed(v) => v[i] as f64,
            Self::Float(v) => v[i],
            Self::Cells(v) => v[i].trim().parse().unwrap_or(f64::NAN),
            Self::Sparse(v) => v.get(&i).copied().unwrap_or(0) as f64,
        }
    }
    pub fn cell(&self, i: usize) -> String {
        match self {
            Self::Integer(v) => v[i].to_string(),
            Self::Signed(v) => v[i].to_string(),
            Self::Float(v) => v[i].to_string(),
            Self::Cells(v) => v[i].to_owned(),
            Self::Sparse(v) => v.get(&i).copied().unwrap_or(0).to_string(),
        }
    }
    pub fn formatted(&self, i: usize, digits: usize) -> String {
        if matches!(self, Self::Float(_)) {
            format_value(self.value(i), digits)
        } else {
            self.cell(i)
        }
    }
}
pub fn format_value(v: f64, digits: usize) -> String {
    if !v.is_finite() || v == 0. {
        return v.to_string();
    }
    if !(0.001..1e6).contains(&v.abs()) {
        return format!("{v:.digits$e}");
    }
    let mut s = format!("{v:.digits$}");
    if s.contains('.') {
        s = s.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
    s
}
#[derive(Debug)]
pub struct Sheet {
    pub kind: Kind,
    pub source: String,
    pub inputs: Vec<PathBuf>,
    pub method: String,
    pub axis: String,
    pub measure: String,
    pub x: Vec<f64>,
    pub original: Option<Values>,
    pub fields: Vec<String>,
    pub columns: Vec<Values>,
    pub frames: usize,
}
#[derive(Clone, Default)]
pub struct Query {
    pub molecule: String,
    pub frame: String,
    pub window: Option<(f64, f64)>,
}
fn name(k: &analysis::Composition) -> String {
    k.iter()
        .map(|(s, n)| format!("{s}={n}"))
        .collect::<Vec<_>>()
        .join(", ")
}
pub fn axis_index(label: &str) -> bool {
    matches!(
        label.to_lowercase().as_str(),
        "time (s)" | "time_s" | "time(s)"
    )
}
impl Sheet {
    fn new(kind: Kind, source: &str, inputs: Vec<PathBuf>) -> Self {
        Self {
            kind,
            source: source.into(),
            inputs,
            method: "Stored rows in file order, no interpolation".into(),
            axis: "Time (s)".into(),
            measure: "Copies".into(),
            x: vec![],
            original: None,
            fields: vec![],
            columns: vec![],
            frames: 0,
        }
    }
    fn finish(self) -> Result<Self> {
        if self.x.is_empty() || self.fields.is_empty() {
            return Err(format!(
                "{} contains no observations for this selection. Check the file, molecule or frame.",
                self.kind.title()
            ));
        }
        if self.fields.iter().any(|n| n.trim().is_empty())
            || self.fields.iter().collect::<BTreeSet<_>>().len() != self.fields.len()
        {
            return Err(
                "Ambiguous or empty column names. Supply distinct names before analysis.".into(),
            );
        }
        Ok(self)
    }
    pub fn read(
        kind: Kind,
        source: &str,
        path: &Path,
        query: &Query,
        stop: &AtomicBool,
    ) -> Result<Self> {
        let mut s = Self::new(kind, source, vec![path.to_owned()]);
        let file = path.to_str().ok_or("Choose a UTF-8 table path.")?;
        if !path.is_file() {
            return Err(format!(
                "Missing {}. Choose an available file or refresh after the next write.",
                display(path)
            ));
        }
        check(stop)?;
        match kind {
            Kind::Counts => {
                let t = analysis::copy_numbers_until(file, || stopped(stop))
                    .map_err(|e| e.to_string())?;
                s.x = t.times;
                s.original = t.integer_times.map(Values::Integer);
                s.fields = t.fields;
                s.columns = t.columns.into_iter().map(Values::Integer).collect();
            }
            Kind::Observables => {
                let t = analysis::observables_until(file, || stopped(stop))
                    .map_err(|e| e.to_string())?;
                s.x = t.times;
                s.original = t.integer_times.map(Values::Integer);
                s.fields = t.fields;
                s.columns = t.columns.into_iter().map(Values::Signed).collect();
                s.measure = "Observable count".into();
            }
            Kind::Composition | Kind::Sizes | Kind::Frequency => {
                let h = Histogram::read_until(file, || stopped(stop)).map_err(|e| e.to_string())?;
                s.frames = h.times().len();
                s.x = h.times().to_vec();
                match kind {
                    Kind::Composition => {
                        s.measure = "Complexes".into();
                        s.method="Whole composition counts. Absent compositions have zero copies at a saved frame.".into();
                        s.fields = h.compositions().iter().map(name).collect();
                        let mut cols = vec![BTreeMap::new(); s.fields.len()];
                        for (t, i, v) in h.entries() {
                            check(stop)?;
                            cols[i].insert(t, v);
                        }
                        s.columns = cols.into_iter().map(Values::Sparse).collect();
                    }
                    Kind::Sizes => {
                        let (largest, mean) = h.sizes(&[], &[], None).map_err(|e| e.to_string())?;
                        s.fields = vec!["Largest".into(), "Mass-weighted mean".into()];
                        s.columns = vec![Values::Integer(largest), Values::Float(mean)];
                        s.measure = "Size (subunits)".into();
                        s.method="All subunits. Largest and sum(n × size²) / sum(n × size). Undefined means stay NaN.".into();
                    }
                    _ => {
                        let frame = query.frame.trim();
                        let i = if frame.is_empty() {
                            s.frames
                        } else {
                            frame
                                .parse::<usize>()
                                .map_err(|_| "Enter a saved frame number, starting at 1.")?
                        };
                        if i == 0 || i > s.frames {
                            return Err(format!("Select a frame from 1 to {}.", s.frames));
                        }
                        let bins = h.frequencies(i - 1).map_err(|e| e.to_string())?;
                        s.method = format!(
                            "Frame {i} of {} at {} s. Counts by size. Unoccupied bins have zero complexes.",
                            s.frames,
                            h.times()[i - 1]
                        );
                        s.axis = "Size (subunits)".into();
                        s.measure = "Complexes".into();
                        s.x = bins.keys().map(|&i| i as f64).collect();
                        s.original = Some(Values::Integer(bins.keys().copied().collect()));
                        s.fields = vec!["Complexes".into()];
                        s.columns = vec![Values::Integer(bins.into_values().collect())];
                    }
                }
            }
            Kind::Matrix | Kind::Lifetimes => {
                let typ = query.molecule.trim();
                let k = (!typ.is_empty()).then_some(typ);
                let snap =
                    analysis::transition_snapshot(file, k, query.window, kind == Kind::Lifetimes)
                        .map_err(|e| e.to_string())?;
                let what = k.unwrap_or("single tracked type");
                if kind == Kind::Matrix {
                    let n = snap.matrix.len();
                    s.axis = "Destination size".into();
                    s.measure = "Transitions".into();
                    s.x = (1..=n).map(|i| i as f64).collect();
                    for i in 0..n {
                        check(stop)?;
                        s.fields.push(format!("From size {}", i + 1));
                        s.columns.push(Values::Integer(
                            snap.matrix.iter().map(|row| row[i]).collect(),
                        ));
                    }
                    let desc = query.window.map_or_else(
                        || "cumulative".into(),
                        |(a, b)| format!("last minus first record in [{a}, {b}] s"),
                    );
                    s.method = format!(
                        "{what} • {desc} through {} s. Rows are destinations, columns are sources.",
                        snap.time
                    );
                } else {
                    s.axis = "Cluster size".into();
                    s.measure = "Lifetime (s)".into();
                    let mut samples = vec![];
                    for (i, v) in snap.lifetimes.into_iter().enumerate() {
                        s.x.extend(std::iter::repeat_n((i + 1) as f64, v.len()));
                        samples.extend(v);
                    }
                    s.fields = vec![s.measure.clone()];
                    s.columns = vec![Values::Float(samples)];
                    s.method = format!(
                        "{what} • cumulative lifetime observations through {} s. Empty sizes contribute no events.",
                        snap.time
                    );
                }
            }
            Kind::Csv => s.read_csv(path, stop)?,
            _ => return Err("Choose count columns or independent runs first.".into()),
        }
        check(stop)?;
        s.finish()
    }
    fn read_csv(&mut self, path: &Path, stop: &AtomicBool) -> Result<()> {
        let mut rows = BufReader::new(File::open(path).map_err(io)?).lines();
        let row = rows.next().ok_or("Empty table")?.map_err(io)?;
        let header = csv_fields(row.trim_start_matches('\u{feff}'))?;
        if header.len() < 2 {
            return Err(
                "Choose a header-based comma-separated table with at least two columns.".into(),
            );
        }
        let mut columns = vec![Vec::new(); header.len()];
        for (i, line) in rows.enumerate() {
            check(stop)?;
            let cells =
                csv_fields(&line.map_err(io)?).map_err(|e| format!("Line {} • {e}", i + 2))?;
            if cells.len() != header.len() {
                return Err(format!("Line {} • expected {} fields", i + 2, header.len()));
            }
            for (out, text) in columns.iter_mut().zip(cells) {
                out.push(text)
            }
        }
        self.measure = "Value".into();
        self.method =
            "CSV. Each row retained. Blank, NaN and text entries interrupt numeric lines.".into();
        self.axis = header[0].clone();
        self.fields = header.into_iter().skip(1).collect();
        let mut columns = columns.into_iter();
        let xs = columns.next().unwrap();
        self.x = xs
            .iter()
            .map(|s| s.trim().parse().unwrap_or(f64::NAN))
            .collect();
        self.original = Some(Values::Cells(xs));
        self.columns = columns.map(Values::Cells).collect();
        Ok(())
    }

    pub fn sum(&self, selection: &[usize]) -> Result<Self> {
        if self.kind != Kind::Counts {
            return Err("Choose a copy number table to add columns.".into());
        }
        let mut s = Self::new(Kind::Sum, &self.source, self.inputs.clone());
        let mut cols = vec![];
        for &i in selection {
            match self.columns.get(i) {
                Some(Values::Integer(col)) => cols.push(col.as_slice()),
                _ => return Err("Select count traces to sum.".into()),
            }
        }
        s.columns.push(Values::Integer(
            analysis::sum_columns(cols).map_err(|e| e.to_string())?,
        ));
        s.fields.push(
            selection
                .iter()
                .map(|&i| self.fields[i].as_str())
                .collect::<Vec<_>>()
                .join(" + "),
        );
        s.method = "Integer sum at each stored row. No interpolation.".into();
        s.x = self.x.clone();
        if let Some(Values::Integer(xs)) = &self.original {
            s.original = Some(Values::Integer(xs.clone()))
        }
        s.finish()
    }

    /// The core reader alone defines alignment and sample moments. Keep each
    /// source trace beside the estimates for direct comparison and audit.
    pub fn compare(
        runs: &[Record],
        column: &str,
        allow_unknown: bool,
        stop: &AtomicBool,
    ) -> Result<Self> {
        let mut streams = BTreeSet::new();
        let mut missing = false;
        let mut inputs = vec![];
        for r in runs {
            check(stop)?;
            if !r.receipt.is_null() && (r.state != "completed" || r.receipt["stream"] != "seed") {
                return Err(format!(
                    "{} is not a completed independent start. Use Join for consecutive segments.",
                    r.label()
                ));
            }
            if let Some(v) = r.receipt["effective_seed"].as_u64() {
                if !streams.insert(v) {
                    return Err(format!(
                        "Duplicate effective seed {v}. Choose independent experiments."
                    ));
                }
            } else {
                missing = true
            }
            inputs.push(r.count_file());
        }
        if missing && !allow_unknown {
            return Err("Missing seed metadata. Confirm independence of the selected historical runs before comparing.".into());
        }
        let mut s = Self::new(Kind::Ensemble, column, inputs);
        let paths: Vec<_> = s.inputs.iter().map(|p| display(p)).collect();
        let (mut mean, mut sd, mut sem, mut ns, mut stamps) =
            (vec![], vec![], vec![], vec![], vec![]);
        analysis::ensemble(&paths, &[column], |stamp, _, v| {
            if stopped(stop) {
                return Err("Read cancelled".into());
            }
            stamps.push(stamp.to_owned());
            s.x.push(stamp.parse()?);
            mean.push(v.mean);
            sd.push(v.sample_sd);
            sem.push(v.sem);
            ns.push(v.n as u64);
            Ok(())
        })
        .map_err(|e| e.to_string())?;
        s.original = Some(Values::Cells(stamps));
        s.fields = vec![
            format!("Mean {column}"),
            "Sample SD".into(),
            "SEM".into(),
            "Replicas".into(),
        ];
        s.columns = vec![
            Values::Float(mean),
            Values::Float(sd),
            Values::Float(sem),
            Values::Integer(ns),
        ];
        for (r, file) in runs.iter().zip(&paths) {
            let mut t =
                analysis::copy_numbers_until(file, || stopped(stop)).map_err(|e| e.to_string())?;
            let index = t
                .fields
                .iter()
                .position(|f| f == column)
                .ok_or("Count columns changed during analysis. Refresh the results.")?;
            if s.x != t.times {
                return Err("Time grid changed during analysis. Refresh the results.".into());
            }
            s.fields.push(format!("Run {}", r.label()));
            s.columns
                .push(Values::Integer(t.columns.swap_remove(index)));
        }
        let source = if missing {
            "user-confirmed historical independence"
        } else {
            "distinct effective seeds"
        };
        s.method = format!(
            "n = {} • {source}. Identical printed time grid. Sample SD (n−1), SEM = SD / √n. No interpolation.",
            runs.len()
        );
        s.finish()
    }

    pub fn x_text(&self, i: usize) -> String {
        self.original
            .as_ref()
            .map_or_else(|| self.x[i].to_string(), |v| v.cell(i))
    }
    pub fn csv(
        &self,
        mut out: impl Write,
        columns: &[usize],
        rows: impl Iterator<Item = usize>,
    ) -> Result<()> {
        write!(out, "{}", csv_field(&self.axis)).map_err(io)?;
        for &i in columns {
            write!(out, ",{}", csv_field(&self.fields[i])).map_err(io)?;
        }
        writeln!(out).map_err(io)?;
        for r in rows {
            write!(out, "{}", csv_field(&self.x_text(r))).map_err(io)?;
            for &i in columns {
                write!(out, ",{}", csv_field(&self.columns[i].cell(r))).map_err(io)?;
            }
            writeln!(out).map_err(io)?;
        }
        out.flush().map_err(io)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    static ACTIVE: AtomicBool = AtomicBool::new(false);
    fn fixture(name: &str, text: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("groove-{}-{name}", std::process::id()));
        fs::create_dir_all(p.join("DATA")).unwrap();
        fs::write(p.join("DATA/copy_numbers_time.dat"), text).unwrap();
        p
    }
    fn read(kind: Kind, text: &str) -> Sheet {
        let p = fixture(kind.stem(), text).join("DATA/copy_numbers_time.dat");
        Sheet::read(kind, "test", &p, &Query::default(), &ACTIVE).unwrap()
    }

    #[test]
    fn exact_export_and_gaps() {
        let text = "Time (s),\"a, b\",C\n1,18446744073709551616,0\n2,,NaN\n";
        let s = read(Kind::Csv, text);
        let mut b = vec![];
        s.csv(&mut b, &[0, 1], 0..2).unwrap();
        assert_eq!(b, text.as_bytes());
        assert!(s.columns[0].value(1).is_nan());
        let t = read(
            Kind::Observables,
            "Time (s),signed\n0,-1\n1,18446744073709551616\n",
        );
        assert_eq!(t.columns[0].cell(0), "-1");
        assert_eq!(t.columns[0].cell(1), "18446744073709551616");
    }
    #[test]
    fn empty_and_late_frames() {
        let text = "Time (s): 0\nTime (s): 1\n2\tA: 1. \nTime (s): 2\n1\tA: 2. \n";
        let s = read(Kind::Composition, text);
        assert_eq!(s.columns[1].value(0), 0.);
        assert_eq!(s.columns[1].value(2), 1.);
        let t = read(Kind::Sizes, text);
        assert!(t.columns[1].value(0).is_nan());
        assert_eq!(t.columns[0].value(2), 2.);
        let f = read(Kind::Frequency, text);
        assert_eq!(f.x, [2.]);
        assert_eq!(f.columns[0].value(0), 1.);
    }
    #[test]
    fn keep_file_order_for_repeated_times() {
        let r = |id: &str, text: &str| {
            Record::read(analysis::Run {
                path: fixture(id, text),
                id: id.into(),
                relative: id.into(),
            })
        };
        let a = r("a", "Time (s),A\n0,2\n0,5\n");
        let b = r("b", "Time (s),A\n0,4\n0,9\n");
        let c = r("c", "Time (s),A\n0,4\n1,9\n");
        assert!(Sheet::compare(&[a.clone(), b.clone()], "A", false, &ACTIVE).is_err());
        assert!(Sheet::compare(&[a.clone(), c], "A", true, &ACTIVE).is_err());
        let mut pair = [a, b];
        let s = Sheet::compare(&pair, "A", true, &ACTIVE).unwrap();
        assert_eq!(s.x, [0., 0.]);
        assert_eq!(s.columns[0].value(1), 7.);
        assert_eq!(s.columns[1].value(0), 2f64.sqrt());
        assert_eq!(s.columns[2].value(1), 2.);
        for v in &mut pair {
            v.state = "completed".into();
            v.receipt = serde_json::json!({"stream":"seed","effective_seed":4357});
        }
        assert!(
            Sheet::compare(&pair, "A", true, &ACTIVE)
                .unwrap_err()
                .contains("Duplicate effective")
        );
    }
    #[test]
    fn all_count_columns_are_exact_and_cancellable() {
        let s = read(Kind::Counts, "Time (s),A,B\n0,2,1\n1,4,5\n");
        assert_eq!(s.sum(&[0, 1]).unwrap().columns[0].cell(1), "9");
        assert!(
            Sheet::read(
                Kind::Counts,
                "test",
                &s.inputs[0],
                &Query::default(),
                &AtomicBool::new(true)
            )
            .is_err()
        );
    }
}
