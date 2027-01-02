//! Compare independent *trajectories*. Join segments before calling the
//! existing estimator, and never use a retry or replay as an extra sample.
use super::{history, message, Plan, Result, Task};
use crate::analysis::{self, SegmentKind};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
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
#[derive(Debug)]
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
    pub(super) plan: String,
    pub(super) status: String,
}

struct Scratch(Vec<PathBuf>);
impl Scratch {
    fn join(&mut self, paths: &[String]) -> Result<String> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        if let [file] = paths {
            return Ok(file.clone());
        }
        let name = std::env::temp_dir().join(format!(
            "groove-segments-{}-{}-{}.csv",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut output = File::create_new(&name).map_err(message)?;
        self.0.push(name.clone());
        analysis::join_segments(SegmentKind::Counts, paths, &mut output)
            .map_err(|e| e.to_string())?;
        Ok(name.display().to_string())
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        for file in &self.0 {
            let _ = fs::remove_file(file);
        }
    }
}

#[derive(Default)]
struct Grid {
    header: Option<String>,
    times: Vec<String>,
    rows: Vec<usize>,
}

impl Grid {
    fn read(&mut self, path: &str, field: &str, selection: &Selection) -> Result<Vec<u64>> {
        let table = analysis::copy_numbers(path).map_err(|e| e.to_string())?;
        let matches: Vec<_> = table
            .fields
            .iter()
            .enumerate()
            .filter(|(_, f)| *f == field)
            .collect();
        let [(index, _)] = matches.as_slice() else {
            return Err(format!("missing or ambiguous count column {field:?}"));
        };
        // Keep the original timestamp strings. Float conversion would equate
        // two different grids and would lose repeated row identities.
        let mut lines = BufReader::new(File::open(path).map_err(message)?).lines();
        let header = lines
            .next()
            .ok_or("missing count header")?
            .map_err(message)?;
        let times = lines
            .map(|line| {
                line.map_err(message).and_then(|s| {
                    s.split_once(',')
                        .map(|(t, _)| t.to_owned())
                        .ok_or("missing count fields".into())
                })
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
            self.rows = match selection {
                Selection::All => (0..times.len()).collect(),
                Selection::Last => vec![times.len() - 1],
                Selection::Row(n) if (1..=times.len()).contains(n) => vec![*n - 1],
                Selection::Row(_) => return Err("choose a saved row numbered from 1".into()),
                Selection::Time(t) => {
                    let mut rows = times.iter().enumerate().filter(|(_, v)| *v == t);
                    let (i, _) = rows
                        .next()
                        .ok_or("choose an exact printed time in seconds or --row N")?;
                    if rows.next().is_some() {
                        return Err(
                            "repeated printed time. Select one occurrence with --row N".into()
                        );
                    }
                    vec![i]
                }
            };
            self.times = times;
            self.header = Some(header);
        }
        Ok(self
            .rows
            .iter()
            .map(|&i| table.columns[*index][i])
            .collect())
    }
    fn estimates(
        &self,
        paths: &[String],
        column: &str,
        samples: &[Observation],
    ) -> Result<Vec<Point>> {
        match samples {
            [] => Ok(vec![]),
            [one] => Ok(one
                .counts
                .iter()
                .map(|&v| Point {
                    mean: v as f64,
                    sd: None,
                    sem: None,
                    difference: None,
                    percent: None,
                })
                .collect()),
            _ => {
                let mut points = Vec::new();
                let mut row = 0;
                analysis::ensemble(paths, &[column], |stamp, _, v| {
                    if self.times.get(row).map(String::as_str) != Some(stamp)
                        || v.n != samples.len()
                    {
                        return Err("ensemble input changed while reading".into());
                    }
                    if self.rows.get(points.len()) == Some(&row) {
                        points.push(Point {
                            mean: v.mean,
                            sd: Some(v.sample_sd),
                            sem: Some(v.sem),
                            difference: None,
                            percent: None,
                        })
                    }
                    row += 1;
                    Ok(())
                })
                .map_err(|e| e.to_string())?;
                if points.len() != self.rows.len() || row != self.times.len() {
                    return Err("incomplete ensemble".into());
                }
                Ok(points)
            }
        }
    }
}

fn trajectory(
    root: &Path,
    plan: &Plan,
    t: &Task,
    used: &mut HashSet<String>,
    scratch: &mut Scratch,
) -> Result<(String, Vec<PathBuf>)> {
    let mut sources = vec![];
    let mut paths = vec![];
    for a in t.chain()? {
        let file = t.verify(root, plan, a, false)?;
        #[cfg(unix)]
        let key = {
            use std::os::unix::fs::MetadataExt;
            let m = file.metadata().map_err(message)?;
            format!("{}:{}", m.dev(), m.ino())
        };
        #[cfg(not(unix))]
        let key = file.canonicalize().map_err(message)?.display().to_string();
        if !used.insert(key) {
            return Err("repeated count file across tasks or segments".into());
        }
        paths.push(file.to_str().ok_or("expected UTF-8 path")?.to_owned());
        sources.push(a.directory.join(history::COUNTS));
    }
    Ok((scratch.join(&paths)?, sources))
}

fn summarize(
    root: &Path,
    plan: &Plan,
    tasks: &[Task],
    selection: &Selection,
) -> Result<(Vec<Group>, Grid)> {
    let mut grid = Grid::default();
    let mut used = HashSet::new();
    let mut groups = vec![];
    for (i, c) in plan.groups.iter().enumerate() {
        let mut scratch = Scratch(vec![]);
        let mut paths = vec![];
        let mut observations = vec![];
        let mut excluded = vec![];
        for task in tasks.iter().filter(|t| t.group == i) {
            if task.status() != "completed" {
                excluded.push((task.id.clone(), task.status().to_string()));
                continue;
            }
            let (path, sources) = trajectory(root, plan, task, &mut used, &mut scratch)
                .map_err(|e| format!("{}: {e}", task.id))?;
            let counts = grid
                .read(&path, &plan.column, selection)
                .map_err(|e| format!("{}: {e}", task.id))?;
            observations.push(Observation {
                id: task.id.clone(),
                seed: task.seed,
                counts,
                sources,
            });
            paths.push(path);
        }
        let points = grid.estimates(&paths, &plan.column, &observations)?;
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
        let parameters = changes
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
            .join(", ");
        groups.push(Group {
            name: c.name.clone(),
            parameters,
            planned: c.seeds.len(),
            completed: observations.len(),
            observations,
            excluded,
            points,
        });
    }
    if let Some(header) = &grid.header {
        if !header
            .split(',')
            .skip(1)
            .eq(plan.headings().iter().map(String::as_str))
        {
            return Err(
                "count header differs from the frozen model. Check the original study".into(),
            );
        }
    }
    Ok((groups, grid))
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
        let _guard = history::reader(root, self)?;
        if Self::open(root)?.document != self.document {
            return Err("plan changed since review".into());
        }
        let tasks = self.tasks(root, false)?;
        let complete = tasks.iter().all(|t| t.status() == "completed");
        if !complete && !partial {
            let reasons = tasks
                .iter()
                .filter(|t| t.status() != "completed")
                .map(|t| format!("{} {}", t.id, t.status()))
                .collect::<Vec<_>>();
            return Err(format!(
                "incomplete study: {}. Use status or compare --partial for descriptive results",
                reasons.join(", ")
            ));
        }
        let (mut groups, grid) = summarize(root, self, &tasks, selection)?;
        let mut slopes = vec![];
        let mut slope_unit = None;
        let mut slope_reason = None;
        if complete {
            let baseline = groups[self.baseline].points.clone();
            for group in &mut groups {
                for (point, b) in group.points.iter_mut().zip(&baseline) {
                    point.contrast(b.mean)
                }
            }
            match sensitivity(self, &groups) {
                Ok((unit, values)) => {
                    slope_unit = Some(unit);
                    slopes = values
                }
                Err(reason) => slope_reason = Some(reason),
            }
        } else {
            slope_reason = Some("incomplete study. Contrasts withheld".into())
        }
        let times = grid.rows.iter().map(|&i| grid.times[i].clone()).collect();
        let rows = grid.rows.into_iter().map(|i| i + 1).collect();
        Ok(Report {
            plan_id: self.id.clone(),
            column: self.column.clone(),
            baseline: self.baseline,
            groups,
            times,
            rows,
            slopes,
            slope_unit,
            slope_reason,
            complete,
            plan: self.json(),
            status: self.status_json(root)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(grid.estimates(&[], "A(c)", &[]).unwrap().is_empty());
        let single = grid.estimates(&paths[..1], "A(c)", &samples[..1]).unwrap();
        assert_eq!(
            (single[0].mean, single[0].sd, single[0].sem),
            (1., None, None)
        );
        let mut pts = grid.estimates(&paths, "A(c)", &samples).unwrap();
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
        p.groups[0].changes[0].unit = None;
        assert!(sensitivity(&p, &groups).unwrap_err().contains("unit"));
        p.groups.pop();
        assert!(sensitivity(&p, &groups[..2]).unwrap_err().contains("three"));
    }
}
