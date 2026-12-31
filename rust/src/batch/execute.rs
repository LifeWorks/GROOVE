use super::{
    effective, env, fs, resolve_file,
    snapshot::{self, Plan},
    Batch, Path, PathBuf, Result,
};
use crate::{fields::json, read};
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Mutex,
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub struct Outcome {
    pub index: u32,
    pub directory: PathBuf,
    pub code: Option<i32>,
    pub receipt: String,
}

#[derive(Default)]
struct Event {
    name: &'static str,
    started: Option<u64>,
    elapsed: Option<f64>,
    code: Option<i32>,
    child_pid: Option<u32>,
    error: Option<String>,
}

fn number<T: ToString>(value: Option<T>) -> String {
    value.map_or_else(|| "null".into(), |v| v.to_string())
}

impl Plan {
    fn save(&self, batch: &Batch, exe: &Path, event: &Event) -> Result<String> {
        let args = std::iter::once(json(&exe.to_string_lossy()))
            .chain(self.args.iter().map(|s| json(s)))
            .collect::<Vec<_>>()
            .join(",");
        let initial = self.seed.or(self.inherited);
        let env_keys = batch
            .environment
            .keys()
            .map(|s| json(s))
            .collect::<Vec<_>>()
            .join(",");
        let raw = format!(
            concat!(
                "{{\"index\":{},\"status\":{},\"directory\":{},\"command\":[{}],",
                "\"stream\":{},\"seed\":{},\"effective_seed\":{},\"initial_seed\":{},\"checkpoint\":{},",
                "\"profile\":{},\"job_id\":{},\"limit\":{},\"environment_keys\":[{}],",
                "{}\"started_unix\":{},\"elapsed_s\":{},\"exit\":{},\"error\":{},",
                "\"log\":\"output.log\",\"groove_version\":{}}}"
            ),
            self.index,
            json(event.name),
            json(&self.dir.to_string_lossy()),
            args,
            json(self.stream),
            number(self.seed),
            number(initial.map(effective)),
            number(initial),
            self.source
                .as_ref()
                .map_or_else(|| "null".into(), |p| json(&p.to_string_lossy())),
            json(if self.optimized { "1.4" } else { "original" }),
            env::var("PBS_JOBID")
                .ok()
                .as_deref()
                .map(json)
                .unwrap_or_else(|| "null".into()),
            batch.jobs,
            env_keys,
            // Keep the ordinary batch receipt unchanged. Only supervised
            // children have a PID that the recovery workflow can review.
            event.child_pid.map(|pid| format!("\"child_pid\":{pid},")).unwrap_or_default(),
            number(event.started),
            number(event.elapsed),
            number(event.code),
            event
                .error
                .as_deref()
                .map(json)
                .unwrap_or_else(|| "null".into()),
            json(env!("CARGO_PKG_VERSION"))
        );
        let tmp = self.dir.join(".run.json");
        fs::write(&tmp, format!("{raw}\n"))
            .and_then(|()| fs::rename(tmp, self.dir.join("run.json")))
            .map_err(|e| format!("{}: {e}", self.dir.display()))?;
        Ok(raw)
    }

    fn execute(&self, batch: &Batch, exe: &Path, stop: Option<&AtomicBool>) -> Result<Outcome> {
        let start = Instant::now();
        let mut event = Event {
            name: "running",
            started: Some(
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs(),
            ),
            ..Default::default()
        };
        self.save(batch, exe, &event)?;
        let log_path = self.dir.join("output.log");
        let mut launch = || {
            let log = fs::File::create(&log_path)?;
            let mut command = Command::new(exe);
            command
                .args(&self.args)
                .current_dir(&self.dir)
                .envs(&batch.environment)
                .stdin(Stdio::null())
                .stdout(log.try_clone()?)
                .stderr(log);
            let Some(stop) = stop else {
                return command.status().map(Some);
            };
            if stop.load(Ordering::Relaxed) {
                return Ok(None);
            }
            let mut child = command.spawn()?;
            event.child_pid = Some(child.id());
            if let Err(e) = self.save(batch, exe, &event) {
                let _ = child.kill();
                let _ = child.wait();
                return Err(std::io::Error::other(e));
            }
            loop {
                if let Some(status) = child.try_wait()? {
                    return Ok(Some(status));
                }
                if stop.load(Ordering::Relaxed) {
                    // The child may have exited between the poll and the request.
                    let killed = child.kill();
                    let exit = child.wait()?;
                    if exit.code().is_some() {
                        return Ok(Some(exit));
                    }
                    killed?;
                    return Ok(None);
                }
                thread::sleep(Duration::from_millis(40));
            }
        };
        let result = launch();
        event.name = "failed";
        match result {
            Ok(None) => {
                event.name = "cancelled";
                event.error = Some("cancelled by user".to_owned());
            }
            Ok(Some(exit)) => {
                event.code = exit.code();
                if exit.success() {
                    event.name = "completed"
                } else {
                    event.error = Some(exit.to_string());
                }
            }
            Err(e) => {
                event.error = Some(e.to_string());
                if let Ok(mut f) = fs::OpenOptions::new().append(true).open(&log_path) {
                    let _ = writeln!(f, "{}: {e}", exe.display());
                }
            }
        }
        event.elapsed = Some(start.elapsed().as_secs_f64());
        let receipt = self.save(batch, exe, &event)?;
        Ok(Outcome {
            index: self.index,
            directory: self.dir.clone(),
            code: event.code,
            receipt,
        })
    }
}

impl Batch {
    /// Return all outcomes in request order, including failed solver exits.
    /// Configuration or journal errors are returned separately.
    pub fn run(&self) -> Result<Vec<Outcome>> {
        self.run_with_stop(None)
    }

    /// An optional stop request for the desktop runner. Each active child is
    /// joined before its final receipt. A stopped queue never starts new jobs.
    pub fn run_with_stop(&self, stop: Option<&AtomicBool>) -> Result<Vec<Outcome>> {
        let exe = resolve_file(&self.executable)?;
        let plans = snapshot::plan(self)?;
        fs::create_dir_all(&self.output).map_err(|e| format!("{}: {e}", self.output.display()))?;
        for p in &plans {
            p.stage()?;
            p.save(
                self,
                &exe,
                &Event {
                    name: "ready",
                    ..Default::default()
                },
            )?;
        }
        let next = AtomicUsize::new(0);
        let results = Mutex::new(Vec::with_capacity(plans.len()));
        thread::scope(|group| {
            for _ in 0..self.jobs.min(plans.len()) {
                group.spawn(|| loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(plan) = plans.get(i) else { break };
                    let result = plan.execute(self, &exe, stop);
                    results.lock().unwrap().push((i, result));
                });
            }
        });
        let mut results = results.into_inner().unwrap();
        results.sort_unstable_by_key(|(i, _)| *i);
        results.into_iter().map(|(_, outcome)| outcome).collect()
    }
}

/// Read the latest snapshots without following any directories below DATA.
pub fn status(root: &Path) -> Result<Vec<String>> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(root).map_err(|e| format!("{}: {e}", root.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let Ok(id) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        if !entry.file_type().map_err(|e| e.to_string())?.is_dir() {
            continue;
        }
        let dir = entry.path();
        paths.push((id, PathBuf::new(), dir.join("run.json")));
        for child in fs::read_dir(&dir).map_err(|e| e.to_string())? {
            let child = child.map_err(|e| e.to_string())?;
            if child.file_name() != "DATA" && child.file_type().map_err(|e| e.to_string())?.is_dir()
            {
                paths.push((id, child.file_name().into(), child.path().join("run.json")));
            }
        }
    }
    paths.sort();
    paths
        .into_iter()
        .filter(|(_, _, p)| p.is_file())
        .map(|(_, _, p)| read(&p).map(|s| s.trim_end().to_owned()))
        .collect()
}
