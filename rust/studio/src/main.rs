//! Native scientific desktop. Core workflow operations remain usable without eframe.
mod canvas;
mod display_check;
mod editor;
mod experiments;
mod figure;
mod geometry;
mod history;
mod plot;
mod project;
mod results;
mod run;
mod run_ui;
mod shell;
mod snapshot;
mod table;
mod task;
mod theme;
mod trajectory;
mod view;
use editor::{Draft, EditAction};
use eframe::egui::{self, Button, Key, RichText, ScrollArea, TextEdit, Ui, vec2};
use project::{Browser, Project, Target, default_output, display, filename, is, relative};
use std::path::{Path, PathBuf};
use task::{Result, Task};
use theme::*;
use view::View;

const HELP: &str = "groove-studio [PROJECT|MODEL.inp|MODEL.groove.json] [--out NEW_FOLDER]
groove-studio --trajectory PATH [--model FILE.inp] [--pdb | --xyz] [--segment] [--out NEW_FOLDER]
groove-studio --geometry MODEL.inp|TEMPLATE.mol [--check-display]
groove-studio --check-display
Alt+8 opens Experiments. Read a model or open a plan, design JSON or run directory.
Alt+7 opens 3D in a project. Choose a run, a numbered PDB file or trajectory.xyz.
Follow saved restarts by default. Use --segment for the selected run alone.
Space plays or pauses. Left and right step. Alt+E opens frame export.
--renderer glow uses OpenGL. --renderer wgpu requires the optional wgpu build.
Open an existing input, project or run in the native GROOVE Studio desktop.
Alt+J saves an input and templates. Open a model JSON to review and restore it.
Alt+G inspects local template geometry. Alt+E opens the template or edits the selected site.
Ctrl+O opens a project. Ctrl+S saves an edited copy. F4 checks a model.
F5 refreshes. F6 selects another count series. F7 exports. F1 lists shortcuts.
--check-display verifies a welcome frame or the requested --geometry view, then closes.
A display is required. Use groove inspect on a headless system.";
fn main() -> eframe::Result {
    let mut args = std::env::args().skip(1);
    let mut probe = None;
    let mut initial = None;
    let mut geometry = false;
    let mut out = None;
    let mut movie = trajectory::Request {
        history: true,
        ..Default::default()
    };
    let mut renderer = None;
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
            "--check-display" if probe.is_none() => {
                probe = Some(display_check::DisplayCheck::default())
            }
            "--geometry" if !geometry => geometry = true,
            "--trajectory" if movie.path.as_os_str().is_empty() => {
                movie.path = PathBuf::from(
                    args.next()
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| usage()),
                );
            }
            "--model" if movie.model.is_none() => {
                movie.model = Some(PathBuf::from(
                    args.next()
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| usage()),
                ));
            }
            "--pdb" | "--xyz" if movie.source.is_none() => {
                use nerdss_rs::analysis::motion::Format;
                movie.source = Some(if arg == "--pdb" {
                    Format::Pdb
                } else {
                    Format::Xyz
                });
            }
            "--segment" if movie.history => movie.history = false,
            "--renderer" if renderer.is_none() => {
                renderer = Some(match args.next().as_deref() {
                    Some("glow") => eframe::Renderer::Glow,
                    #[cfg(feature = "wgpu")]
                    Some("wgpu") => eframe::Renderer::Wgpu,
                    #[cfg(not(feature = "wgpu"))]
                    Some("wgpu") => {
                        eprintln!(
                            "This Studio build uses Glow. For wgpu, build rust/studio with --features wgpu."
                        );
                        std::process::exit(2)
                    }
                    _ => usage(),
                });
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
    let trajectory = !movie.path.as_os_str().is_empty();
    if geometry
        && !initial
            .as_ref()
            .is_some_and(|p| (is(p, "inp") || is(p, "mol")) && p.is_file())
        || probe.is_some() && (initial.is_some() && !geometry || out.is_some() || trajectory)
        || initial.is_some() && trajectory
        || !trajectory && (movie.source.is_some() || movie.model.is_some() || !movie.history)
    {
        usage()
    }
    if cfg!(target_os = "linux") && std::env::var_os("DISPLAY").is_none_or(|v| v.is_empty()) {
        eprintln!(
            "GROOVE Studio requires X11 and OpenGL. Set DISPLAY on a graphical host or use groove inspect and groove plot without a display."
        );
        std::process::exit(2);
    }
    // Windows installations may only expose legacy OpenGL. Keep Glow
    // selectable on dual-renderer builds, including the Windows package.
    #[cfg(all(windows, feature = "wgpu"))]
    let preferred = eframe::Renderer::Wgpu;
    #[cfg(not(all(windows, feature = "wgpu")))]
    let preferred = eframe::Renderer::Glow;
    let renderer = renderer.unwrap_or(preferred);
    if let Some(check) = &mut probe {
        check.geometry = geometry;
        check.backend = if matches!(renderer, eframe::Renderer::Glow) {
            "OpenGL"
        } else {
            "wgpu"
        };
    }
    let options = eframe::NativeOptions {
        renderer,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1250., 810.])
            .with_min_inner_size([810., 550.]),
        ..Default::default()
    };
    let display_check = probe.clone();
    eframe::run_native(
        "GROOVE Studio",
        options,
        Box::new(move |cc| {
            #[cfg(feature = "wgpu")]
            if let Some(state) = &cc.wgpu_render_state {
                println!("Studio adapter {:?}", state.adapter.get_info());
            }
            style(&cc.egui_ctx, false);
            let mut app = Studio {
                display_check,
                open_geometry: geometry,
                custom_out: out.is_some(),
                out: out.unwrap_or_default(),
                ..Default::default()
            };
            if trajectory {
                app.page = Page::Trajectory;
                app.viewer.folder = app.out.clone();
                app.viewer.open(&cc.egui_ctx, movie);
            } else if let Some(p) = initial {
                app.request(&cc.egui_ctx, Intent::Open(p));
            }
            Ok(Box::new(app))
        }),
    )?;
    if probe.is_some_and(|v| !v.passed()) {
        eprintln!(
            "Unable to verify the Studio frame. Check the input, display and graphics runtime."
        );
        std::process::exit(2);
    }
    Ok(())
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
enum Page {
    #[default]
    Project,
    Model,
    Simulation,
    Results,
    Analysis,
    Export,
    Trajectory,
    Experiments,
}
const TABS: &[(Page, &str, Key)] = &[
    (Page::Project, "Project", Key::Num1),
    (Page::Model, "Model", Key::Num2),
    (Page::Simulation, "Simulation", Key::Num3),
    (Page::Results, "Results", Key::Num4),
    (Page::Analysis, "Analysis", Key::Num5),
    (Page::Export, "Export", Key::Num6),
    (Page::Trajectory, "3D", Key::Num7),
    (Page::Experiments, "Experiments", Key::Num8),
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
    Snapshot(PathBuf, Box<nerdss_rs::ModelProject>),
    Doc(Box<Draft>),
    Sheet(Box<View>),
}
#[derive(Default)]
struct Studio {
    display_check: Option<display_check::DisplayCheck>,
    open_geometry: bool,
    page: Page,
    viewer: trajectory::Viewer,
    project: Option<Project>,
    path: String,
    editor: Option<Draft>,
    pending: Option<Task<Loaded>>,
    saving: Option<Task<(Draft, Option<PathBuf>)>>,
    joining: Option<Task<project::Record>>,
    pick: Option<Browser>,
    transfer: Option<snapshot::Dialog>,
    prompt: Option<Prompt>,
    night: bool,
    sidebar: bool,
    console: bool,
    closing: bool,
    close_after_run: bool,
    runner: run::Manager,
    experiments: experiments::Workspace,
    error: bool,
    message: String,
    log: Vec<String>,
    out: String,
    selected: usize,
    custom_out: bool,
    table: Option<Box<View>>,
    explore: results::Explorer,
    export_opts: figure::Export,
    exporting: Option<Task<String>>,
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
        if self.transfer.is_some() {
            self.fail("Finish the model snapshot dialog before continuing.");
            return;
        }
        if self.exporting.is_some() || self.viewer.busy() {
            self.fail("Wait for export to finish before changing projects or closing.");
            return;
        }
        if self.joining.is_some() {
            self.fail("Finish joining the saved segments before changing projects or closing.");
            return;
        }
        if self.experiments.busy() {
            if self.experiments.running() && matches!(action, Intent::Close) {
                self.prompt = Some(Prompt::StopClose);
            } else {
                self.fail(
                    "Wait for the current experiment action before changing projects or closing.",
                );
            }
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
            Intent::Open(p) if is(&p, "json") && !p.is_dir() => {
                self.pending = Some(Task::start(ctx, "Reading model snapshot", move |_| {
                    let project = nerdss_rs::ModelProject::open(&p)?;
                    Ok(Loaded::Snapshot(p, Box::new(project)))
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
            Target::Experiment(field) => self.experiments.picked(field, &p),
            Target::Project => self.request(ctx, Intent::Open(p)),
            Target::SnapshotOut => {
                if let Some(dialog) = &mut self.transfer {
                    dialog.destination = display(&p);
                }
            }
            Target::SnapshotCenters => {
                if let Some(dialog) = &mut self.transfer {
                    dialog.centers = display(&p);
                }
            }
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
            Target::Movie => self.viewer.configure(ctx, p),
            Target::FrameModel => self.viewer.model(ctx, p),
            Target::FrameOut => self.viewer.folder = display(&p),
            Target::Export => self.out = display(&p),
            Target::Table => self.open_table(ctx, p),
        }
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
            Err(e) => {
                self.open_geometry = false;
                self.fail(e);
            }
            Ok(Loaded::Snapshot(path, project)) => {
                self.transfer = Some(snapshot::Dialog::restoring(path, *project));
            }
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
                self.experiments = experiments::Workspace::default();
                self.explore = Default::default();
                self.viewer = Default::default();
                if !self.custom_out {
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
                    self.page = Page::Analysis;
                } else if results_only
                    && self.project.as_ref().is_some_and(|p| !p.records.is_empty())
                {
                    self.open_results(ctx, 0);
                }
            }
            Ok(Loaded::Doc(mut d)) => {
                if std::mem::take(&mut self.open_geometry) {
                    d.open_geometry();
                }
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
            Ok(Loaded::Sheet(view)) => {
                self.generation += 1;
                self.note(format!(
                    "Loaded {} rows   •   {}   •   {}",
                    view.data.x.len(),
                    view.data.kind.title(),
                    view.data.source
                ));
                self.table = Some(view);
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
        self.experiment_updates(ctx);
        self.explorer_poll(ctx);
        if let Some(result) = self.viewer.poll(
            ctx,
            self.page == Page::Trajectory && self.pick.is_none() && self.prompt.is_none(),
        ) {
            match result {
                Ok(s) => self.note(s),
                Err(e) => self.fail(e),
            }
        }
        let label = match self.page {
            Page::Trajectory => self.viewer.label(),
            Page::Experiments => self.experiments.label(),
            Page::Project => self
                .project
                .as_ref()
                .map(|p| filename(&p.root))
                .unwrap_or_else(|| "Welcome".into()),
            Page::Model => self
                .editor
                .as_ref()
                .map(|d| {
                    if let Some(label) = d.geometry_label() {
                        return format!("{} | {label}", filename(&d.path));
                    }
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
            Page::Results | Page::Analysis | Page::Export => {
                let status = self.table.as_ref().map_or_else(
                    || {
                        if self.explore.history {
                            "Record".into()
                        } else {
                            "Select a table".into()
                        }
                    },
                    |v| {
                        format!(
                            "{}{}",
                            if v.ready() { "Ready | " } else { "Loading | " },
                            v.label()
                        )
                    },
                );
                format!("{:?} | {status}", self.page)
            }
        };
        let label = if let Some(dialog) = &self.transfer {
            dialog.label().to_owned()
        } else if let Some(t) = &self.pending {
            format!("{} | {label}", t.label)
        } else {
            label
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
            Some(EditAction::Template(file)) => {
                self.request(ui.ctx(), Intent::Document(path.with_file_name(file)))
            }
            Some(EditAction::Snapshot(text)) => {
                let c = &self.runner.config;
                let coords = if Path::new(&c.input) == path && c.resume.is_none() {
                    c.coords.clone()
                } else {
                    String::new()
                };
                if self.pending.is_none() {
                    self.transfer = Some(snapshot::Dialog::saving(path, text, doc.profile, coords));
                } else {
                    self.fail("Wait until the project finishes loading.");
                }
            }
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
}
