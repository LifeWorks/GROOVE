//! Self-contained multi-column reviews. The manifest is the final publication step.
//! Member identities use the same change detector as the experiment journal.
use super::{
    create, history, integer, message, object, parse, string, Plan, Report, Result, Review,
    Selection, Trace, J,
};
use crate::fields::csv;
use std::{fmt::Write, fs, path::Path};

const FORMAT: &str = "groove-experiment-review/1";
const COLUMN: &str = "groove-experiment-column/1";
const FILES: [&str; 5] = [
    "comparison.json",
    "comparison.svg",
    "summary.csv",
    "observations.csv",
    "sensitivity.csv",
];

fn directory(index: usize) -> String {
    format!("columns/{:04}", index + 1)
}

fn members(count: usize) -> impl Iterator<Item = String> {
    ["plan.json", "status.json", "sources.csv"]
        .into_iter()
        .map(String::from)
        .chain((0..count).flat_map(|i| FILES.map(|name| format!("{}/{name}", directory(i)))))
}

fn optional(s: Option<&str>) -> J {
    s.map_or(J::Null, string)
}

impl Trace {
    fn document(&self) -> J {
        let parts = self
            .segments
            .iter()
            .map(|s| {
                object([
                    ("attempt", integer(s.attempt)),
                    ("parent", s.parent.map_or(J::Null, integer)),
                    (
                        "file",
                        string(
                            s.file
                                .to_string_lossy()
                                .replace(std::path::MAIN_SEPARATOR, "/"),
                        ),
                    ),
                    ("first_row", integer(s.first)),
                    ("last_row", integer(s.last)),
                    ("version", optional(s.version.as_deref())),
                    ("revision", optional(s.revision.as_deref())),
                    ("job_id", optional(s.job.as_deref())),
                ])
            })
            .collect();
        object([
            ("task", string(&self.task)),
            ("condition", string(&self.condition)),
            ("replica", integer(self.replica)),
            ("seed", J::Int(self.seed.into())),
            ("effective_seed", J::Int(self.effective_seed.into())),
            ("selected_attempt", integer(self.selected)),
            ("segments", J::Array(parts)),
        ])
    }
}

impl Selection {
    fn document(&self) -> J {
        match self {
            Self::All => object([("kind", string("all"))]),
            Self::Last => object([("kind", string("last"))]),
            Self::Row(n) => object([("kind", string("row")), ("row", integer(*n))]),
            Self::Time(t) => object([("kind", string("time")), ("time_s", string(t))]),
        }
    }
}

impl Review {
    fn column_record(&self, report: &Report) -> J {
        let mut value = report.record();
        let fields = value.fields_mut().expect("report object");
        fields.insert("format".into(), string(COLUMN));
        fields.insert("primary".into(), string(&self.primary));
        fields.insert("role".into(), string(self.role(&report.column)));
        value
    }
    fn document(&self, portable: bool) -> J {
        let first = &self.reports[0];
        let revision = option_env!("GROOVE_REVIEW_REVISION")
            .map(String::from)
            .or_else(|| {
                std::env::current_exe()
                    .ok()
                    .and_then(|p| crate::workflow::package_revision(&p))
            });
        let columns = self
            .reports
            .iter()
            .enumerate()
            .map(|(i, r)| {
                if portable {
                    object([
                        ("column", string(&r.column)),
                        ("role", string(self.role(&r.column))),
                        ("directory", string(directory(i))),
                    ])
                } else {
                    self.column_record(r)
                }
            })
            .collect();
        object([
            ("format",string(FORMAT)),("id",string(&first.plan_id)),("primary",string(&self.primary)),
            ("complete",J::Bool(first.complete)),("selection",self.selection.document()),
            ("rows",J::Array(first.rows.iter().copied().map(integer).collect())),
            ("times_s",J::Array(first.times.iter().map(string).collect())),
            ("analysis",object([
                ("version",string(env!("CARGO_PKG_VERSION"))),("revision",optional(revision.as_deref())),
                ("job_id",optional(std::env::var("PBS_JOBID").ok().as_deref())),
            ])),
            ("method",string("Independent tasks, sample SD (n-1), SEM = SD / sqrt(n), differences from the same baseline row. Post hoc columns are exploratory.")),
            ("mapping",string("Join observations by task and row. Raw row = row - first_row + 1. The earliest segment covering a row supplies it. Later matches are shared endpoints.")),
            ("traces",J::Array(self.traces.iter().map(Trace::document).collect())),
            ("columns",J::Array(columns)),
        ])
    }
    /// The expanded review includes the requested column records in order.
    pub fn json(&self) -> String {
        self.document(false).to_string()
    }

    fn sources_csv(&self) -> String {
        let mut text=String::from("plan,condition,task,replica,seed,effective_seed,selected_attempt,attempt,parent,file,source_row,row,time_s,retained,version,revision,job_id\n");
        let report = &self.reports[0];
        for t in &self.traces {
            for (&row, time) in report.rows.iter().zip(&report.times) {
                for (i, (s, raw)) in t.origins(row).enumerate() {
                    writeln!(
                        text,
                        "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                        report.plan_id,
                        csv(&t.condition),
                        csv(&t.task),
                        t.replica,
                        t.seed,
                        t.effective_seed,
                        t.selected,
                        s.attempt,
                        s.parent.map(|p| p.to_string()).unwrap_or_default(),
                        csv(&s
                            .file
                            .to_string_lossy()
                            .replace(std::path::MAIN_SEPARATOR, "/")),
                        raw,
                        row,
                        time,
                        i == 0,
                        csv(s.version.as_deref().unwrap_or("")),
                        csv(s.revision.as_deref().unwrap_or("")),
                        csv(s.job.as_deref().unwrap_or(""))
                    )
                    .unwrap();
                }
            }
        }
        text
    }

    /// Export only this accepted snapshot. No file is opened in the source study.
    pub fn export(&self, dest: &Path) -> Result<()> {
        let first = &self.reports[0];
        if !first.complete {
            return Err("finish all planned replicas before exporting a final review".into());
        }
        self.check_destination(dest)?;
        fs::create_dir(dest)
            .map_err(|e| format!("{}: choose a fresh export folder ({e})", dest.display()))?;
        self.write_files(dest).map_err(|e| {
            format!(
                "incomplete export at {}. Keep it for diagnosis and choose a new folder ({e})",
                dest.display()
            )
        })
    }

    fn write_files(&self, dest: &Path) -> Result<()> {
        let first = &self.reports[0];
        create(&dest.join("plan.json"), &first.plan)?;
        create(&dest.join("status.json"), &first.status)?;
        create(&dest.join("sources.csv"), &self.sources_csv())?;
        fs::create_dir(dest.join("columns")).map_err(message)?;
        for (i, r) in self.reports.iter().enumerate() {
            let folder = dest.join(directory(i));
            fs::create_dir(&folder).map_err(message)?;
            r.write_column(&folder, &r.svg()?, &self.column_record(r).to_string())?;
        }
        let mut index = self.document(true);
        let mut files = J::object();
        for path in members(self.reports.len()) {
            files.set(&path, string(history::digest(&dest.join(&path))?))?;
        }
        index.set("files_fnv1a64", files)?;
        index.set("index_id", string(super::identity(&index)))?;
        history::publish(&dest.join("index.json"), &index)
    }
}

/// Read a complete export after relocation. Only fixed ordinal paths are
/// opened. Historical receipt paths describe the run and are never followed.
impl Plan {
    pub fn read_review(&self, root: &Path) -> Result<String> {
        let read = |name: &str| parse(&crate::read(&root.join(name))?);
        let mut index = read("index.json").map_err(|e| {
            format!("incomplete review. Open a complete export with index.json ({e})")
        })?;
        if index.get("format")?.string()? != FORMAT {
            return Err("unknown experiment review format".into());
        }
        if index.get("id")?.string()? != self.id()
            || index.get("primary")?.string()? != self.column()
            || !index.get("complete")?.flag()?
        {
            return Err("incomplete review or wrong plan identity".into());
        }
        let checksum = index
            .fields_mut()?
            .remove("index_id")
            .ok_or("missing review index identity")?;
        if checksum != string(super::identity(&index)) {
            return Err("review index changed. Restore the original export".into());
        }
        let fields = index.get("columns")?.array()?;
        let names = fields
            .iter()
            .map(|c| c.get("column")?.string().map(str::to_owned))
            .collect::<Result<Vec<_>>>()?;
        self.check_columns(&names)?;
        let files = index.get("files_fnv1a64")?;
        if files.fields()?.len() != members(names.len()).count() {
            return Err("incorrect review file set".into());
        }
        for name in members(names.len()) {
            let path = root.join(&name);
            if !path.is_file() || history::digest(&path)? != files.get(&name)?.string()? {
                return Err(format!(
                    "missing or changed review member {name}. Restore the complete export"
                ));
            }
        }
        let status = read("status.json")?;
        if status.get("format")?.string()? != "groove-status/1"
            || status.get("id")? != index.get("id")?
            || status.get("active")?.flag()?
            || Self::open(root)?.document != self.document
        {
            return Err("review plan or status mismatch".into());
        }
        let rows = index.get("rows")?.array()?;
        let times = index.get("times_s")?.array()?;
        if rows.is_empty() || rows.len() != times.len() {
            return Err("incomplete review time grid".into());
        }
        let mut prior = 0;
        for (row, time) in rows.iter().zip(times) {
            let n = row.count()?;
            if n <= prior
                || !time
                    .string()?
                    .parse::<f64>()
                    .is_ok_and(|t| t.is_finite() && t >= 0.)
            {
                return Err("invalid review row or time".into());
            }
            prior = n;
        }
        let traces = index.get("traces")?.array()?;
        let tasks = status.get("tasks")?.array()?;
        if traces.len() != tasks.len()
            || traces.len() != self.groups.iter().map(|g| g.seeds.len()).sum::<usize>()
        {
            return Err("incomplete task provenance".into());
        }
        for (t, task) in traces.iter().zip(tasks) {
            for key in ["task", "condition", "seed", "replica"] {
                if t.get(key)? != task.get(key)? {
                    return Err(format!("mismatched review {key}"));
                }
            }
            if task.get("state")?.string()? != "completed" {
                return Err("unfinished task in export".into());
            }
        }
        let mut expanded = Vec::new();
        for (i, name) in names.iter().enumerate() {
            let key = directory(i);
            if fields[i].get("directory")?.string()? != key
                || fields[i].get("role")?.string()? != self.role(name)
            {
                return Err(format!("wrong mapping for {name}"));
            }
            let item = read(&format!("{key}/comparison.json"))?;
            if item.get("format")?.string()? != COLUMN
                || item.get("column")?.string()? != name
                || item.get("role")? != fields[i].get("role")?
            {
                return Err(format!("wrong column record at {key}"));
            }
            for attr in ["id", "primary", "complete", "rows", "times_s"] {
                if item.get(attr)? != index.get(attr)? {
                    return Err(format!("{name}: inconsistent {attr}"));
                }
            }
            let groups = item.get("groups")?.array()?;
            if groups.len() != self.groups.len() {
                return Err("missing condition".into());
            }
            for (i, (g, plan)) in groups.iter().zip(&self.groups).enumerate() {
                let samples = g.get("observations")?.array()?;
                if g.get("name")?.string()? != plan.name
                    || g.get("points")?.array()?.len() != rows.len()
                    || samples.len() != plan.seeds.len()
                    || g.get("n")?.count()? != samples.len()
                {
                    return Err(format!("wrong samples for {}", plan.name));
                }
                for (j, (o, &seed)) in samples.iter().zip(&plan.seeds).enumerate() {
                    if o.get("task")?.string()? != Self::task_id(i, j)
                        || o.get("seed")?.int()? != i128::from(seed)
                        || o.get("counts")?.array()?.len() != rows.len()
                    {
                        return Err("invalid observation identity or length".into());
                    }
                }
            }
            expanded.push(item);
        }
        index.fields_mut()?.remove("files_fnv1a64");
        index.set("columns", J::Array(expanded))?;
        Ok(index.to_string())
    }
}
