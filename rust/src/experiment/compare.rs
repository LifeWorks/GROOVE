//! Compare independent *trajectories*. Join segments before calling the
//! existing estimator, and never use a retry or replay as an extra sample.
use super::{
    message,
    trajectory::{running, Snapshot},
    Plan, Result, Trace,
};
use crate::analysis;
use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

#[derive(Clone, Debug, Default)]
pub enum Selection {
    #[default]
    All,
    Last,
    /// One-based saved row. Printed time alone can be ambiguous.
    Row(usize),
    Time(String),
}

#[derive(Clone, Debug)]
pub struct Point {
    pub mean: f64,
    pub sd: Option<f64>,
    pub sem: Option<f64>,
    pub difference: Option<f64>,
    pub percent: Option<f64>,
}
impl Point {
    fn contrast(&mut self, base: f64) {
        let d = self.mean - base;
        self.difference = Some(d);
        self.percent = (base != 0.).then(|| 100. * d / base);
    }
}
#[derive(Debug, Clone)]
pub struct Observation {
    pub id: String,
    pub seed: u32,
    pub counts: Vec<u64>,
    pub sources: Vec<PathBuf>,
}
#[derive(Debug)]
pub struct Group {
    pub name: String,
    pub parameters: String,
    pub planned: usize,
    pub completed: usize,
    pub excluded: Vec<(String, String)>,
    pub observations: Vec<Observation>,
    pub points: Vec<Point>,
}
#[derive(Debug)]
pub struct Report {
    pub plan_id: String,
    pub column: String,
    pub baseline: usize,
    pub groups: Vec<Group>,
    pub times: Vec<String>,
    pub rows: Vec<usize>,
    pub slopes: Vec<f64>,
    pub slope_unit: Option<String>,
    pub slope_reason: Option<String>,
    pub complete: bool,
    pub(super) plan: Arc<str>,
    pub(super) status: Arc<str>,
    // Local destination check only. Keep host paths out of the portable record.
    pub(super) root: Arc<Path>,
}

/// One accepted review. All reports use the same ordered tasks, rows and provenance.
#[derive(Debug)]
pub struct Review {
    pub primary: String,
    pub selection: Selection,
    pub reports: Vec<Report>,
    pub traces: Vec<Trace>,
    root: Arc<Path>,
}

pub(super) fn check_destination(root: &Path, dest: &Path) -> Result<()> {
    let parent = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if parent
        .canonicalize()
        .map_err(|e| format!("choose an existing parent directory ({e})"))?
        .starts_with(root)
    {
        return Err("choose a fresh export folder outside the original study".into());
    }
    if dest.try_exists().map_err(message)? {
        return Err(format!(
            "{} already exists. Choose a fresh export folder",
            dest.display()
        ));
    }
    Ok(())
}

impl Review {
    pub fn role(&self, name: &str) -> &'static str {
        super::review::role(&self.primary, name)
    }

    pub fn check_destination(&self, dest: &Path) -> Result<()> {
        check_destination(&self.root, dest)
    }
    /// Project one saved row from this accepted snapshot. Keep the original row
    /// numbering and source intervals. Do not re-open the study or refit values.
    pub fn saved_row(&self, row: usize) -> Result<Self> {
        let i = self
            .reports
            .first()
            .and_then(|r| r.rows.iter().position(|&x| x == row))
            .ok_or("Choose a saved row in this review")?;
        let reports = self
            .reports
            .iter()
            .map(|r| Report {
                plan_id: r.plan_id.clone(),
                column: r.column.clone(),
                baseline: r.baseline,
                groups: r
                    .groups
                    .iter()
                    .map(|g| Group {
                        name: g.name.clone(),
                        parameters: g.parameters.clone(),
                        planned: g.planned,
                        completed: g.completed,
                        excluded: g.excluded.clone(),
                        observations: g
                            .observations
                            .iter()
                            .map(|o| Observation {
                                id: o.id.clone(),
                                seed: o.seed,
                                counts: vec![o.counts[i]],
                                sources: o.sources.clone(),
                            })
                            .collect(),
                        points: g.points.get(i).cloned().into_iter().collect(),
                    })
                    .collect(),
                times: vec![r.times[i].clone()],
                rows: vec![row],
                slopes: r.slopes.get(i).copied().into_iter().collect(),
                slope_unit: r.slope_unit.clone(),
                slope_reason: r.slope_reason.clone(),
                complete: r.complete,
                plan: Arc::clone(&r.plan),
                status: Arc::clone(&r.status),
                root: Arc::clone(&r.root),
            })
            .collect();
        Ok(Self {
            primary: self.primary.clone(),
            selection: Selection::Row(row),
            reports,
            traces: self.traces.clone(),
            root: self.root.clone(),
        })
    }

    pub fn trace(&self, task: &str) -> Option<&Trace> {
        self.traces.iter().find(|trace| trace.task == task)
    }
}

#[derive(Default)]
struct Grid {
    header: Option<String>,
    times: Vec<String>,
    rows: Vec<usize>,
}

impl Grid {
    fn read_all(
        &mut self,
        path: &str,
        names: &[String],
        stop: &AtomicBool,
    ) -> Result<Vec<Vec<u64>>> {
        let mut table = analysis::copy_numbers_until(path, || stop.load(Ordering::Relaxed))
            .map_err(|e| e.to_string())?;
        // Keep printed seconds, including repeated tokens. Parsing into a float
        // alone would make two distinct sampling grids indistinguishable.
        let mut lines = BufReader::new(File::open(path).map_err(message)?).lines();
        let header = lines
            .next()
            .ok_or("missing count header")?
            .map_err(message)?;
        let times = lines
            .map(|line| {
                running(stop)?;
                line.map_err(message)?
                    .split_once(',')
                    .map(|(t, _)| t.to_owned())
                    .ok_or_else(|| "missing count fields".to_owned())
            })
            .collect::<Result<Vec<_>>>()?;
        if times.is_empty() || times.len() != table.times.len() {
            return Err("no complete count samples".into());
        }
        if let Some(original) = &self.header {
            if original != &header || self.times != times {
                return Err("identical count headers, units and printed time grids required, including row order".into());
            }
        } else {
            self.times = times;
            self.header = Some(header);
        }
        names
            .iter()
            .map(|name| {
                let mut matches = table.fields.iter().enumerate().filter(|(_, f)| *f == name);
                match (matches.next(), matches.next()) {
                    (Some((index, _)), None) => Ok(std::mem::take(&mut table.columns[index])),
                    _ => Err(format!("missing or ambiguous count column {name:?}")),
                }
            })
            .collect()
    }

    fn select(&mut self, selection: &Selection) -> Result<()> {
        let times = &self.times;
        self.rows = match selection {
            Selection::All => (0..times.len()).collect(),
            Selection::Last if times.is_empty() => {
                return Err("no completed samples for the last row".into())
            }
            Selection::Last => vec![times.len() - 1],
            Selection::Row(n) if (1..=times.len()).contains(n) => vec![*n - 1],
            Selection::Row(_) => {
                return Err(format!(
                    "choose a saved row numbered from 1 to {}",
                    times.len()
                ))
            }
            Selection::Time(t) => {
                let mut rows = times.iter().enumerate().filter(|(_, v)| *v == t);
                let (i, _) = rows
                    .next()
                    .ok_or("choose an exact printed time in seconds or --row N")?;
                if rows.next().is_some() {
                    return Err("repeated printed time. Select one occurrence with --row N".into());
                }
                vec![i]
            }
        };
        Ok(())
    }

    fn estimates(
        &self,
        paths: &[String],
        fields: &[String],
        samples: &[Vec<Observation>],
        stop: &AtomicBool,
    ) -> Result<Vec<Vec<Point>>> {
        if paths.len() < 2 {
            return Ok(samples
                .iter()
                .map(|column| {
                    column
                        .first()
                        .into_iter()
                        .flat_map(|one| one.counts.iter())
                        .map(|&v| Point {
                            mean: v as f64,
                            sd: None,
                            sem: None,
                            difference: None,
                            percent: None,
                        })
                        .collect()
                })
                .collect());
        }
        let names = fields.iter().map(String::as_str).collect::<Vec<_>>();
        let mut points = vec![Vec::new(); names.len()];
        let (mut row, mut col) = (0, 0);
        #[cfg(test)]
        super::trajectory::calls::ENSEMBLES.with(|n| n.set(n.get() + 1));
        analysis::ensemble(paths, &names, |stamp, field, v| {
            running(stop)?;
            if names.get(col) != Some(&field)
                || self.times.get(row).map(String::as_str) != Some(stamp)
                || v.n != paths.len()
            {
                return Err("ensemble input changed while reading".into());
            }
            if self.rows.get(points[col].len()) == Some(&row) {
                points[col].push(Point {
                    mean: v.mean,
                    sd: Some(v.sample_sd),
                    sem: Some(v.sem),
                    difference: None,
                    percent: None,
                });
            }
            col += 1;
            if col == names.len() {
                col = 0;
                row += 1;
            }
            Ok(())
        })
        .map_err(|e| e.to_string())?;
        if col != 0
            || row != self.times.len()
            || points.iter().any(|series| series.len() != self.rows.len())
        {
            return Err("incomplete ensemble".into());
        }
        Ok(points)
    }
}

fn parameters(plan: &Plan, i: usize) -> String {
    let c = &plan.groups[i];
    let changes = if i == plan.baseline {
        plan.groups
            .iter()
            .flat_map(|g| g.changes.iter())
            .map(|p| (&p.file, p.line, p))
            .map(|(f, l, p)| ((f, l), p))
            .collect::<std::collections::BTreeMap<_, _>>()
            .into_values()
            .collect::<Vec<_>>()
    } else {
        c.changes.iter().collect()
    };
    changes
        .into_iter()
        .map(|p| {
            format!(
                "{}={} {}",
                p.field,
                if i == plan.baseline {
                    &p.before
                } else {
                    &p.value
                },
                p.unit.unwrap_or("(unit unspecified)")
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn sensitivity(plan: &Plan, groups: &[Group]) -> Result<(String, Vec<f64>)> {
    let [a, b, c] = plan.conditions() else {
        return Err("requires exactly three conditions".into());
    };
    if groups.iter().any(|g| g.observations.len() < 2) {
        return Err("at least two independent observations per condition required".into());
    }
    let mut alternatives = [a, b, c].into_iter().filter(|c| !c.changes.is_empty());
    let ([left], [right]) = (
        alternatives.next().unwrap().changes.as_slice(),
        alternatives.next().unwrap().changes.as_slice(),
    ) else {
        return Err("vary one scalar only".into());
    };
    if left.file != right.file || left.line != right.line {
        return Err("the variants change different fields".into());
    }
    let unit = left.unit.ok_or("parameter unit is unknown")?;
    let value = |s: &str| s.parse::<f64>().map_err(|e| e.to_string());
    let x0 = value(&left.before)?;
    let mut sides = groups
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != plan.baseline)
        .map(|(_, g)| g);
    let mut lo = sides.next().unwrap();
    let mut hi = sides.next().unwrap();
    let mut x1 = value(&left.value)?;
    let mut x2 = value(&right.value)?;
    if x1 > x2 {
        std::mem::swap(&mut x1, &mut x2);
        std::mem::swap(&mut lo, &mut hi);
    }
    let range = spacing(x1, x0, x2)?;
    let slopes = hi
        .points
        .iter()
        .zip(&lo.points)
        .map(|(h, l)| {
            let slope = (h.mean - l.mean) / range;
            if slope.is_finite() {
                Ok(slope)
            } else {
                Err("non-finite slope".to_owned())
            }
        })
        .collect::<Result<_>>()?;
    Ok((format!("copies / ({unit})"), slopes))
}
fn spacing(lo: f64, base: f64, hi: f64) -> Result<f64> {
    // Account for decimal-to-binary rounding of the three input scalars and
    // their two subtractions. Do not measure an unresolved perturbation.
    let uncertainty = 4. * f64::EPSILON * lo.abs().max(base.abs()).max(hi.abs());
    let (left, right) = (base - lo, hi - base);
    if left <= uncertainty
        || right <= uncertainty
        || (right - left).abs() > uncertainty
        || !(hi - lo).is_finite()
    {
        return Err("choose distinct, equally spaced values on both sides of the baseline".into());
    }
    Ok(hi - lo)
}

impl Plan {
    /// Descriptive summaries of unfinished work require explicit opt-in.
    /// Never export a partial result as a final contrast.
    pub fn compare(&self, root: &Path, selection: &Selection, partial: bool) -> Result<Report> {
        let mut review = self.collect_review(
            root,
            std::slice::from_ref(&self.column),
            selection,
            partial,
            &AtomicBool::new(false),
        )?;
        Ok(review.reports.remove(0))
    }

    /// Compare one or more literal count headings on one shared set of trajectories.
    pub fn review_columns(
        &self,
        root: &Path,
        names: &[String],
        selection: &Selection,
        partial: bool,
    ) -> Result<Review> {
        self.review_until(root, names, selection, partial, &AtomicBool::new(false))
    }
    pub fn review_until(
        &self,
        root: &Path,
        names: &[String],
        selection: &Selection,
        partial: bool,
        stop: &AtomicBool,
    ) -> Result<Review> {
        self.check_columns(names)?;
        self.collect_review(root, names, selection, partial, stop)
    }

    fn collect_review(
        &self,
        root: &Path,
        names: &[String],
        selection: &Selection,
        partial: bool,
        stop: &AtomicBool,
    ) -> Result<Review> {
        let snapshot = Snapshot::open(self, root, partial, stop)?;
        let complete = snapshot.complete;
        let mut grid = Grid::default();
        let mut data = Vec::new();
        // Validate every full trajectory before applying any selector, even --last.
        for source in snapshot.groups.iter().flatten() {
            let values = grid
                .read_all(&source.path, names, stop)
                .map_err(|e| format!("{}: {e}", source.trace.task))?;
            if source.trace.segments.last().map(|s| s.last) != Some(grid.times.len()) {
                return Err(format!("{}: joined row count changed", source.trace.task));
            }
            data.push(values);
        }
        grid.select(selection)?;
        let mut data = data.into_iter();
        let mut columns: Vec<Vec<Group>> = names.iter().map(|_| Vec::new()).collect();
        for (i, inputs) in snapshot.groups.iter().enumerate() {
            running(stop)?;
            let c = &self.groups[i];
            let excluded = snapshot
                .tasks
                .iter()
                .filter(|t| t.group == i && t.status() != "completed")
                .map(|t| (t.id.clone(), t.status().to_owned()))
                .collect::<Vec<_>>();
            let mut observations: Vec<Vec<Observation>> =
                names.iter().map(|_| Vec::new()).collect();
            let mut paths = Vec::new();
            for input in inputs {
                let trace = &input.trace;
                let series = data.next().ok_or("missing trajectory")?;
                for (samples, counts) in observations.iter_mut().zip(series) {
                    let counts = if matches!(selection, Selection::All) {
                        counts
                    } else {
                        grid.rows.iter().map(|&j| counts[j]).collect()
                    };
                    samples.push(Observation {
                        id: trace.task.clone(),
                        seed: trace.seed,
                        counts,
                        sources: trace.segments.iter().map(|s| s.file.clone()).collect(),
                    });
                }
                paths.push(input.path.clone());
            }
            let points = grid.estimates(&paths, names, &observations, stop)?;
            let parameters = parameters(self, i);
            for ((column, observations), points) in columns.iter_mut().zip(observations).zip(points)
            {
                column.push(Group {
                    name: c.name.clone(),
                    parameters: parameters.clone(),
                    planned: c.seeds.len(),
                    completed: observations.len(),
                    observations,
                    excluded: excluded.clone(),
                    points,
                });
            }
        }
        let times = grid
            .rows
            .iter()
            .map(|&i| grid.times[i].clone())
            .collect::<Vec<_>>();
        let rows = grid.rows.into_iter().map(|i| i + 1).collect::<Vec<_>>();
        let plan: Arc<str> = self.json().into();
        let status: Arc<str> = self.status_of(&snapshot.tasks, false).into();
        let root: Arc<Path> = snapshot.root.into();
        let mut reports = vec![];
        for (column, mut groups) in names.iter().zip(columns) {
            running(stop)?;
            let (slopes, slope_unit, slope_reason) = if complete {
                let baseline = groups[self.baseline].points.clone();
                for group in &mut groups {
                    for (point, b) in group.points.iter_mut().zip(&baseline) {
                        point.contrast(b.mean)
                    }
                }
                match sensitivity(self, &groups) {
                    Ok((unit, values)) => (values, Some(unit), None),
                    Err(reason) => (vec![], None, Some(reason)),
                }
            } else {
                (
                    vec![],
                    None,
                    Some("incomplete study. Contrasts withheld".into()),
                )
            };
            reports.push(Report {
                plan_id: self.id.clone(),
                column: column.clone(),
                baseline: self.baseline,
                groups,
                times: times.clone(),
                rows: rows.clone(),
                slopes,
                slope_unit,
                slope_reason,
                complete,
                plan: plan.clone(),
                status: status.clone(),
                root: root.clone(),
            });
        }
        let traces = snapshot
            .groups
            .into_iter()
            .flatten()
            .map(|s| s.trace)
            .collect();
        Ok(Review {
            primary: self.column.clone(),
            reports,
            selection: selection.clone(),
            traces,
            root,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    // Exercise the original single-column controls through the shared grid.
    impl Grid {
        fn read(&mut self, path: &str, field: &str, selection: &Selection) -> Result<Vec<u64>> {
            let series = self.read_all(path, &[field.to_owned()], &AtomicBool::new(false))?;
            self.select(selection)?;
            Ok(self.rows.iter().map(|&i| series[0][i]).collect())
        }
        fn single(
            &self,
            paths: &[String],
            field: &str,
            samples: &[Observation],
        ) -> Result<Vec<Point>> {
            let inputs = vec![samples.to_vec()];
            Ok(self
                .estimates(paths, &[field.to_owned()], &inputs, &AtomicBool::new(false))?
                .remove(0))
        }
    }

    #[test]
    fn literal_columns_stay_aligned_across_repeated_times() {
        let root = std::env::temp_dir().join(format!("groove-distinct-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = |name: &str| root.join(name).display().to_string();
        let a = path("one");
        let b = path("two");
        let first = "Time (s),x(a),x(b)\n0,1,12\n0,3,14\n1,5,16\n";
        fs::write(&a, first).unwrap();
        fs::write(&b, "Time (s),x(a),x(b)\n0,3,14\n0,5,16\n1,7,18\n").unwrap();
        let mut grid = Grid::default();
        let fields = ["x(b)".to_owned(), "x(a)".to_owned()];
        let stop = AtomicBool::new(false);
        assert_eq!(
            grid.read_all(&a, &fields, &stop).unwrap(),
            [vec![12, 14, 16], vec![1, 3, 5]]
        );
        grid.read_all(&b, &fields, &stop).unwrap();
        assert!(grid.select(&Selection::Time("0".into())).is_err());
        grid.select(&Selection::Row(2)).unwrap();
        let estimates = grid
            .estimates(
                &[a.clone(), b.clone()],
                &fields,
                &[vec![sample(1), sample(2)], vec![sample(1), sample(2)]],
                &stop,
            )
            .unwrap();
        assert_eq!((estimates[0][0].mean, estimates[1][0].mean), (15., 4.));
        grid.select(&Selection::Last).unwrap();
        assert_eq!(grid.rows, [2]);
        for bad in [
            first.replace("0,3", "0.0,3"),
            first.replace("0,3", "2,3"),
            first.replace("0,3,14\n", ""),
            first.replace("Time (s)", "Time (ms)"),
            first.replace("x(b)", "x(a)"),
            first.replace("x(b)", "other"),
        ] {
            fs::write(&b, bad).unwrap();
            assert!(grid.read_all(&b, &fields, &stop).is_err());
        }
        // Preserve a repeated non-boundary frame after removing only the shared endpoint.
        let mut scratch = super::super::trajectory::Scratch::default();
        fs::write(&b, "Time (s),x(a),x(b)\n1,5,16\n1,5,16\n2,7,18\n").unwrap();
        let paths = [a, b.clone()];
        let joined = scratch.join(&root, &paths).unwrap();
        assert_eq!(
            fs::read_to_string(joined).unwrap(),
            format!("{first}1,5,16\n2,7,18\n")
        );
        fs::write(&b, "Time (s),x(a),x(b)\n1,5,17\n").unwrap();
        assert!(scratch.join(&root, &paths).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    fn sample(n: u64) -> Observation {
        Observation {
            id: format!("t{n}"),
            seed: n as u32,
            counts: vec![n, n + 1],
            sources: vec![],
        }
    }

    #[test]
    fn fixed_table_keeps_rows_and_independent_sample_sizes() {
        let dir = std::env::temp_dir().join(format!("experiment-table-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let mut grid = Grid::default();
        let mut paths = vec![];
        let mut samples = vec![];
        for n in 1..=3 {
            let path = dir.join(n.to_string()).display().to_string();
            fs::write(&path, format!("Time (s),A(c)\n0,{n}\n0,{}\n", n + 1)).unwrap();
            let o = sample(n);
            assert_eq!(grid.read(&path, "A(c)", &Selection::All).unwrap(), o.counts);
            paths.push(path);
            samples.push(o);
        }
        assert_eq!(grid.rows, [0, 1]);
        assert_eq!(grid.times, ["0", "0"]);
        assert!(Grid::default()
            .read(&paths[0], "A(c)", &Selection::Time("0".into()))
            .unwrap_err()
            .contains("repeated"));
        assert_eq!(
            Grid::default()
                .read(&paths[0], "A(c)", &Selection::Row(2))
                .unwrap(),
            [2]
        );
        assert!(grid.read(&paths[0], "missing", &Selection::All).is_err());
        assert!(grid.single(&[], "A(c)", &[]).unwrap().is_empty());
        let single = grid.single(&paths[..1], "A(c)", &samples[..1]).unwrap();
        assert_eq!(
            (single[0].mean, single[0].sd, single[0].sem),
            (1., None, None)
        );
        let mut pts = grid.single(&paths, "A(c)", &samples).unwrap();
        assert_eq!(
            (pts[0].mean, pts[1].mean, pts[0].sd, pts[0].sem),
            (2., 3., Some(1.), Some(1. / 3_f64.sqrt()))
        );
        pts[0].contrast(0.);
        assert_eq!((pts[0].difference, pts[0].percent), (Some(2.), None));
        pts[0].contrast(4.);
        pts[1].contrast(2.);
        assert_eq!((pts[0].difference, pts[0].percent), (Some(-2.), Some(-50.)));
        assert_eq!((pts[1].difference, pts[1].percent), (Some(1.), Some(50.)));
        for invalid in [
            "Time (s),A(c)\n0,1\n1,2\n",
            "Time (s),A(c)\n0,1\n0.0,2\n",
            "Time (s),A(c),X\n0,1,2\n0,2,3\n",
        ] {
            let path = dir.join("invalid");
            fs::write(&path, invalid).unwrap();
            assert!(grid
                .read(path.to_str().unwrap(), "A(c)", &Selection::All)
                .unwrap_err()
                .contains("grids"));
        }
        for entry in fs::read_dir(&dir).unwrap() {
            fs::remove_file(entry.unwrap().path()).unwrap();
        }
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn ordered_and_reversed_slope_and_reasons_for_no_slope() {
        let mut p=Plan::from_design(r#"{"format":"groove-design/1","input":"model.inp","coordinates":"coords.txt","column":"A(c)","scan":{"field":"offRatekb","values":[1500000000,1000000000,500000000]},"replicas":3,"seed":123}"#,Path::new("tests/fixtures/sites/replay")).unwrap();
        let mut groups = [8., 4., 2.]
            .into_iter()
            .map(|mean| Group {
                name: String::new(),
                parameters: String::new(),
                planned: 3,
                completed: 3,
                excluded: vec![],
                observations: vec![sample(1), sample(2), sample(3)],
                points: vec![Point {
                    mean,
                    sd: Some(1.),
                    sem: Some(1. / 3_f64.sqrt()),
                    difference: None,
                    percent: None,
                }],
            })
            .collect::<Vec<_>>();
        assert_eq!(
            sensitivity(&p, &groups).unwrap(),
            ("copies / (s^-1)".into(), vec![6e-9])
        );
        p.groups.reverse();
        groups.reverse();
        assert_eq!(sensitivity(&p, &groups).unwrap().1, [6e-9]);
        for tuple in [(1., 2., 4.), (2., 2., 3.), (1., 2., 2.), (1., 3., 2.)] {
            assert!(spacing(tuple.0, tuple.1, tuple.2).is_err());
        }
        assert!(spacing(0.1, 0.2, 0.3).is_ok());
        groups[1].observations.truncate(1);
        assert!(sensitivity(&p, &groups).unwrap_err().contains("two"));
        groups[1].observations.push(sample(2));
        let extra = p.groups[0].changes[0].clone();
        p.groups[0].changes.push(extra);
        assert!(sensitivity(&p, &groups).unwrap_err().contains("one scalar"));
        p.groups[0].changes.pop();
        p.groups[0].changes[0].unit = None;
        assert!(sensitivity(&p, &groups).unwrap_err().contains("unit"));
        p.groups.pop();
        assert!(sensitivity(&p, &groups[..2]).unwrap_err().contains("three"));
    }
}
