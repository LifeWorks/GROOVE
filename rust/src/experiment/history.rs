//! Per-attempt journal. Publish the request before touching the solver. A terminal
//! decision is a separate file, so a lost writer never turns a running job into success.
use super::{create, integer, message, object, parse, string, Plan, Result, J};
use crate::read;
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

pub(super) const COUNTS: &str = "DATA/copy_numbers_time.dat";
pub(super) const RESTART: &str = "DATA/restart.rsdat";

pub(super) fn digest(path: &Path) -> Result<String> {
    let mut input = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut bytes = [0; 32768];
    let mut value = 0xcbf29ce484222325u64;
    loop {
        let n = input.read(&mut bytes).map_err(message)?;
        if n == 0 {
            return Ok(format!("{value:016x}"));
        }
        for &b in &bytes[..n] {
            value = (value ^ u64::from(b)).wrapping_mul(0x100000001b3)
        }
    }
}
pub(super) fn publish(path: &Path, doc: &J) -> Result<()> {
    let temp = path.with_extension("writing");
    create(&temp, &doc.to_string())?;
    fs::rename(temp, path).map_err(message)
}

/// The lock's lifetime follows the writer handle, including abnormal exits.
/// A lost lease still requires explicit review of uncommitted attempts.
pub(super) fn lease(root: &Path, plan: &Plan) -> Result<File> {
    let file = control(root, plan, true)?;
    file.try_lock().map_err(|e| {
        format!(
            "{}: cannot claim experiment. Check for an active writer ({e})",
            root.display()
        )
    })?;
    Ok(file)
}
fn control(root: &Path, plan: &Plan, writer: bool) -> Result<File> {
    let path = root.join("experiment.id");
    if read(&path)?.trim() != plan.id() {
        return Err("experiment ID differs from its frozen plan".into());
    }
    fs::OpenOptions::new()
        .read(true)
        .write(writer)
        .open(path)
        .map_err(message)
}
pub(super) fn busy(root: &Path, plan: &Plan) -> Result<bool> {
    let file = control(root, plan, false)?;
    match file.try_lock_shared() {
        Ok(()) => Ok(false),
        Err(fs::TryLockError::WouldBlock) => Ok(true),
        Err(e) => Err(format!("cannot check active writer: {e}")),
    }
}

#[derive(Debug, Clone)]
pub struct Attempt {
    pub number: usize,
    pub action: String,
    pub until: u64,
    pub state: String,
    pub directory: PathBuf,
    pub error: Option<String>,
    pub(super) parent: Option<usize>,
    pub(super) base: usize,
    pub(super) request: J,
    outcome: J,
}

impl Attempt {
    /// Include host, PID, scheduler and terminal receipt for interruption review.
    pub fn details(&self) -> String {
        object([
            ("request", self.request.clone()),
            ("result", self.outcome.clone()),
        ])
        .to_string()
    }
}

#[derive(Debug, Clone)]
pub struct Task {
    pub id: String,
    pub group: usize,
    pub replica: usize,
    pub seed: u32,
    pub history: Vec<Attempt>,
}

impl Task {
    pub fn selected(&self) -> Option<&Attempt> {
        self.history.iter().rev().find(|a| a.action != "replay")
    }
    pub fn status(&self) -> &str {
        self.selected().map_or("pending", |a| a.state.as_str())
    }
    pub(super) fn journal(&self, number: usize) -> PathBuf {
        Path::new("tasks")
            .join(&self.id)
            .join(format!("attempt-{number}"))
    }
    pub(super) fn path(&self, base: usize, number: usize) -> PathBuf {
        let dir = self.journal(base).join(self.replica.to_string());
        if number == base {
            dir
        } else {
            dir.join(format!("segment-{number}"))
        }
    }
    pub(super) fn chain(&self) -> Result<Vec<&Attempt>> {
        #[cfg(test)]
        super::trajectory::calls::CHAINS.with(|n| n.set(n.get() + 1));
        let mut chain = vec![];
        let mut last = self.selected().ok_or("no attempt")?;
        loop {
            if !matches!(last.state.as_str(), "partial" | "completed") {
                return Err(format!("{} has no completed trajectory", self.id));
            }
            chain.push(last);
            if let Some(parent) = last.parent {
                last = &self.history[parent - 1]
            } else {
                break;
            }
        }
        chain.reverse();
        Ok(chain)
    }
    pub(super) fn verify(
        &self,
        root: &Path,
        plan: &Plan,
        a: &Attempt,
        checkpoint: bool,
    ) -> Result<PathBuf> {
        let dir = root.join(&a.directory);
        let model = &plan.groups[self.group].model;
        for (name, text) in model.files() {
            if a.parent.is_some() && Some(name.as_str()) == model.coordinates() {
                continue;
            }
            if read(&dir.join(name))? != *text {
                return Err(format!("{}: staged input {name} has changed", self.id));
            }
        }
        if read(&dir.join("groove.input"))?
            != format!("{}\n{}\n{}\n", model.input(), model.optimized(), self.seed)
        {
            return Err(format!(
                "{}: staged stream or input profile changed",
                self.id
            ));
        }
        let receipt = parse(&read(&dir.join("run.json"))?)?;
        if &receipt != a.outcome.get("receipt")?
            || receipt.get("status")?.string()? != "completed"
            || receipt.get("initial_seed")?.int()? != i128::from(self.seed)
            || receipt.get("index")?.count()? != self.replica
            || receipt.get("effective_seed")?.int()?
                != i128::from(crate::batch::effective(self.seed))
            || receipt.get("stream")?.string()?
                != if a.parent.is_some() {
                    "native_checkpoint"
                } else {
                    "seed"
                }
            || receipt.get("profile")?.string()?
                != if model.optimized() { "1.4" } else { "original" }
        {
            return Err(format!("{}: inconsistent batch receipt", self.id));
        }
        if digest(&dir.join(COUNTS))? != a.outcome.get("counts_id")?.string()? {
            return Err(format!("{}: count data changed since completion", self.id));
        }
        if checkpoint && a.outcome.get("checkpoint_id")? != &string(digest(&dir.join(RESTART))?) {
            return Err(format!(
                "{}: checkpoint changed or was unavailable on completion",
                self.id
            ));
        }
        Ok(dir.join(COUNTS))
    }
    pub(super) fn json(&self, plan: &Plan) -> J {
        object([
            ("task", string(&self.id)),
            ("condition", string(&plan.groups[self.group].name)),
            ("replica", integer(self.replica)),
            ("seed", J::Int(self.seed.into())),
            ("state", string(self.status())),
            (
                "attempts",
                J::Array(
                    self.history
                        .iter()
                        .map(|a| {
                            object([
                                ("request", a.request.clone()),
                                ("result", a.outcome.clone()),
                                ("state", string(&a.state)),
                                ("directory", string(a.directory.display())),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }

    fn load(&mut self, root: &Path, plan: &Plan, active: Option<&str>) -> Result<()> {
        let parent = root.join("tasks").join(&self.id);
        if !parent.try_exists().map_err(message)? {
            return Ok(());
        }
        let mut numbers = vec![];
        for entry in fs::read_dir(&parent).map_err(message)? {
            let file = entry.map_err(message)?;
            let name = file.file_name();
            let name = name.to_str().ok_or("invalid attempt folder")?;
            if name.starts_with('.') {
                continue;
            }
            if !file.file_type().map_err(message)?.is_dir() {
                return Err(format!("unexpected entry in {}", parent.display()));
            }
            numbers.push(
                name.strip_prefix("attempt-")
                    .and_then(|n| n.parse::<usize>().ok())
                    .ok_or("unexpected attempt name")?,
            )
        }
        numbers.sort_unstable();
        for number in numbers {
            if number != self.history.len() + 1 {
                return Err(format!(
                    "{}: missing attempt record before {number}",
                    self.id
                ));
            }
            let journal = root.join(self.journal(number));
            let request = parse(&read(&journal.join("request.json"))?)?;
            let until = u64::try_from(request.get("until")?.int()?)
                .map_err(|_| "invalid recorded endpoint")?;
            if request.get("plan")?.string()? != plan.id
                || request.get("task")?.string()? != self.id
                || request.get("number")?.count()? != number
                || request.get("seed")?.int()? != i128::from(self.seed)
                || until > plan.until
            {
                return Err(format!("{}: conflicting attempt identity", self.id));
            }
            let action = request.get("action")?.string()?.to_owned();
            let parent = match request.get("parent")? {
                J::Null => None,
                p => {
                    let n = p.count()?;
                    if n == 0
                        || n >= number
                        || self.history[n - 1].state != "partial"
                        || self.history[n - 1].until >= until
                    {
                        return Err("invalid continuation lineage".into());
                    }
                    Some(n)
                }
            };
            let base = parent.map_or(number, |n| self.history[n - 1].base);
            let directory = self.path(base, number);
            let result = journal.join("result.json");
            let (outcome, state, error) = if result.try_exists().map_err(message)? {
                let doc = parse(&read(&result)?)?;
                if doc.get("request_id")?.string()? != super::identity(&request) {
                    return Err("changed experiment request".into());
                }
                let state = doc.get("state")?.string()?.to_owned();
                let error = match doc.get("error")? {
                    J::Null => None,
                    x => Some(x.string()?.to_owned()),
                };
                let valid = match state.as_str() {
                    "completed" | "partial" => {
                        error.is_none()
                            && (state == "completed") == (until == plan.until)
                            && doc.get("counts_id")? != &J::Null
                            && doc.get("receipt")?.get("status")?.string()? == "completed"
                            && doc.get("receipt")?.get("exit")?.int()? == 0
                    }
                    "failed" => error.is_some(),
                    "cancelled" => {
                        error.is_some()
                            && doc.get("receipt")?.get("status")?.string()? == "cancelled"
                    }
                    _ => false,
                };
                if !valid {
                    return Err(format!("attempt {number} has inconsistent terminal state {state} at step {until} of {}. Review request.json, result.json and run.json", plan.until));
                }
                (doc, state, error)
            } else {
                (
                    J::Null,
                    if active.is_some()
                        && request
                            .fields()?
                            .get("execution")
                            .map(J::string)
                            .transpose()?
                            == active
                    {
                        "running"
                    } else {
                        "interrupted"
                    }
                    .into(),
                    None,
                )
            };
            self.history.push(Attempt {
                number,
                action,
                until,
                state,
                directory,
                error,
                parent,
                base,
                request,
                outcome,
            })
        }
        Ok(())
    }
}
impl Plan {
    pub(super) fn tasks(&self, root: &Path, active: bool) -> Result<Vec<Task>> {
        // The lease only identifies an active manager. Missing receipts from
        // previous runs do not belong to it, even during a reviewed retry.
        let owner = if active {
            fs::read_to_string(root.join("active.txt")).ok()
        } else {
            None
        };
        let mut tasks = vec![];
        for (group, g) in self.groups.iter().enumerate() {
            for (i, &seed) in g.seeds.iter().enumerate() {
                let mut task = Task {
                    id: Self::task_id(group, i),
                    group,
                    replica: i + 1,
                    seed,
                    history: vec![],
                };
                task.load(root, self, owner.as_deref().map(str::trim))
                    .map_err(|e| format!("{}: {e}", task.id))?;
                tasks.push(task);
            }
        }
        // A moved attempt must not turn into a pending slot, nor may a
        // copied tree silently disappear from an otherwise complete study.
        let dir = root.join("tasks");
        if dir.try_exists().map_err(message)? {
            let ids: BTreeSet<_> = tasks.iter().map(|t| t.id.as_str()).collect();
            for entry in fs::read_dir(&dir).map_err(message)? {
                let entry = entry.map_err(message)?;
                let kind = entry.file_type().map_err(message)?;
                let name = entry.file_name();
                if kind.is_file() && name.to_string_lossy().starts_with('.') {
                    continue;
                }
                if !kind.is_dir() || !name.to_str().is_some_and(|id| ids.contains(id)) {
                    return Err(format!("unassigned task entry {}. Check the plan and restore the original task layout before continuing", entry.path().display()));
                }
            }
        }
        Ok(tasks)
    }
    pub fn status(&self, root: &Path) -> Result<Vec<Task>> {
        self.tasks(root, busy(root, self)?)
    }
    pub fn status_json(&self, root: &Path) -> Result<String> {
        let active = busy(root, self)?;
        let tasks = self.tasks(root, active)?;
        Ok(self.status_of(&tasks, active))
    }
    pub(super) fn status_of(&self, tasks: &[Task], active: bool) -> String {
        object([
            ("format", string("groove-status/1")),
            ("id", string(&self.id)),
            ("active", J::Bool(active)),
            (
                "tasks",
                J::Array(tasks.iter().map(|t| t.json(self)).collect()),
            ),
        ])
        .to_string()
    }
}

pub(super) fn reader(root: &Path, plan: &Plan) -> Result<File> {
    let file = control(root, plan, false)?;
    file.try_lock_shared()
        .map_err(|e| format!("wait for the current experiment writer to finish ({e})"))?;
    Ok(file)
}
