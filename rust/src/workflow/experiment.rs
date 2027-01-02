//! Thin command adapter. Plans are self-contained after creation.
use crate::{
    experiment::{Action, Execution, Plan, Selection},
    read, Result,
};
use std::{collections::BTreeMap, path::Path};

const HELP: &str = "groove experiment create DESIGN.json --out PLAN.json
groove experiment inspect PLAN_OR_DIR [--check-source DESIGN.json]
groove experiment preview PLAN.json [--out NEW_DIR] [--check-source DESIGN.json]

groove experiment run PLAN --out NEW_DIR [--jobs N] [--task ID] [--until STEP]
groove experiment status DIR
groove experiment stop DIR
groove experiment resume DIR [--jobs N] [--task ID]
groove experiment retry DIR --task ID [--confirm-stopped]
groove experiment continue DIR --task ID --until STEP
groove experiment replay DIR --task ID
groove experiment columns PLAN_OR_DIR
groove experiment compare DIR [--column NAME ...] [--partial] [--last | --row N | --time SECONDS]
groove experiment export DIR --out NEW_DIR [--column NAME ...] [--last | --row N | --time SECONDS]

Read saved counts without starting a solver. Use columns to list literal headings.
Repeat --column in the desired order, e.g. --column 'A(q)' --column 'A(c)'.
Explicit choices produce groove-experiment-review/1, including a single column.
Without --column the planned comparison and seven original files are unchanged.
Use the exact printed time or a one-based row. Partial output is descriptive.
Export includes raw and group CSVs, sensitivity, a common-scale SVG, JSON
analysis, the frozen model plan and the complete status history.

Resume selects pending tasks only. Retry retains a failed or cancelled attempt.
Continue reads a successful partial checkpoint and advances to an absolute step.
Replay retains a separate result outside the sample. Execution accepts
--executable PATH to a matching serial GROOVE program. Use PBS on Kodiak.
After a lost manager inspect job, solver and log before confirming a retry.

Create freezes the input, edits and streams. Inspect and preview only read.
Every command returns JSON. Source files are used only at creation or when
you explicitly check the design. Use new paths for plans and results.";

struct Options<'a>(BTreeMap<&'a str, &'a str>, Vec<String>);
impl<'a> Options<'a> {
    fn parse(args: &'a [String]) -> Result<Self> {
        let mut options = BTreeMap::new();
        let mut columns = Vec::new();
        let mut it = args.iter();
        while let Some(flag) = it.next() {
            let value = if matches!(flag.as_str(), "--confirm-stopped" | "--partial" | "--last") {
                "yes"
            } else {
                it.next()
                    .filter(|v| !v.is_empty() && !v.starts_with("--"))
                    .ok_or_else(|| format!("expected a value after {flag}"))?
            };
            if flag == "--column" {
                columns.push(value.to_owned());
            } else if !flag.starts_with("--") || options.insert(flag.as_str(), value).is_some() {
                return Err(format!("unknown or repeated argument {flag}"));
            }
        }
        Ok(Self(options, columns))
    }
    fn take(&mut self, name: &str) -> Option<&'a str> {
        self.0.remove(name)
    }
    fn required(&mut self, name: &str) -> Result<&'a str> {
        self.take(name).ok_or_else(|| format!("missing {name}"))
    }
    fn end(self) -> Result<()> {
        if !self.1.is_empty() {
            return Err("--column is only available for experiment compare and export".into());
        }
        if let Some(flag) = self.0.keys().next() {
            return Err(format!("unexpected option {flag}"));
        }
        Ok(())
    }
}
pub(super) fn run(args: &[String]) -> Result<()> {
    if args.is_empty() || args.iter().any(|x| matches!(x.as_str(), "-h" | "--help")) {
        println!("{HELP}");
        return Ok(());
    }
    let [action, root, rest @ ..] = args else {
        return Err(HELP.into());
    };
    let path = Path::new(root);
    let mut opt = Options::parse(rest)?;
    let out = match action.as_str() {
        "create" => {
            let dest = opt.required("--out")?;
            opt.end()?;
            let plan = Plan::from_design(&read(path)?, path.parent().unwrap_or(Path::new(".")))?;
            plan.save(Path::new(dest))?;
            plan.preview(None)?
        }
        "inspect" | "preview" => {
            let plan = Plan::open(path)?;
            if let Some(source) = opt.take("--check-source") {
                plan.verify_design(Path::new(source))?
            }
            let dest = if action == "preview" {
                opt.take("--out").map(Path::new)
            } else {
                None
            };
            opt.end()?;
            if action == "preview" {
                plan.preview(dest)?
            } else {
                plan.json()
            }
        }
        "columns" => {
            opt.end()?;
            Plan::open(path)?.columns_json(path)?
        }
        "compare" | "export" => {
            let plan = Plan::open(path)?;
            let dest = if action == "export" {
                Some(Path::new(opt.required("--out")?))
            } else {
                None
            };
            let partial = dest.is_none() && opt.take("--partial").is_some();
            let selection = if opt.take("--last").is_some() {
                Selection::Last
            } else if let Some(n) = opt.take("--row") {
                Selection::Row(n.parse().map_err(|_| "expected --row N")?)
            } else if let Some(t) = opt.take("--time") {
                Selection::Time(t.into())
            } else {
                Selection::All
            };
            let names = std::mem::take(&mut opt.1);
            opt.end()?;
            if !path.join("experiment.id").is_file() {
                return Err("Open the full study directory with its original count tables to compare or export. Use groove.Experiment to read saved reports.".into());
            }
            if names.is_empty() {
                let report = plan.compare(path, &selection, partial)?;
                if let Some(dest) = dest {
                    report.export(dest)?
                }
                report.json()
            } else {
                let review = plan.review_columns(path, &names, &selection, partial)?;
                if let Some(dest) = dest {
                    review.export(dest)?;
                }
                review.json()
            }
        }
        "status" | "stop" => {
            opt.end()?;
            let p = Plan::open(path)?;
            if action == "stop" {
                p.stop(path)?;
            }
            p.status_json(path)?
        }
        "run" | "resume" | "retry" | "replay" | "continue" => {
            let mode = match action.as_str() {
                "run" => Action::Run,
                "resume" => Action::Resume,
                "retry" => Action::Retry,
                "replay" => Action::Replay,
                _ => Action::Continue,
            };
            let p = Plan::open(path)?;
            if let Some(source) = opt.take("--check-source") {
                p.verify_design(Path::new(source))?
            }
            let dest = if mode == Action::Run {
                Path::new(opt.required("--out")?)
            } else {
                path
            };
            let exe = match opt.take("--executable") {
                Some(file) => file.into(),
                None => std::env::current_exe().map_err(|e| e.to_string())?,
            };
            let mut settings = Execution::new(mode, exe);
            settings.task = opt.take("--task").map(String::from);
            settings.reviewed = opt.take("--confirm-stopped").is_some();
            settings.jobs = opt
                .take("--jobs")
                .map(|s| s.parse().map_err(|_| "expected integer jobs"))
                .transpose()?;
            settings.until = opt
                .take("--until")
                .map(|s| s.parse().map_err(|_| "expected integer step"))
                .transpose()?;
            opt.end()?;
            p.execute(dest, &settings, &std::sync::atomic::AtomicBool::new(false))?;
            p.status_json(dest)?
        }
        _ => return Err(format!("unknown experiment command {action}\n{HELP}")),
    };
    println!("{out}");
    Ok(())
}
