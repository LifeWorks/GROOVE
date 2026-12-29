//! Native scientific desktop. Core workflow operations remain usable without eframe.
mod canvas;
mod editor;
mod figure;
mod history;
mod plot;
mod project;
mod results;
mod run;
mod run_ui;
mod shell;
mod table;
mod task;
mod theme;
use editor::{Draft, EditAction};
use eframe::egui::{self, Button, Key, RichText, ScrollArea, TextEdit, Ui, vec2};
use project::{Browser, Project, Target, default_output, display, filename, is, relative};
use results::{Series, Snapshot};
use std::path::{Path, PathBuf};
use task::{Result, Task};
use theme::*;

const HELP: &str = "groove-studio [PROJECT|MODEL.inp] [--out NEW_FOLDER]
Open an existing input, project or run in the native GROOVE Studio desktop.
Ctrl+O opens a project. Ctrl+S saves an edited copy. F4 checks a model.
F5 refreshes. F6 selects another count series. F7 exports. F1 lists shortcuts.
A display is required. Use groove inspect on a headless system.";
fn main() -> eframe::Result {
    let mut args = std::env::args().skip(1);
    let mut initial = None;
    let mut out = None;
    let usage = || -> ! {
        eprintln!("{HELP}");
        std::process::exit(2)
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            "-V" | "--version" => {
                println!("groove-studio {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--out" if out.is_none() => {
                out = Some(
                    args.next()
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| usage()),
                )
            }
            _ if initial.is_none() && !arg.starts_with('-') => initial = Some(PathBuf::from(arg)),
            _ => usage(),
        }
    }
    if cfg!(target_os = "linux") && std::env::var_os("DISPLAY").is_none_or(|v| v.is_empty()) {
        eprintln!(
            "GROOVE Studio requires X11 and OpenGL. Set DISPLAY on a graphical host or use groove inspect and groove plot without a display."
        );
        std::process::exit(2);
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1250., 810.])
            .with_min_inner_size([810., 550.]),
        ..Default::default()
    };
    eframe::run_native(
        "GROOVE Studio",
        options,
        Box::new(move |cc| {
            style(&cc.egui_ctx, false);
            let mut app = Studio {
                out: out.unwrap_or_default(),
                ..Default::default()
            };
            if let Some(p) = initial {
                app.request(&cc.egui_ctx, Intent::Open(p));
            }
            Ok(Box::new(app))
        }),
    )
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
enum Page {
    #[default]
    Project,
    Model,
    Simulation,
    Results,
}
const TABS: &[(Page, &str, Key)] = &[
    (Page::Project, "Project", Key::Num1),
    (Page::Model, "Model", Key::Num2),
    (Page::Simulation, "Simulation", Key::Num3),
    (Page::Results, "Results", Key::Num4),
];
enum Intent {
    Open(PathBuf),
    New(PathBuf),
    Document(PathBuf),
    Close,
}
enum Prompt {
    Discard(Intent),
    Replace,
    Metadata,
    StopClose,
    Help,
}
enum Loaded {
    Workspace(Project),
    Doc(Box<Draft>),
    Counts(usize, Snapshot),
}
#[derive(Default)]
struct Studio {
    page: Page,
    project: Option<Project>,
    path: String,
    editor: Option<Draft>,
    pending: Option<Task<Loaded>>,
    saving: Option<Task<(Draft, Option<PathBuf>)>>,
    joining: Option<Task<project::Record>>,
    pick: Option<Browser>,
    prompt: Option<Prompt>,
    night: bool,
    sidebar: bool,
    console: bool,
    closing: bool,
    close_after_run: bool,
    runner: run::Manager,
    error: bool,
    message: String,
    log: Vec<String>,
    out: String,
    selected: usize,
    table: Option<Snapshot>,
    series: Series,
    generation: u64,
    title: String,
}

impl Studio {
    fn note(&mut self, msg: impl Into<String>) {
        self.message = msg.into();
        self.error = false;
        if self.log.len() > 500 {
            self.log.drain(0..100);
        }
        self.log.push(self.message.clone());
    }
    fn fail(&mut self, error: impl Into<String>) {
        self.note(format!("Error   •   {}", error.into()));
        self.error = true;
        self.console = true;
    }
    fn root(&self) -> PathBuf {
        self.project
            .as_ref()
            .map(|p| p.root.clone())
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default())
    }
    fn choose(&mut self, ctx: &egui::Context, target: Target, path: PathBuf) {
        self.pick = Some(Browser::new(ctx, target, path));
    }
    fn request(&mut self, ctx: &egui::Context, action: Intent) {
        if self.joining.is_some() {
            self.fail("Finish joining the saved segments before changing projects or closing.");
            return;
        }
        if self.runner.running() {
            if matches!(action, Intent::Close) {
                self.prompt = Some(Prompt::StopClose);
                return;
            }
            if !matches!(action, Intent::Document(_)) {
                self.fail("A local batch is active. Finish or stop it before changing projects.");
                return;
            }
        }
        if self.saving.is_some() {
            self.fail("Wait for the input save to finish.");
            return;
        }
        if self.editor.as_ref().is_some_and(Draft::dirty) {
            self.prompt = Some(Prompt::Discard(action));
            return;
        }
        self.perform(ctx, action);
    }
    fn perform(&mut self, ctx: &egui::Context, action: Intent) {
        let opt = self.editor.as_ref().map_or_else(
            || self.project.as_ref().is_some_and(|p| p.optimized),
            |e| e.profile,
        );
        match action {
            Intent::Close => {
                self.closing = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Intent::Document(p) => {
                self.pending = Some(Task::start(ctx, "Reading model", move |_| {
                    Draft::read(&p, opt).map(Box::new).map(Loaded::Doc)
                }))
            }
            Intent::Open(p) => {
                self.pending = Some(Task::start(ctx, "Scanning project", move |stop| {
                    Project::open(&p, stop).map(Loaded::Workspace)
                }))
            }
            Intent::New(p) => {
                self.pending = Some(Task::start(ctx, "Creating project", move |stop| {
                    std::fs::create_dir(&p).map_err(|e| {
                        format!(
                            "Choose a new folder inside an existing directory. {} ({e})",
                            p.display()
                        )
                    })?;
                    Project::open(&p, stop).map(Loaded::Workspace)
                }))
            }
        }
    }
    fn picked(&mut self, ctx: &egui::Context, kind: Target, p: PathBuf) {
        match kind {
            Target::Project => self.request(ctx, Intent::Open(p)),
            Target::New => self.request(ctx, Intent::New(p)),
            Target::Copy => {
                if let Some(doc) = &self.editor {
                    self.saving = Some(doc.save(ctx, Some(p)));
                }
            }
            Target::Program => self.runner.config.exe = display(&p),
            Target::Deck => self.runner.config.input = display(&p),
            Target::Coordinates => self.runner.config.coords = display(&p),
            Target::Output => self.runner.config.out = display(&p),
            Target::Export => self.out = display(&p),
            _ => {}
        }
    }
    fn open_results(&mut self, ctx: &egui::Context, i: usize) {
        let Some(record) = self.project.as_ref().and_then(|p| p.records.get(i)) else {
            return;
        };
        self.page = Page::Results;
        self.selected = i;
        self.table = None;
        let run = record.run.clone();
        self.pending = Some(Task::start(ctx, "Reading table", move |_| {
            Snapshot::read(&run).map(|s| Loaded::Counts(i, s))
        }));
    }
    fn join_history(&mut self, ctx: &egui::Context) {
        if self.joining.is_some() || self.pending.is_some() {
            return;
        }
        if let Some(r) = self
            .project
            .as_ref()
            .and_then(|p| p.records.get(self.selected))
            .cloned()
        {
            let root = self.root();
            self.joining = Some(Task::start(ctx, "Joining native segments", move |_| {
                history::merge(&root, r)
            }));
        }
    }
    fn refresh(&mut self, ctx: &egui::Context) {
        let path = self.root();
        self.request(ctx, Intent::Open(path));
    }
    fn after_load(&mut self, ctx: &egui::Context, result: Result<Loaded>) {
        match result {
            Err(e) => self.fail(e),
            Ok(Loaded::Workspace(p)) => {
                let load = p.focus.clone();
                let counts = p.records.iter().position(|r| r.count_file().is_file());
                let results_only = p.models.is_empty();
                self.note(format!(
                    "Opened {}   •   {} model files   /   {} runs",
                    filename(&p.root),
                    p.models.len(),
                    p.records.len()
                ));
                self.path = display(&p.root);
                self.runner = run::Manager::default();
                if self.out.is_empty() {
                    self.out = display(&default_output(&p.root, "export"));
                }
                self.page = Page::Project;
                self.editor = None;
                self.selected = 0;
                self.table = None;
                self.project = Some(p);
                if let Some(path) = load {
                    self.perform(ctx, Intent::Document(path));
                } else if results_only && let Some(i) = counts {
                    self.open_results(ctx, i);
                }
            }
            Ok(Loaded::Doc(d)) => {
                self.note(format!("Opened {}", display(&d.path)));
                if !self.runner.running() && !d.mol() {
                    self.runner.reset();
                    self.runner.config.fresh(
                        &self.root(),
                        &d.path,
                        d.profile,
                        self.project.as_ref().and_then(|p| p.coords.as_deref()),
                    );
                }
                self.editor = Some(*d);
                self.page = Page::Model;
            }
            Ok(Loaded::Counts(i, s)) => {
                self.selected = i;
                self.note(format!("Loaded {} samples", s.table.times.len()));
                self.table = Some(s);
                self.select(0);
            }
        }
    }
    fn poll(&mut self, ctx: &egui::Context) {
        if let Some(r) = self.pending.as_ref().and_then(Task::poll) {
            self.pending = None;
            self.after_load(ctx, r);
        }
        if let Some(r) = self.saving.as_ref().and_then(Task::poll) {
            self.saving = None;
            match r {
                Err(e) => self.fail(e),
                Ok((doc, backup)) => {
                    if let Some(p) = &mut self.project
                        && !p.models.contains(&doc.path)
                    {
                        p.models.push(doc.path.clone());
                    }
                    self.note(format!(
                        "Saved {}{}",
                        display(&doc.path),
                        backup
                            .map(|p| format!("   •   Backup {}", display(&p)))
                            .unwrap_or_default()
                    ));
                    if !self.runner.running() && !doc.mol() {
                        self.runner.reset();
                        self.runner.config.fresh(
                            &self.root(),
                            &doc.path,
                            doc.profile,
                            self.project.as_ref().and_then(|p| p.coords.as_deref()),
                        );
                    }
                    self.editor = Some(doc);
                    self.page = Page::Model;
                }
            }
        }
        if let Some(r) = self.editor.as_mut().and_then(Draft::poll) {
            match r {
                Ok(s) => self.note(s),
                Err(e) => self.fail(e),
            }
        }
        if let Some(result) = self.joining.as_ref().and_then(Task::poll) {
            self.joining = None;
            match result {
                Ok(record) => {
                    let name = display(&record.run.path);
                    if let Some(p) = &mut self.project {
                        let i = p.records.len();
                        p.records.push(record);
                        self.note(format!("Joined history saved in {name}"));
                        self.open_results(ctx, i);
                    }
                }
                Err(e) => self.fail(e),
            }
        }
        self.run_to_status(ctx);
        let label = match self.page {
            Page::Project => self
                .project
                .as_ref()
                .map(|p| filename(&p.root))
                .unwrap_or_else(|| "Welcome".into()),
            Page::Model => self
                .editor
                .as_ref()
                .map(|d| {
                    format!(
                        "{}{}",
                        filename(&d.path),
                        if d.checked.as_ref().is_some_and(Result::is_ok) {
                            " • Checked"
                        } else if d.dirty() {
                            " *"
                        } else {
                            ""
                        }
                    )
                })
                .unwrap_or_else(|| "Model".into()),
            Page::Simulation => format!("Simulation | {}", self.runner.status),
            Page::Results => self
                .table
                .as_ref()
                .map(|s| format!("{} | {}", s.source, s.table.fields[self.series.field]))
                .unwrap_or_else(|| "Results".into()),
        };
        if self.title != label {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
                "GROOVE Studio | {label}"
            )));
            self.title = label;
        }
    }

    fn model(&mut self, ui: &mut Ui) {
        let Some(doc) = &mut self.editor else {
            heading(
                ui,
                "Open a model",
                "Choose an input or template in the project tree, or open an existing file.",
            );
            if ui.add(primary("Open model…")).clicked() {
                self.choose(ui.ctx(), Target::Project, self.root());
            }
            return;
        };
        let action = doc.show(ui);
        let path = doc.path.clone();
        match action {
            Some(EditAction::Check) => doc.check(ui.ctx()),
            Some(EditAction::Reload) => self.request(ui.ctx(), Intent::Document(path)),
            Some(EditAction::Replace) => self.prompt = Some(Prompt::Replace),
            Some(EditAction::Copy) => {
                let mut dest = path.clone();
                let name = path.file_stem().unwrap_or_default().to_string_lossy();
                dest.set_file_name(format!(
                    "{name}-edited.{}",
                    if doc.mol() { "mol" } else { "inp" }
                ));
                self.choose(ui.ctx(), Target::Copy, dest);
            }
            Some(EditAction::Simulate) => self.configure(),
            None => {}
        }
    }
    fn select(&mut self, i: usize) {
        if let Some(s) = &self.table {
            self.series = s.select(i);
            self.generation += 1;
        }
    }
    fn export(&mut self) {
        if let Some(s) = &self.table {
            match s.export(&self.series, Path::new(&self.out)) {
                Ok(()) => self.note(format!("Saved counts.csv and counts.svg to {}", self.out)),
                Err(e) => self.fail(e),
            }
        }
    }
    fn results(&mut self, ui: &mut Ui) {
        if self
            .project
            .as_ref()
            .and_then(|p| p.records.get(self.selected))
            .is_some_and(|r| r.receipt["stream"] == "native_checkpoint")
            && ui.button("Join segments   Alt+M").clicked()
        {
            self.join_history(ui.ctx());
        }
        let Some(s) = &self.table else {
            heading(
                ui,
                "Results",
                "Select an existing run in the sidebar to view its data.",
            );
            return;
        };
        heading(
            ui,
            &s.table.fields[self.series.field],
            &format!(
                "{} samples  •  {}  •  Scroll to zoom and double-click to restore",
                s.table.times.len(),
                s.source
            ),
        );
        let mut selected = None;
        ui.horizontal_wrapped(|ui| {
            for (i, f) in s.table.fields.iter().enumerate() {
                if ui.selectable_label(self.series.field == i, f).clicked() {
                    selected = Some(i);
                }
            }
        });
        if let Some(i) = selected {
            self.select(i);
        }
        egui_plot::Plot::new(("count", self.generation))
            .height((ui.available_height() - 55.).max(100.))
            .x_axis_label(self.series.axis)
            .y_axis_label("Copies")
            .include_y(0.)
            .show(ui, |p| {
                let pts = self.series.points.as_slice();
                p.line(egui_plot::Line::new("Copies", pts).color(SEA).width(2.5));
                if pts.len() < 1500 {
                    p.points(egui_plot::Points::new("Copies", pts).color(SEA).radius(4.));
                }
            });
        ui.horizontal(|ui| {
            ui.add(TextEdit::singleline(&mut self.out).desired_width(ui.available_width() - 210.));
            if ui.add(primary("Save CSV + SVG   F7")).clicked() {
                self.export();
            }
        });
    }
}
