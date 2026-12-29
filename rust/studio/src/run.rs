//! Local scheduling and history. Only the Rust batch runner launches a child.
use crate::{
    project::{Record, default_output, display, filename},
    task::{Result, Task, io},
};
use eframe::egui::Context;
use nerdss_rs::{
    Model, Simulation,
    batch::{self, Batch, Preview, Resume, Seeds},
    editor,
};
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs,
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Strategy {
    #[default]
    Automatic,
    Index,
    First,
    List,
}
impl Strategy {
    pub fn title(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::Index => "By index",
            Self::First => "First seed",
            Self::List => "Seed list",
        }
    }
    fn streams(self, value: &str, n: usize) -> Result<Seeds> {
        let seed = |s: &str| {
            s.trim()
                .parse::<u32>()
                .map_err(|_| "Each seed must be an integer from 0 to 4294967295.".to_owned())
        };
        Ok(match self {
            Self::Automatic => {
                let mut seeds = Vec::with_capacity(n);
                let mut seen = BTreeSet::new();
                while seeds.len() < n {
                    let v = getrandom::u32().map_err(|e| {
                        format!("Unable to choose seeds. Select explicit seeds ({e}).")
                    })?;
                    if v != 0 && seen.insert(v) {
                        seeds.push(v);
                    }
                }
                Seeds::Explicit(seeds)
            }
            Self::Index => Seeds::ByIndex,
            Self::First => Seeds::First(seed(value)?),
            Self::List => Seeds::Explicit(value.split(',').map(seed).collect::<Result<_>>()?),
        })
    }
}
#[derive(Clone, PartialEq, Debug)]
pub struct Continuation {
    pub index: u32,
    pub from: Option<String>,
    pub dir: PathBuf,
}
#[derive(Clone, PartialEq, Debug)]
pub struct Config {
    pub exe: String,
    pub input: String,
    pub out: String,
    pub coords: String,
    pub until: String,
    pub jobs: String,
    pub number: String,
    pub workers: String,
    pub strategy: Strategy,
    pub seed: String,
    pub optimized: bool,
    pub resume: Option<Continuation>,
    pub segment: String,
}

pub fn executable() -> Option<PathBuf> {
    let here = std::env::current_exe().ok();
    let dir = here.as_deref().and_then(Path::parent);
    #[cfg(target_os = "windows")]
    if let Some(exe) = dir.map(|p| p.join("groove.exe")).filter(|p| p.is_file()) {
        return Some(exe);
    }
    batch::resolve(None, dir, false).ok()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            exe: executable()
                .map(|p| display(&p))
                .unwrap_or_else(|| "groove".into()),
            input: String::new(),
            out: String::new(),
            coords: String::new(),
            until: String::new(),
            jobs: "1".into(),
            number: "1".into(),
            workers: "1".into(),
            strategy: Strategy::Automatic,
            seed: String::new(),
            optimized: false,
            resume: None,
            segment: "part-001".into(),
        }
    }
}

impl Config {
    pub fn fresh(&mut self, root: &Path, model: &Path, optimized: bool, coords: Option<&Path>) {
        *self = Self {
            exe: self.exe.clone(),
            input: display(model),
            out: display(&default_output(root, "runs")),
            optimized,
            coords: coords.map(display).unwrap_or_default(),
            ..Self::default()
        };
    }
    pub fn replay(&mut self, root: &Path, r: &Record) -> Result<()> {
        if r.receipt["stream"] != "seed" {
            return Err("For exact replay, select the original fresh experiment.".into());
        }
        let model = r
            .arg("-f")
            .ok_or("Missing a staged model. Open a fresh run receipt.")?;
        let seed = r.seed().ok_or("Missing the original seed")?;
        let coords = r.arg("-c").map(|s| r.run.path.join(s));
        self.fresh(
            root,
            &r.run.path.join(model),
            r.receipt["profile"] == "1.4",
            coords.as_deref(),
        );
        self.until = r.arg("--until").unwrap_or("").to_owned();
        self.strategy = Strategy::First;
        self.seed = seed.to_string();
        Ok(())
    }

    pub fn continuation(&mut self, r: &Record) -> Result<()> {
        let saved = &r.run.path;
        if !saved.join("DATA/restart.rsdat").is_file() || !saved.join("groove.input").is_file() {
            return Err("Choose a run with DATA/restart.rsdat and groove.input. Use groove restart for standalone inputs and historical C++ snapshots.".into());
        }
        let meta = fs::read_to_string(saved.join("groove.input")).map_err(io)?;
        let mut fields = meta.lines();
        let name = fields.next().ok_or("Missing model name")?;
        let optimized = fields.next() == Some("true");
        let index = r.receipt["index"]
            .as_u64()
            .and_then(|v| u32::try_from(v).ok())
            .ok_or("Missing run index")?;
        let (dir, from) = if r.receipt["stream"] == "native_checkpoint" {
            (
                saved.parent().ok_or("Missing parent")?,
                Some(filename(saved)),
            )
        } else {
            (saved.as_path(), None)
        };
        if filename(dir) != index.to_string() {
            return Err("The selected folder no longer matches the saved replica number.".into());
        }
        let output = dir.parent().ok_or("Missing run directory")?;
        *self = Self {
            exe: self.exe.clone(),
            input: display(&saved.join(name)),
            out: display(output),
            optimized,
            resume: Some(Continuation {
                dir: saved.to_owned(),
                index,
                from,
            }),
            segment: filename(&default_output(dir, "part")),
            ..Self::default()
        };
        Ok(())
    }

    pub fn prepare(&self) -> Result<Plan> {
        if self.out.trim().is_empty() {
            return Err("Choose a new output directory.".into());
        }
        let exe = batch::resolve(Some(Path::new(&self.exe)), None, false)?;
        let program = filename(&exe);
        if program.contains("mpi")
            || program.contains("hybrid")
            || program == "groove-studio"
            || program.starts_with("nerdss-data")
        {
            return Err("Choose groove or groove-rayon for local execution. Use the parallel launch guide for MPI and hybrid runs.".into());
        }
        let mut b = Batch::new(exe, PathBuf::from(&self.out));
        let positive = |s: &str, what: &str| {
            s.trim()
                .parse::<usize>()
                .ok()
                .filter(|&k| k != 0)
                .ok_or_else(|| format!("{what} must be a positive integer."))
        };
        if program.contains("rayon") {
            b.environment.insert(
                "RAYON_NUM_THREADS".into(),
                positive(&self.workers, "Workers")?.to_string(),
            );
        }
        if !self.until.trim().is_empty() {
            b.until = Some(
                self.until
                    .trim()
                    .parse()
                    .map_err(|_| "Enter a nonnegative absolute final step.")?,
            );
        }
        if let Some(parent) = &self.resume {
            b.indices = vec![parent.index];
            b.resume = Some(Resume {
                name: self.segment.clone(),
                from: parent.from.clone(),
                legacy: false,
            });
        } else {
            if self.input.trim().is_empty() {
                return Err("Select a checked .inp deck first.".into());
            }
            let n = positive(&self.number, "Replicas")?;
            if n > 10000 {
                return Err(
                    "For more than 10,000 runs, use groove batch or split the study.".into(),
                );
            }
            b.input = Some(PathBuf::from(&self.input));
            b.optimized = self.optimized;
            if !self.coords.is_empty() {
                b.coordinates = Some(PathBuf::from(&self.coords));
            }
            b.indices = (1..=n as u32).collect();
            b.jobs = positive(&self.jobs, "Concurrent jobs")?;
            b.seeds = self.strategy.streams(&self.seed, n)?;
        }
        let launches = b.preview()?;
        let first = &launches[0];
        let path = first
            .input
            .as_deref()
            .ok_or("A native run requires a model.")?;
        let text = fs::read_to_string(path).map_err(io)?;
        let report = editor::check_draft(path, &text, first.optimized)?;
        let limit = report
            .last_step
            .ok_or("Select an .inp deck rather than a template.")?;
        let target = b.until.unwrap_or(limit);
        let initial = if let Some(checkpoint) = &first.checkpoint {
            let model = if first.optimized {
                Model::load_optimized(path)?
            } else {
                Model::load(path)?
            };
            let restored = Simulation::restore(&model, checkpoint)?;
            let start = restored.iteration();
            if target <= start {
                return Err(format!(
                    "The saved checkpoint is at {start}. Choose a later absolute step up to {limit}."
                ));
            }
            start
        } else {
            0
        };
        if target > limit {
            return Err(format!(
                "The serial endpoint is {limit} (nItr − 1). Reduce the final step."
            ));
        }
        Ok(Plan {
            config: self.clone(),
            batch: b,
            launches,
            target,
            initial,
            dt: report.step_us.unwrap(),
            notes: report.notes,
            text,
        })
    }
}

#[derive(Clone)]
pub struct Plan {
    pub config: Config,
    batch: Batch,
    pub launches: Vec<Preview>,
    pub target: u64,
    pub initial: u64,
    pub dt: f64,
    pub notes: Vec<String>,
    text: String,
}
fn shell(s: &str) -> String {
    if !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/_.-".contains(&b))
    {
        s.to_owned()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}
impl Plan {
    pub fn command(&self, i: usize) -> String {
        let p = &self.launches[i];
        format!(
            "cd {} && {}{}",
            shell(&display(&p.directory)),
            self.batch
                .environment
                .iter()
                .map(|(k, v)| format!("{k}={} ", shell(v)))
                .collect::<String>(),
            p.command
                .iter()
                .map(|s| shell(s))
                .collect::<Vec<_>>()
                .join(" ")
        )
    }
    fn start(&self, ctx: &Context) -> Task<Vec<Record>> {
        let plan = self.clone();
        Task::start(ctx, "Local simulation", move |stop| {
            if fs::read_to_string(plan.launches[0].input.as_ref().unwrap()).map_err(io)?
                != plan.text
            {
                return Err(
                    "Input changed after preview. Inspect the model and preview again.".into(),
                );
            }
            let root = plan.batch.output.clone();
            let results = plan.batch.run_with_stop(Some(stop))?;
            Ok(results
                .into_iter()
                .map(|o| {
                    let path = o.directory;
                    let relative = path
                        .strip_prefix(&root)
                        .map(display)
                        .unwrap_or_else(|_| filename(&path));
                    Record::read(nerdss_rs::analysis::Run {
                        id: filename(&path),
                        path,
                        relative,
                    })
                })
                .collect())
        })
    }
}

#[derive(Default, Clone)]
pub struct Reading {
    pub status: String,
    pub step: Option<u64>,
    pub percent: u8,
    pub tail: String,
    pub elapsed: Option<f64>,
}
pub fn tail(path: &Path) -> String {
    let Ok(mut f) = fs::File::open(path) else {
        return String::new();
    };
    let mut bytes = Vec::new();
    let at = f.metadata().map_or(0, |m| m.len().saturating_sub(16384));
    if f.seek(SeekFrom::Start(at))
        .and_then(|_| f.take(16384).read_to_end(&mut bytes))
        .is_err()
    {
        return String::new();
    }
    String::from_utf8_lossy(&bytes).into_owned()
}
fn sample(p: &Preview, dt: f64, target: u64, logs: bool) -> Reading {
    let dir = &p.directory;
    let v = fs::read(dir.join("run.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .unwrap_or_default();
    let status = v["status"].as_str().unwrap_or("Preparing").to_owned();
    let (step, percent) = if status == "completed" {
        (Some(target), 100)
    } else {
        let s = batch::sampled_progress(&dir.join("DATA/copy_numbers_time.dat"), dt, target)
            .unwrap_or_default();
        (s.sampled_step, s.percent)
    };
    Reading {
        status,
        step,
        percent,
        tail: if logs {
            tail(&dir.join("output.log"))
        } else {
            String::new()
        },
        elapsed: v["elapsed_s"].as_f64(),
    }
}

#[derive(Default)]
pub struct Manager {
    pub config: Config,
    pub ready: Option<Plan>,
    pub preparing: Option<Task<Plan>>,
    pub active: Option<Task<Vec<Record>>>,
    pub reading: Vec<Reading>,
    live: Option<Task<Vec<Reading>>>,
    pub current: usize,
    started: Option<Instant>,
    last: Option<Instant>,
    pub finished: Vec<Record>,
    pub status: String,
    pub stopping: bool,
    pub inspect: bool,
}

impl Manager {
    pub fn running(&self) -> bool {
        self.active.is_some()
    }
    pub fn dirty(&self) -> bool {
        self.ready.as_ref().is_some_and(|p| p.config != self.config)
    }
    pub fn reset(&mut self) {
        if !self.running() {
            self.ready = None;
            self.preparing = None;
            self.reading.clear();
            self.finished.clear();
            self.current = 0;
            self.status.clear();
            self.inspect = false;
            self.live = None;
            self.started = None;
        }
    }
    pub fn prepare(&mut self, ctx: &Context) {
        if self.running() || self.preparing.is_some() {
            return;
        }
        let config = self.config.clone();
        self.reset();
        self.preparing = Some(Task::start(ctx, "Checking run", move |_| config.prepare()));
    }
    pub fn start(&mut self, ctx: &Context) -> Result<()> {
        if self.active.is_some() || !self.finished.is_empty() {
            return Err(
                "This batch has already started. Use a fresh directory for a new experiment."
                    .into(),
            );
        }
        if self.dirty() {
            return Err("Configuration changed. Preview the run again.".into());
        }
        let plan = self
            .ready
            .as_ref()
            .ok_or("Preview and check the run before starting.")?;
        self.status = "Running".to_owned();
        self.started = Some(Instant::now());
        self.last = None;
        self.stopping = false;
        self.reading = vec![Reading::default(); plan.launches.len()];
        self.inspect = true;
        self.active = Some(plan.start(ctx));
        Ok(())
    }
    pub fn stop(&mut self) {
        if let Some(t) = &self.active {
            t.cancel();
            self.stopping = true;
            self.status = "Stopping".to_owned();
        }
    }
    pub fn elapsed(&self) -> Duration {
        self.started.map_or(Duration::ZERO, |t| t.elapsed())
    }
    pub fn poll(&mut self, ctx: &Context) -> Option<Result<String>> {
        if let Some(r) = self.preparing.as_ref().and_then(Task::poll) {
            self.preparing = None;
            match r {
                Err(e) => return Some(Err(e)),
                Ok(p) if self.config == p.config => {
                    self.ready = Some(p);
                    self.status = "Ready to start".to_owned();
                    return Some(Ok(
                        "Run checked. Review the staged commands and seeds.".to_owned()
                    ));
                }
                _ => return Some(Err("Configuration changed. Preview again.".into())),
            }
        }
        if let Some(result) = self.active.as_ref().and_then(Task::poll) {
            self.active = None;
            self.stopping = false;
            self.live = None;
            let plan = self.ready.as_ref().unwrap();
            match result {
                Err(e) => {
                    self.status = "Failed".into();
                    return Some(Err(e));
                }
                Ok(records) => {
                    self.finished = records;
                    self.status = if self.finished.iter().any(|r| r.state == "failed") {
                        "Failed"
                    } else if self.finished.iter().any(|r| r.state == "cancelled") {
                        "Cancelled"
                    } else if self.finished.iter().all(|r| r.state == "completed") {
                        "Completed"
                    } else {
                        "Incomplete"
                    }
                    .to_owned();
                    self.reading = plan
                        .launches
                        .iter()
                        .enumerate()
                        .map(|(i, p)| sample(p, plan.dt, plan.target, i == self.current))
                        .collect();
                    let message = format!(
                        "{}   •   {} run(s) in {}",
                        self.status,
                        self.finished.len(),
                        self.config.out
                    );
                    return Some(if self.status == "Failed" {
                        Err(message)
                    } else {
                        Ok(message)
                    });
                }
            }
        }
        if let Some(result) = self.live.as_ref().and_then(Task::poll) {
            self.live = None;
            if let Ok(r) = result {
                self.reading = r;
            }
        }
        if self.running() {
            ctx.request_repaint_after(Duration::from_millis(90));
            if self.live.is_none() && self.last.is_none_or(|t| t.elapsed().as_millis() >= 175) {
                self.last = Some(Instant::now());
                let plan = self.ready.as_ref().unwrap();
                let (launches, dt, target, current) =
                    (plan.launches.clone(), plan.dt, plan.target, self.current);
                self.live = Some(Task::start(ctx, "Reading progress", move |_| {
                    Ok(launches
                        .iter()
                        .enumerate()
                        .map(|(i, p)| sample(p, dt, target, i == current))
                        .collect())
                }));
            }
        }
        None
    }

    pub fn choose_replica(&mut self, i: usize) {
        self.current = i;
        if let (Some(r), Some(data)) = (self.finished.get(i), self.reading.get_mut(i)) {
            data.tail = tail(&r.run.path.join("output.log"));
        }
    }
}
pub fn save_records(records: &[Record], path: &Path) -> Result<()> {
    let mut out = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(io)?;
    writeln!(
        out,
        "index,status,initial_seed,effective_seed,stream,elapsed_s,directory,command"
    )
    .map_err(io)?;
    for r in records {
        let v = &r.receipt;
        let csv = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
        writeln!(
            out,
            "{},{},{},{},{},{},{},{}",
            v["index"],
            r.state,
            v["initial_seed"],
            v["effective_seed"],
            v["stream"].as_str().unwrap_or(""),
            v["elapsed_s"],
            csv(&display(&r.run.path)),
            csv(&v["command"].to_string())
        )
        .map_err(io)?;
    }
    out.flush().map_err(io)
}
