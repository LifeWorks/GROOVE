//! Native parameter studies. File reads, plan checks, solver coordination and
//! full-resolution exports run on workers. Only presentation lives here.
mod columns;
mod compare;
mod design;
mod monitor;

use super::*;
use egui::Context;
use nerdss_rs::experiment::{Action, Execution, Plan, Review, Selection, Task as Replica};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Default, PartialEq, Clone, Copy)]
enum Screen {
    #[default]
    Design,
    Preview,
    Tasks,
    Comparison,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Location {
    Input,
    Coordinates,
    Open,
    Destination,
    Save,
    Export,
    Solver,
}

#[derive(Default)]
struct Paths {
    source: String,
    input: String,
    coords: String,
    folder: String,
    save: String,
    export: String,
    solver: String,
}

impl Paths {
    fn field(&mut self, target: Location) -> &mut String {
        match target {
            Location::Input => &mut self.input,
            Location::Coordinates => &mut self.coords,
            Location::Open => &mut self.source,
            Location::Destination => &mut self.folder,
            Location::Save => &mut self.save,
            Location::Export => &mut self.export,
            Location::Solver => &mut self.solver,
        }
    }
}

enum Event {
    Fields(Box<design::Source>),
    Plan(Arc<Plan>),
    Open(Arc<Plan>, PathBuf, Vec<Replica>),
    Finished(PathBuf, Vec<Replica>, Option<String>),
    Status(Vec<Replica>),
    Log(String),
    Saved(String),
    Compared(Arc<Review>),
    Exported(String),
}

#[derive(Default)]
pub struct Workspace {
    page: Screen,
    paths: Paths,
    form: design::Form,
    plan: Option<Arc<Plan>>,
    root: Option<PathBuf>,
    tasks: Vec<Replica>,
    running: bool,
    stopping: bool,
    work: Option<Task<Event>>,
    watch: Option<Task<Vec<Replica>>>,
    last_read: Option<Instant>,
    selected: usize,
    reviewed: bool,
    endpoint: String,
    initial: String,
    log: String,
    outcome: String,
    error: String,
    review: Option<Arc<Review>>,
    columns: columns::Choices,
    row: usize,
    visible: Vec<bool>,
    partial: bool,
    reset: bool,
    browsing: Option<Location>,
    initialized: bool,
}

impl Workspace {
    pub fn busy(&self) -> bool {
        self.work.is_some()
    }
    pub fn running(&self) -> bool {
        self.running
    }
    pub fn stop(&mut self) {
        if self.running
            && let Some(t) = &self.work
        {
            t.cancel();
            self.stopping = true;
        }
    }
    pub fn picked(&mut self, target: Location, p: &Path) {
        *self.paths.field(target) = display(p);
        if matches!(target, Location::Input | Location::Coordinates) {
            self.form.source = None;
        }
    }
    pub fn label(&self) -> String {
        let status = if self.busy() {
            self.work.as_ref().unwrap().label
        } else if !self.error.is_empty() {
            "Attention"
        } else {
            match self.page {
                Screen::Design if self.form.source.is_some() => "Fields",
                Screen::Design => "Design",
                Screen::Preview => "Preview",
                Screen::Tasks => "Tasks",
                Screen::Comparison if !self.outcome.is_empty() => "Exported",
                Screen::Comparison => "Comparison",
            }
        };
        format!("Experiments | {status}")
    }
    fn start(&mut self, task: Task<Event>) {
        self.outcome.clear();
        self.error.clear();
        self.work = Some(task);
    }
    fn open(&mut self, ctx: &Context) {
        self.reset_study();
        let file = PathBuf::from(&self.paths.source);
        self.start(Task::start(ctx, "Reading experiment", move |_| {
            let plan = Arc::new(Plan::review(&file)?);
            if file.is_dir() && file.join("experiment.id").is_file() {
                let rows = plan.status(&file)?;
                Ok(Event::Open(plan, file, rows))
            } else {
                Ok(Event::Plan(plan))
            }
        }));
    }
    fn reset_study(&mut self) {
        self.tasks.clear();
        self.root = None;
        self.plan = None;
        self.review = None;
        self.columns = columns::Choices::default();
        self.partial = false;
        self.selected = 0;
        self.reviewed = false;
        self.log.clear();
        self.initial.clear();
        self.outcome.clear();
        self.error.clear();
    }
    fn update_tasks(&mut self, root: PathBuf, tasks: Vec<Replica>) {
        self.page = Screen::Tasks;
        self.paths.folder = display(&root);
        self.root = Some(root);
        self.tasks = tasks;
        self.review = None;
        self.columns = columns::Choices::default();
        self.log.clear();
        self.reviewed = false;
    }
    fn monitor(&mut self, ctx: &Context) {
        if self.running {
            ctx.request_repaint_after(Duration::from_millis(160));
            if let Some(result) = self.watch.as_ref().and_then(Task::poll) {
                if let Ok(tasks) = result {
                    self.tasks = tasks;
                }
                self.watch = None;
            } else if self
                .last_read
                .is_none_or(|at| at.elapsed() > Duration::from_millis(550))
                && self.watch.is_none()
            {
                let root = PathBuf::from(&self.paths.folder);
                let plan = self.plan.clone().unwrap();
                self.last_read = Some(Instant::now());
                self.watch = Some(Task::start(ctx, "Updating task list", move |_| {
                    plan.status(&root)
                }));
            }
        }
    }
    pub fn poll(&mut self, ctx: &Context) -> Option<Result<String>> {
        self.monitor(ctx);
        let event = self.work.as_ref()?.poll()?;
        self.work = None;
        self.columns.loading = false;
        self.watch = None;
        self.last_read = None;
        if self.running && event.is_err() && self.root.is_none() {
            self.page = Screen::Preview;
            self.tasks.clear();
        }
        self.running = false;
        self.stopping = false;
        let msg = match event {
            Err(e) => {
                self.error = e.clone();
                return Some(Err(e));
            }
            Ok(Event::Fields(source)) => {
                self.reset_study();
                self.form.use_source(source);
                self.page = Screen::Design;
                "Model loaded. Choose one parameter and include its original value in the scan."
                    .into()
            }
            Ok(Event::Plan(plan)) => {
                self.reset_study();
                self.endpoint = plan.until().to_string();
                self.plan = Some(plan);
                self.page = Screen::Preview;
                "Values and seeds are fixed for this preview. Save the plan or start in a new folder.".into()
            }
            Ok(Event::Open(plan, root, tasks)) => {
                self.reset_study();
                self.endpoint = plan.until().to_string();
                self.plan = Some(plan);
                self.update_tasks(root, tasks);
                "Opened existing experiment. No solver started.".into()
            }
            Ok(Event::Finished(root, tasks, error)) => {
                self.update_tasks(root, tasks);
                if let Some(e) = error {
                    self.error = e.clone();
                    return Some(Err(e));
                }
                self.progress()
            }
            Ok(Event::Status(tasks)) => {
                self.tasks = tasks;
                self.progress()
            }
            Ok(Event::Saved(file)) => {
                self.outcome = format!("Saved {file}");
                self.outcome.clone()
            }
            Ok(Event::Log(text)) => {
                self.log = text;
                "Read the latest lines of the selected attempt.".into()
            }
            Ok(Event::Compared(review)) => {
                let report = &review.reports[0];
                self.row = self
                    .columns
                    .cursor
                    .take()
                    .unwrap_or(usize::MAX)
                    .min(report.rows.len().saturating_sub(1));
                self.visible = vec![true; report.groups.len()];
                self.review = Some(review);
                self.page = Screen::Comparison;
                self.reset = true;
                "Independent replicas grouped by condition. Select a saved row to read contrasts."
                    .into()
            }
            Ok(Event::Exported(path)) => {
                self.outcome = format!("Exported to {path}");
                self.outcome.clone()
            }
        };
        Some(Ok(msg))
    }
    fn path(&mut self, ui: &mut Ui, target: Location, label: &str, hint: &str, key: Key) -> bool {
        ui.horizontal(|ui| {
            ui.allocate_ui(vec2(122., 26.), |ui| {
                ui.set_width(122.);
                ui.label(label);
            });
            let value = self.paths.field(target);
            let edit = ui.add(
                TextEdit::singleline(value)
                    .hint_text(hint)
                    .margin(6)
                    .desired_width((ui.available_width() - 98.).max(50.)),
            );
            if hot(ui, key) {
                edit.request_focus();
            }
            let changed = edit.changed();
            edit.on_hover_text(format!("Alt+{key:?}   {value}"));
            if ui.button("Browse…").clicked() {
                self.browsing = Some(target)
            }
            changed
        })
        .inner
    }
    fn show(&mut self, ui: &mut Ui, allow_start: bool) {
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            heading(ui, "Experiments", "");
            ui.add_space(14.);
            for (page, title, available) in [
                (Screen::Design, "Design", true),
                (Screen::Preview, "Preview", self.plan.is_some()),
                (Screen::Tasks, "Tasks", self.root.is_some()),
                (
                    Screen::Comparison,
                    "Comparison",
                    self.review.is_some() || self.page == Screen::Comparison,
                ),
            ] {
                if ui
                    .add_enabled(
                        available && (!self.busy() || self.columns.loading),
                        Button::selectable(self.page == page, title),
                    )
                    .clicked()
                    || (page == Screen::Design
                        && self.page == Screen::Comparison
                        && (!self.busy() || self.columns.loading)
                        && hot(ui, Key::Y))
                {
                    if page != self.page {
                        self.cancel_review();
                    }
                    self.page = page;
                    self.error.clear();
                    self.outcome.clear();
                }
            }
            if let Some(plan) = self.plan.as_ref() {
                right(ui, |ui| faint(ui, format!("Plan   {}", plan.id())));
            }
        });
        ui.separator();
        if self.running {
            faint(
                ui,
                "Running in the background. Stop with F10 or use the bottom status bar.",
            );
        } else if let Some(work) = &self.work {
            let label = work.label;
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(label);
                if self.columns.loading && (ui.button("Cancel read").clicked() || hot(ui, Key::X)) {
                    self.cancel_review();
                }
            });
        }
        if !self.error.is_empty() {
            ui.colored_label(warn(ui), &self.error);
        } else if !self.outcome.is_empty() {
            ui.colored_label(accent(ui), &self.outcome);
        }
        let page = self.page;
        let idle = !self.busy();
        ScrollArea::vertical()
            .id_salt(("study", page as u8))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_enabled_ui(
                    idle || self.columns.loading || (self.running && page == Screen::Tasks),
                    |ui| match page {
                        Screen::Design => self.design(ui, &ctx),
                        Screen::Preview => self.preview(ui, &ctx, allow_start),
                        Screen::Tasks => self.tasks_page(ui, &ctx, allow_start && idle),
                        Screen::Comparison => self.comparison(ui, &ctx),
                    },
                );
            });
    }
}

fn pressed(ui: &Ui, k: Key) -> bool {
    ui.is_enabled() && !egui::Popup::is_any_open(ui.ctx()) && ui.input(|i| i.key_pressed(k))
}

impl Studio {
    pub fn experiment_view(&mut self, ui: &mut Ui) {
        if !self.experiments.initialized {
            self.experiments.initialized = true;
            self.experiments.defaults(&self.root(), &self.runner.config);
        }
        if self.editor.as_ref().is_some_and(Draft::dirty) {
            ui.colored_label(
                warn(ui),
                "Unsaved edits stay in the Model editor. Read a saved file or use a reviewed plan.",
            );
        }
        if self.runner.running() {
            ui.colored_label(
                warn(ui),
                "A local batch is running. Wait before launching an experiment.",
            );
        }
        self.experiments
            .show(ui, !self.runner.running() && self.pending.is_none());
        if let Some(target) = self.experiments.browsing.take() {
            let value = self.experiments.paths.field(target).clone();
            let path = if value.is_empty() {
                self.root()
            } else {
                PathBuf::from(value)
            };
            self.choose(ui.ctx(), Target::Experiment(target), path)
        }
    }

    pub fn experiment_updates(&mut self, ctx: &Context) {
        if let Some(result) = self.experiments.poll(ctx) {
            match result {
                Ok(note) => self.note(note),
                Err(error) => self.fail(error),
            }
            if self.close_after_run && !self.runner.running() {
                self.close_after_run = false;
                self.request(ctx, Intent::Close)
            }
        }
    }
}
