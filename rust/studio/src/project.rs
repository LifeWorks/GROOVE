//! A directory is a project. Existing results and failed runs stay visible
//! even if no Studio metadata or original deck is present.
use crate::{
    task::{Result, check, io, stopped},
    theme::*,
};
use eframe::egui::{self, RichText, ScrollArea, TextEdit};
use nerdss_rs::analysis::{self, Run};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Component, Path, PathBuf},
    sync::atomic::AtomicBool,
};
const CONFIG: &str = ".groove-studio.json";

pub fn display(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}
pub fn filename(path: &Path) -> String {
    path.file_name()
        .map_or_else(|| display(path), |s| s.to_string_lossy().into_owned())
}
pub fn is(path: &Path, suffix: &str) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case(suffix))
}
pub fn relative(base: &Path, p: &Path) -> String {
    display(p.strip_prefix(base).unwrap_or(p))
}
pub fn default_output(base: &Path, name: &str) -> PathBuf {
    (1..)
        .map(|i| base.join(format!("{name}-{i:03}")))
        .find(|p| !p.exists())
        .unwrap()
}

#[derive(Clone)]
pub struct Record {
    pub run: Run,
    pub state: String,
    pub data: Vec<PathBuf>,
    pub receipt: Value,
}
impl Record {
    pub fn read(run: Run) -> Self {
        let dir = run.path.join("DATA");
        let receipt = fs::read(run.path.join("run.json"))
            .or_else(|_| fs::read(run.path.join("studio-history.json")))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(Value::Null);
        let state = receipt["status"]
            .as_str()
            .unwrap_or_else(|| {
                if run.path.join("run.json").exists() {
                    "Unreadable receipt"
                } else if dir.join("copy_numbers_time.dat").exists() {
                    "Saved data"
                } else {
                    "Incomplete"
                }
            })
            .to_owned();
        let mut data = fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .filter_map(|x| x.ok())
            .map(|e| e.path())
            .filter(|p| is(p, "dat") || is(p, "csv") || is(p, "rsdat") || is(p, "xyz"))
            .collect::<Vec<_>>();
        data.sort();
        Self {
            run,
            state,
            data,
            receipt,
        }
    }
    pub fn label(&self) -> &str {
        if self.run.relative == "." {
            &self.run.id
        } else {
            &self.run.relative
        }
    }
    pub fn count_file(&self) -> PathBuf {
        self.run.path.join("DATA/copy_numbers_time.dat")
    }
    pub fn arg(&self, flag: &str) -> Option<&str> {
        self.receipt["command"]
            .as_array()?
            .windows(2)
            .find(|w| w[0] == flag)?
            .get(1)?
            .as_str()
    }
    pub fn seed(&self) -> Option<u32> {
        self.receipt["initial_seed"]
            .as_u64()
            .and_then(|v| u32::try_from(v).ok())
    }
}
#[derive(Default)]
pub struct Project {
    pub root: PathBuf,
    pub models: Vec<PathBuf>,
    pub records: Vec<Record>,
    pub tables: Vec<PathBuf>,
    pub notes: Vec<String>,
    pub focus: Option<PathBuf>,
    pub coords: Option<PathBuf>,
    pub optimized: bool,
}

fn saved_path(root: &Path, v: &Value) -> Option<PathBuf> {
    let p = Path::new(v.as_str()?);
    (!p.as_os_str().is_empty()
        && p.components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir)))
    .then(|| root.join(p))
}

impl Project {
    pub fn open(path: &Path, stop: &AtomicBool) -> Result<Self> {
        if path.as_os_str().is_empty() {
            return Err("Choose an existing project directory or .inp file.".into());
        }
        let p = path.canonicalize().map_err(|e| {
            format!(
                "Cannot open {} ({e}). Choose an existing project or create a directory.",
                path.display()
            )
        })?;
        let focus = if p.is_file() {
            if !is(&p, "inp") && !is(&p, "mol") {
                return Err("Open an .inp deck, .mol template or project directory.".into());
            }
            Some(p.clone())
        } else {
            None
        };
        let root = if focus.is_some() || p.ends_with("DATA") {
            p.parent().unwrap_or(&p).to_owned()
        } else {
            p
        };
        let mut project = Self {
            root: root.clone(),
            focus,
            ..Self::default()
        };
        let mut runs = BTreeMap::new();
        for r in analysis::discover_until(&root, 5, || stopped(stop)).map_err(|e| e.to_string())? {
            runs.insert(r.path.clone(), r);
        }
        check(stop)?;
        let mut stack = vec![(root.clone(), 0)];
        while let Some((dir, depth)) = stack.pop() {
            check(stop)?;
            let entries = fs::read_dir(&dir).map_err(io)?;
            let snapshot = dir.join("run.json").is_file();
            if snapshot {
                runs.entry(dir.clone()).or_insert_with(|| Run {
                    path: dir.clone(),
                    id: filename(&dir),
                    relative: if dir == root {
                        ".".to_owned()
                    } else {
                        relative(&root, &dir)
                    },
                });
            }
            for entry in entries {
                check(stop)?;
                let e = entry.map_err(io)?;
                let ty = e.file_type().map_err(io)?;
                let file = e.path();
                if ty.is_dir()
                    && depth < 5
                    && e.file_name() != "DATA"
                    && !e.file_name().to_string_lossy().starts_with('.')
                {
                    stack.push((file, depth + 1));
                } else if ty.is_file() {
                    if (!snapshot || dir == root) && (is(&file, "inp") || is(&file, "mol")) {
                        project.models.push(file);
                    } else if is(&file, "csv") || is(&file, "dat") {
                        project.tables.push(file);
                    }
                }
            }
        }
        project.models.sort_by_key(|p| (!is(p, "inp"), p.clone()));
        project.tables.sort();
        for r in runs.into_values() {
            check(stop)?;
            project.records.push(Record::read(r));
        }
        let config = root.join(CONFIG);
        if config.is_file() {
            match fs::read(&config)
                .ok()
                .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            {
                Some(v) if v["format"] == 1 => {
                    if project.focus.is_none() {
                        project.focus = saved_path(&root, &v["model"]);
                    }
                    project.coords = saved_path(&root, &v["coordinates"]);
                    project.optimized = v["optimized"] == true;
                }
                _ => project
                    .notes
                    .push("Cannot read Studio settings. Open the deck directly.".into()),
            }
        }
        if let Some(f) = &project.focus
            && !f.is_file()
        {
            project
                .notes
                .push(format!("Missing saved input {}", f.display()));
            project.focus = None;
        }
        Ok(project)
    }

    /// Only store project-relative settings. Never store a program or command.
    pub fn remember(
        &self,
        model: Option<&Path>,
        coords: Option<&Path>,
        optimized: bool,
    ) -> Result<PathBuf> {
        let rel = |path: &Path| -> Result<String> {
            path.canonicalize()
                .map_err(io)?
                .strip_prefix(&self.root)
                .map(display)
                .map_err(|_| "Move linked files into the project to keep settings portable.".into())
        };
        let v = json!({"format":1,"model":model.map(rel).transpose()?,"coordinates":coords.map(rel).transpose()?,"optimized":optimized});
        let p = self.root.join(CONFIG);
        if p.exists() {
            let current: Value = serde_json::from_slice(&fs::read(&p).map_err(io)?).map_err(
                |_| "Existing metadata is unreadable. Retain it and choose a different project.",
            )?;
            if current["format"] != 1 {
                return Err("Unknown metadata version. Keep the existing file.".into());
            }
            let backup = default_output(&self.root, ".groove-studio-backup");
            fs::copy(&p, backup).map_err(io)?;
        }
        let temp = default_output(&self.root, ".studio-settings");
        let mut f = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temp)
            .map_err(io)?;
        writeln!(f, "{v:#}").map_err(io)?;
        f.sync_all().map_err(io)?;
        drop(f);
        fs::rename(temp, &p).map_err(io)?;
        Ok(p)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    Experiment(crate::experiments::Location),
    Project,
    New,
    Copy,
    SnapshotOut,
    SnapshotCenters,
    Program,
    Deck,
    Coordinates,
    Output,
    Export,
    Movie,
    FrameModel,
    FrameOut,
    Table,
}
impl Target {
    fn label(self) -> &'static str {
        match self {
            Self::Experiment(_) => "Choose an experiment file or directory",
            Self::Project => "Open a project, model or snapshot JSON",
            Self::SnapshotOut => "Choose a new destination for the model",
            Self::SnapshotCenters => "Include initial coordinates",
            Self::New => "Create a project directory",
            Self::Copy => "Save a checked copy",
            Self::Deck => "Choose an .inp model",
            Self::Program => "Choose a GROOVE executable",
            Self::Coordinates => "Choose initial coordinates",
            Self::Output => "Set a run directory",
            Self::Export => "Choose a new export directory",
            Self::Movie => "Open a run, trajectory.xyz or numbered PDB file",
            Self::FrameModel => "Select the matching .inp file",
            Self::FrameOut => "Set a new frame export folder",
            Self::Table => "Open saved numerical data",
        }
    }
}
pub struct Browser {
    pub kind: Target,
    pub text: String,
    dir: PathBuf,
    entries: Vec<(String, bool)>,
    pending: Option<crate::task::Task<Vec<(String, bool)>>>,
    error: String,
    focus: bool,
}
impl Browser {
    pub fn new(ctx: &egui::Context, kind: Target, path: PathBuf) -> Self {
        let mut dlg = Self {
            kind,
            text: display(&path),
            dir: PathBuf::new(),
            entries: vec![],
            pending: None,
            error: String::new(),
            focus: true,
        };
        let cwd = std::env::current_dir().unwrap_or_default();
        let dir = path.ancestors().find(|p| p.is_dir()).unwrap_or(&cwd);
        dlg.list(ctx, dir.to_path_buf());
        dlg
    }
    fn list(&mut self, ctx: &egui::Context, dir: PathBuf) {
        self.dir = dir.clone();
        self.entries.clear();
        self.error.clear();
        self.pending = Some(crate::task::Task::start(
            ctx,
            "Folder listing",
            move |stop| {
                let mut list = vec![];
                for entry in fs::read_dir(dir).map_err(io)? {
                    check(stop)?;
                    let entry = entry.map_err(io)?;
                    let n = entry.file_name().to_string_lossy().to_string();
                    if !n.starts_with('.') {
                        list.push((n, entry.path().is_dir()));
                    }
                }
                list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                Ok(list)
            },
        ));
    }
    pub fn show(&mut self, ctx: &egui::Context) -> Option<bool> {
        if let Some(entries) = self.pending.as_ref().and_then(|t| t.poll()) {
            self.pending = None;
            match entries {
                Ok(v) => self.entries = v,
                Err(e) => self.error = e,
            }
        }
        // Read Enter before TextEdit consumes it. A new dialog can open during
        // a sizing pass and only receive keyboard focus on the next frame.
        let enter = ctx.input(|i| i.key_pressed(egui::Key::Enter));
        let mut action = None;
        let mut folder = None;
        let modal = egui::Modal::new(egui::Id::unique("files")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 90.).clamp(420., 700.));
            heading(ui, self.kind.label(), "");
            ui.horizontal(|ui| {
                if ui.button("Parent folder").clicked()
                    && let Some(p) = self.dir.parent()
                {
                    folder = Some(p.to_path_buf())
                }
                ellipsis(ui, display(&self.dir));
            });
            ui.separator();
            if self.pending.is_some() {
                ui.spinner();
            }
            if !self.error.is_empty() {
                ui.colored_label(warn(ui), &self.error);
            }
            ScrollArea::vertical()
                .max_height((ctx.content_rect().height() * 0.42).min(340.))
                .auto_shrink([false, false])
                .show_rows(ui, 24., self.entries.len(), |ui, rows| {
                    for i in rows {
                        let (name, is_dir) = &self.entries[i];
                        let p = self.dir.join(name);
                        let text = if *is_dir {
                            RichText::new(format!("[dir]   {name}"))
                                .strong()
                                .color(accent(ui))
                        } else {
                            RichText::new(format!("     {name}"))
                        };
                        let r = ui.selectable_label(self.text == display(&p), text);
                        if r.clicked() {
                            if *is_dir {
                                folder = Some(p)
                            } else {
                                self.text = display(&p)
                            }
                        }
                        if r.double_clicked() && !*is_dir {
                            action = Some(true);
                        }
                    }
                });
            ui.separator();
            if let Some(name) = Path::new(&self.text).file_name() {
                ui.label(
                    RichText::new(name.to_string_lossy())
                        .color(accent(ui))
                        .strong(),
                );
            }
            let field = ui.add(
                TextEdit::singleline(&mut self.text)
                    .id(egui::Id::unique("studio-location"))
                    .desired_width(f32::INFINITY)
                    .margin(8),
            );
            if self.focus && !ui.is_sizing_pass() {
                field.request_focus();
                self.focus = false;
            }
            ui.horizontal(|ui| {
                if ui
                    .add(primary(match self.kind {
                        Target::Copy => "Save copy",
                        Target::New => "Create",
                        Target::Movie | Target::FrameModel | Target::Project | Target::Table => {
                            "Open"
                        }
                        _ => "Choose",
                    }))
                    .clicked()
                    || enter
                        && (field.has_focus()
                            || field.lost_focus()
                            || !ctx.egui_wants_keyboard_input())
                {
                    action = Some(true);
                }
                if ui.button("Cancel").clicked() {
                    action = Some(false);
                }
                faint(ui, "Select a folder to browse it, or type a full path.");
            });
        });
        if modal.should_close() {
            action = Some(false);
        }
        if let Some(dir) = folder {
            self.text = display(&dir);
            self.list(ctx, dir);
        }
        if action == Some(true) && self.text.trim().is_empty() {
            self.error = "Enter a path.".to_owned();
            return None;
        }
        action
    }
}
