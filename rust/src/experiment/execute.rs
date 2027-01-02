//! Local serial runs with a study-wide concurrency budget. A retry creates a
//! new attempt. A continuation inherits the selected checkpoint's exact state.
use super::{
    create,
    history::{self, digest, publish, COUNTS, RESTART},
    identity, integer, message, object, parse, string, Plan, Result, Task, J,
};
use crate::{
    batch::{Batch, Resume, Seeds},
    read,
};
use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Mutex,
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Run,
    Resume,
    Retry,
    Continue,
    Replay,
}
impl Action {
    fn name(self) -> &'static str {
        match self {
            Self::Run => "run",
            Self::Resume => "resume",
            Self::Retry => "retry",
            Self::Continue => "continue",
            Self::Replay => "replay",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Execution {
    pub action: Action,
    pub executable: PathBuf,
    pub task: Option<String>,
    pub jobs: Option<usize>,
    pub until: Option<u64>,
    pub reviewed: bool,
}
impl Execution {
    pub fn new(action: Action, executable: PathBuf) -> Self {
        Self {
            action,
            executable,
            task: None,
            jobs: None,
            until: None,
            reviewed: false,
        }
    }
}
fn now() -> J {
    J::Int(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i128,
    )
}
fn host() -> String {
    fs::read_to_string("/proc/sys/kernel/hostname")
        .ok()
        .or_else(|| env::var("HOSTNAME").ok())
        .unwrap_or_default()
        .trim()
        .to_string()
}
fn job_id() -> J {
    env::var("PBS_JOBID").map_or(J::Null, string)
}

fn review_interruption(root: &Path, task: &Task) -> Result<()> {
    let a = task.selected().ok_or("no interrupted attempt")?;
    let old = a.request.get("job_id")?;
    if old != &J::Null && old != &job_id() {
        let id = old.string()?;
        if !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
            || !id.starts_with(|c: char| c.is_ascii_digit())
        {
            return Err("check prior scheduler job ID".into());
        }
        if let Ok(output) = std::process::Command::new("qstat")
            .args(["-xf", id])
            .output()
        {
            if output.status.success()
                && !String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .any(|l| l.trim() == "job_state = F")
            {
                return Err(format!(
                    "PBS {id} has not finished. Check it before retrying"
                ));
            }
        }
    }
    if a.request.get("host")?.string()? == host() && cfg!(target_os = "linux") {
        let file = root.join(&a.directory).join("run.json");
        if file.try_exists().map_err(message)? {
            let receipt = parse(&read(&file)?)?;
            if let Some(J::Int(pid)) = receipt.fields()?.get("child_pid") {
                if receipt.get("status")?.string()? == "running"
                    && Path::new(&format!("/proc/{pid}")).exists()
                {
                    return Err(format!(
                        "{} still has a live solver PID {pid}. Verify the job before recovery",
                        task.id
                    ));
                }
            }
        }
    }
    Ok(())
}

fn validate_execution(options: &Execution, plan: &Plan) -> Result<usize> {
    let jobs = options.jobs.unwrap_or(plan.jobs);
    if jobs == 0 || jobs > plan.jobs {
        return Err(format!(
            "jobs must be between 1 and the frozen limit {}",
            plan.jobs
        ));
    }
    if env::var_os("PBS_JOBID").is_some() {
        let cpus = env::var("PBS_NCPUS")
            .or_else(|_| env::var("NCPUS"))
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .or_else(|| thread::available_parallelism().ok().map(usize::from))
            .unwrap_or(1);
        if jobs > cpus {
            return Err(format!(
                "requested {jobs} jobs but only {cpus} CPUs available. Lower --jobs"
            ));
        }
    }
    if options.until.is_some_and(|v| v > plan.until) {
        return Err(format!("target exceeds the frozen endpoint {}", plan.until));
    }
    match options.action {
        Action::Run => (),
        Action::Continue if options.until.is_none() => {
            return Err("choose an absolute continuation endpoint with --until".into())
        }
        Action::Continue => (),
        _ if options.until.is_some() => return Err("--until applies to run or continue".into()),
        _ => (),
    }
    if options.task.is_none()
        && matches!(
            options.action,
            Action::Retry | Action::Replay | Action::Continue
        )
    {
        return Err("choose one --task ID from status".into());
    }
    if options.reviewed && options.action != Action::Retry {
        return Err("--confirm-stopped requires retry".into());
    }
    if let Some(id) = &options.task {
        if !plan
            .groups
            .iter()
            .enumerate()
            .any(|(g, c)| (0..c.seeds.len()).any(|r| Plan::task_id(g, r) == *id))
        {
            return Err(format!("unknown task {id}. Review the frozen task IDs"));
        }
    }
    Ok(jobs)
}

struct Work<'a> {
    task: &'a Task,
    parent: Option<usize>,
    until: u64,
}

fn schedule<'a>(
    root: &Path,
    plan: &Plan,
    options: &Execution,
    tasks: &'a [Task],
) -> Result<Vec<Work<'a>>> {
    let mut items = vec![];
    for t in tasks {
        if options.task.as_ref().is_some_and(|id| id != &t.id) {
            continue;
        }
        let mut until = options.until.unwrap_or(plan.until);
        let mut parent = None;
        match options.action {
            Action::Run | Action::Resume if t.status() == "pending" => (),
            Action::Resume => continue,
            Action::Run => return Err("use a fresh destination for run".into()),
            Action::Retry => {
                let a = t.selected().ok_or("no failed attempt to retry")?;
                match t.status(){
                    "failed"|"cancelled"=>(),
                    "interrupted" if options.reviewed=>review_interruption(root,t)?,
                    "interrupted"=>return Err("review the recorded host, PID, PBS job and run.json, confirm the solver has stopped, then retry with --confirm-stopped".into()),
                    _=>return Err("retry requires a failed, cancelled or reviewed interrupted task".into())
                }
                parent = a.parent;
                until = a.until;
            }
            Action::Continue => {
                let prior = t.selected().ok_or("no completed segment")?;
                if t.status() != "partial" || until <= prior.until {
                    return Err(
                        "continue requires a successful partial run and a later absolute endpoint"
                            .into(),
                    );
                }
                parent = Some(prior.number);
            }
            Action::Replay => {
                if t.status() != "completed" {
                    return Err("replay requires a completed task".into());
                }
            }
        }
        if let Some(n) = parent {
            t.verify(root, plan, &t.history[n - 1], true)?;
        }
        items.push(Work {
            task: t,
            parent,
            until,
        });
    }
    Ok(items)
}

struct Runner<'a> {
    root: &'a Path,
    plan: &'a Plan,
    options: &'a Execution,
    jobs: usize,
    cancel: &'a AtomicBool,
    execution: &'a str,
}
impl Runner<'_> {
    fn perform(&self, work: &Work) -> Result<()> {
        let task = work.task;
        let number = task.history.len() + 1;
        let base = work.parent.map_or(number, |n| task.history[n - 1].base);
        let journal = self.root.join(task.journal(number));
        let dir = self.root.join(task.path(base, number));
        let options = self.options;
        let parent = journal.parent().ok_or("attempt has no parent")?;
        fs::create_dir_all(parent).map_err(message)?;
        let pending = parent.join(format!(".preparing-{number}-{}", std::process::id()));
        fs::create_dir(&pending).map_err(message)?;
        let request = object([
            ("plan", string(self.plan.id())),
            ("execution", string(self.execution)),
            ("task", string(&task.id)),
            ("seed", J::Int(task.seed.into())),
            ("action", string(options.action.name())),
            ("number", integer(number)),
            ("parent", work.parent.map_or(J::Null, integer)),
            ("until", J::Int(work.until.into())),
            ("pid", J::Int(std::process::id().into())),
            ("host", string(host())),
            ("job_id", job_id()),
            ("started_ms", now()),
            ("jobs", integer(self.jobs)),
            ("executable", string(options.executable.display())),
            ("version", string(env!("CARGO_PKG_VERSION"))),
            (
                "revision",
                crate::workflow::package_revision(&options.executable).map_or(J::Null, string),
            ),
            ("confirmed_stopped", J::Bool(options.reviewed)),
        ]);
        publish(&pending.join("request.json"), &request)?;
        fs::rename(&pending, &journal).map_err(message)?;
        let launch = || -> Result<J> {
            let mut b = Batch::new(
                options.executable.clone(),
                self.root.join(task.journal(base)),
            );
            b.indices = vec![task.replica as u32];
            b.until = Some(work.until);
            if let Some(n) = work.parent {
                b.resume = Some(Resume {
                    from: (n != base).then(|| format!("segment-{n}")),
                    name: format!("segment-{number}"),
                    legacy: false,
                });
            } else {
                let source = journal.join("model");
                let model = &self.plan.groups[task.group].model;
                b.input = Some(model.export(&source)?);
                b.coordinates = model.coordinates().map(|s| source.join(s));
                b.optimized = model.optimized();
                b.seeds = Seeds::Explicit(vec![task.seed]);
            }
            let preview = b.preview()?.pop().ok_or("missing serial command")?;
            if preview.initial_seed != Some(task.seed)
                || preview.directory != std::path::absolute(&dir).map_err(message)?
            {
                return Err("batch plan diverges from the frozen task".into());
            }
            #[cfg(test)]
            super::trajectory::calls::LAUNCHES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let outcome = b
                .run_with_stop(Some(self.cancel))?
                .pop()
                .ok_or("no batch outcome")?;
            parse(&outcome.receipt)
        };
        let mut receipt = J::Null;
        let mut counts = J::Null;
        let mut checkpoint = J::Null;
        let mut state = "failed";
        let result = launch().and_then(|record| {
            receipt = record;
            match receipt.get("status")?.string()? {
                "completed" => {
                    counts = string(digest(&dir.join(COUNTS))?);
                    let file = dir.join(RESTART);
                    if file.try_exists().map_err(message)? {
                        checkpoint = string(digest(&file)?)
                    }
                    state = if work.until < self.plan.until {
                        "partial"
                    } else {
                        "completed"
                    };
                    Ok(())
                }
                other => {
                    if other == "cancelled" {
                        state = "cancelled"
                    }
                    Err(receipt.get("error")?.string()?.to_string())
                }
            }
        });
        let event = object([
            ("request_id", string(identity(&request))),
            ("state", string(state)),
            ("ended_ms", now()),
            ("error", result.as_ref().err().map_or(J::Null, string)),
            ("receipt", receipt),
            ("counts_id", counts),
            ("checkpoint_id", checkpoint),
        ]);
        publish(&journal.join("result.json"), &event)?;
        result.map_err(|e| format!("{}: {e} ({})", task.id, journal.display()))
    }
}

impl Plan {
    /// Request a graceful manager stop without signalling unrelated processes.
    pub fn stop(&self, root: &Path) -> Result<()> {
        if !history::busy(root, self)? {
            return Err("no active experiment to stop".into());
        }
        let token = read(&root.join("active.txt"))?;
        let id = token.trim();
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
            return Err("cannot identify active execution".into());
        }
        create(&root.join(format!("stop-{id}")), "stop")
    }

    /// Each worker owns one single-replica batch. The controller is the only
    /// source of parallelism and the only writer of this experiment.
    pub fn execute(&self, root: &Path, options: &Execution, stop: &AtomicBool) -> Result<()> {
        let jobs = validate_execution(options, self)?;
        let _guard = if options.action == Action::Run {
            self.preview(Some(root))?;
            fs::create_dir(root).map_err(message)?;
            let mut guard = fs::File::create_new(root.join("experiment.id")).map_err(message)?;
            guard
                .try_lock()
                .map_err(|e| format!("cannot claim new experiment: {e}"))?;
            self.save(&root.join("plan.json"))?;
            std::io::Write::write_all(&mut guard, self.id.as_bytes()).map_err(message)?;
            guard.sync_all().map_err(message)?;
            guard
        } else {
            let lease = history::lease(root, self)?;
            if Plan::open(root)?.document != self.document {
                return Err("plan changed since review".into());
            }
            lease
        };
        let tasks = self.tasks(root, false)?;
        let items = schedule(root, self, options, &tasks)?;
        if items.is_empty() {
            return Ok(());
        }
        let serial = format!(
            "{}-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_nanos(),
            std::process::id()
        );
        let marker = root.join("active.txt");
        let temporary = root.join(format!(".active-{serial}"));
        create(&temporary, &serial)?;
        fs::rename(temporary, &marker).map_err(message)?;
        let signal = root.join(format!("stop-{serial}"));
        let next = AtomicUsize::new(0);
        let errors = Mutex::new(vec![]);
        let cancel = AtomicBool::new(stop.load(Ordering::Relaxed));
        let runner = Runner {
            root,
            plan: self,
            options,
            jobs,
            cancel: &cancel,
            execution: &serial,
        };
        thread::scope(|scope| {
            // Poll the cooperative CLI request while workers also observe the GUI flag.
            let mut workers = Vec::new();
            for _ in 0..jobs.min(items.len()) {
                workers.push(scope.spawn(|| {
                    while !cancel.load(Ordering::Relaxed) {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(work) = items.get(i) else { break };
                        if let Err(e) = runner.perform(work) {
                            errors.lock().unwrap().push(e)
                        }
                    }
                }));
            }
            while workers.iter().any(|w| !w.is_finished()) {
                if stop.load(Ordering::Relaxed) || signal.exists() {
                    cancel.store(true, Ordering::Relaxed)
                }
                thread::sleep(Duration::from_millis(25));
            }
        });
        let mut errors = errors.into_inner().unwrap();
        if cancel.load(Ordering::Relaxed) {
            errors.push("stopped. Review cancelled attempts and resume pending tasks".into())
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("\n"))
        }
    }
}
