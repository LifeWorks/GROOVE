//! Resolve experiment history once per request. The shared lock and any
//! joined files live until the final estimator callback returns.
use super::{history, message, Plan, Result, Task, J};
use crate::analysis::{self, SegmentKind};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

#[derive(Clone, Debug)]
pub struct Segment {
    pub attempt: usize,
    pub parent: Option<usize>,
    pub file: PathBuf,
    /// Inclusive one-based positions. Adjacent intervals overlap at one row.
    pub first: usize,
    pub last: usize,
    pub version: Option<String>,
    pub revision: Option<String>,
    pub job: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Trace {
    pub condition: String,
    pub task: String,
    pub replica: usize,
    pub seed: u32,
    pub effective_seed: u32,
    pub selected: usize,
    pub segments: Vec<Segment>,
}

impl Trace {
    /// First match owns the retained value. Any further matches record raw
    /// endpoint copies, even across a chain of one-row continuations.
    pub fn origins(&self, row: usize) -> impl Iterator<Item = (&Segment, usize)> {
        self.segments
            .iter()
            .filter(move |s| (s.first..=s.last).contains(&row))
            .map(move |s| (s, row - s.first + 1))
    }
}

#[derive(Default)]
pub(super) struct Scratch(Vec<PathBuf>);

impl Scratch {
    pub(super) fn join(&mut self, root: &Path, paths: &[String]) -> Result<String> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        if let [file] = paths {
            return Ok(file.clone());
        }
        let temp = std::env::temp_dir().canonicalize().map_err(message)?;
        if temp.starts_with(root) {
            return Err("choose a temporary directory outside the original study".into());
        }
        let name = temp.join(format!(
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
        #[cfg(test)]
        calls::JOINS.with(|n| n.set(n.get() + 1));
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

pub(super) struct Input {
    pub path: String,
    pub trace: Trace,
}

pub(super) struct Snapshot {
    _guard: File,
    pub root: PathBuf,
    pub tasks: Vec<Task>,
    pub complete: bool,
    pub groups: Vec<Vec<Input>>,
    _scratch: Scratch,
}

pub(super) fn running(stop: &AtomicBool) -> Result<()> {
    if stop.load(Ordering::Relaxed) {
        return Err("Review cancelled".into());
    }
    Ok(())
}

impl Snapshot {
    pub fn open(plan: &Plan, root: &Path, partial: bool, stop: &AtomicBool) -> Result<Self> {
        running(stop)?;
        let root = root.canonicalize().map_err(message)?;
        let guard = history::reader(&root, plan)?;
        if Plan::open(&root)?.document != plan.document {
            return Err("plan changed since review".into());
        }
        let tasks = plan.tasks(&root, false)?;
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
        let mut used = HashSet::new();
        let mut scratch = Scratch::default();
        let mut groups: Vec<Vec<Input>> = plan.groups.iter().map(|_| Vec::new()).collect();
        for task in tasks.iter().filter(|t| t.status() == "completed") {
            running(stop)?;
            let input = trajectory(&root, plan, task, &mut used, &mut scratch, stop)
                .map_err(|e| format!("{}: {e}", task.id))?;
            groups[task.group].push(input);
        }
        Ok(Self {
            _guard: guard,
            root,
            tasks,
            complete,
            groups,
            _scratch: scratch,
        })
    }
}

fn trajectory(
    root: &Path,
    plan: &Plan,
    t: &Task,
    used: &mut HashSet<String>,
    scratch: &mut Scratch,
    stop: &AtomicBool,
) -> Result<Input> {
    let mut segments = Vec::new();
    let mut paths = Vec::new();
    let mut first = 1;
    for a in t.chain()? {
        running(stop)?;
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
        let mut reader = BufReader::new(File::open(&file).map_err(message)?).lines();
        let header = reader
            .next()
            .ok_or("missing count header")?
            .map_err(message)?;
        if !header
            .split(',')
            .eq(std::iter::once("Time (s)").chain(plan.headings().iter().map(String::as_str)))
        {
            return Err(
                "count header or unit differs from the frozen model. Check the original study"
                    .into(),
            );
        }
        let mut rows = 0;
        for row in reader {
            running(stop)?;
            row.map_err(message)?;
            rows += 1;
        }
        if rows == 0 {
            return Err("no complete count samples".into());
        }
        let last = first + rows - 1;
        let attr = |k: &str| -> Result<Option<String>> {
            match a.request.fields()?.get(k) {
                None | Some(J::Null) => Ok(None),
                Some(v) => Ok(Some(v.string()?.to_owned())),
            }
        };
        segments.push(Segment {
            attempt: a.number,
            parent: a.parent,
            file: a.directory.join(history::COUNTS),
            first,
            last,
            version: attr("version")?,
            revision: attr("revision")?,
            job: attr("job_id")?,
        });
        first = last;
        paths.push(file.to_str().ok_or("expected UTF-8 path")?.to_owned());
    }
    let path = scratch.join(root, &paths)?;
    let trace = Trace {
        task: t.id.clone(),
        condition: plan.groups[t.group].name.clone(),
        replica: t.replica,
        seed: t.seed,
        effective_seed: crate::batch::effective(t.seed),
        selected: segments.last().ok_or("no source segments")?.attempt,
        segments,
    };
    Ok(Input { path, trace })
}

#[cfg(test)]
pub(super) mod calls {
    use std::{cell::Cell, sync::atomic::AtomicUsize};
    thread_local! {
        pub static CHAINS:Cell<usize>=const { Cell::new(0) };
        pub static JOINS:Cell<usize>=const { Cell::new(0) };
        pub static ENSEMBLES:Cell<usize>=const { Cell::new(0) };
    }
    pub static LAUNCHES: AtomicUsize = AtomicUsize::new(0);
}
