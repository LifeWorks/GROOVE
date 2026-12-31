use super::*;
use crate::{
    project::Record,
    run::{self, Manager, Strategy},
};
use egui::{Context, ProgressBar};

fn field(ui: &mut Ui, label: &str, value: &mut String, hint: &str, key: Key, width: f32) {
    ui.horizontal(|ui| {
        ui.label(label);
        let f = ui.add(
            TextEdit::singleline(value)
                .desired_width(width)
                .margin(6)
                .hint_text(hint),
        );
        if hot(ui, key) {
            f.request_focus();
        }
        f.on_hover_text(format!("Alt+{key:?}"));
    });
}
fn path_row(ui: &mut Ui, label: &str, value: &mut String, hint: &str, key: Key) -> bool {
    ui.horizontal(|ui| {
        ui.allocate_ui(vec2(120., 26.), |ui| {
            ui.set_width(120.);
            ui.label(label);
        });
        let response = ui.add(
            TextEdit::singleline(value)
                .desired_width((ui.available_width() - 115.).max(80.))
                .margin(6)
                .hint_text(hint),
        );
        if hot(ui, key) {
            response.request_focus();
        }
        response.on_hover_text(format!("{value}\nAlt+{key:?}"));
        ui.button("Browse…").clicked()
    })
    .inner
}

impl Studio {
    pub fn configure(&mut self) {
        if self.runner.running() {
            self.page = Page::Simulation;
            return;
        }
        let Some(d) = &self.editor else {
            self.fail("Open an .inp model first.");
            return;
        };
        if d.dirty() || d.mol() {
            self.fail("Open a saved .inp deck before configuring a simulation.");
            return;
        }
        self.runner.reset();
        self.runner.config.fresh(
            &self.root(),
            &d.path,
            d.profile,
            self.project.as_ref().and_then(|p| p.coords.as_deref()),
        );
        self.page = Page::Simulation;
    }

    pub fn run_to_status(&mut self, ctx: &Context) {
        let was_running = self.runner.running();
        if let Some(r) = self.runner.poll(ctx) {
            match r {
                Ok(s) => self.note(s),
                Err(e) => self.fail(e),
            }
        }
        if !was_running || self.runner.running() {
            return;
        }
        let mut load = None;
        if let Some(p) = &mut self.project {
            for item in &self.runner.finished {
                let mut record = item.clone();
                record.run.relative = relative(&p.root, &item.run.path);
                let i = if let Some(i) = p
                    .records
                    .iter()
                    .position(|old| old.run.path == record.run.path)
                {
                    p.records[i] = record;
                    i
                } else {
                    p.records.push(record);
                    p.records.len() - 1
                };
                if load.is_none() && item.state == "completed" && item.count_file().is_file() {
                    load = Some(i);
                }
            }
        }
        if self.close_after_run {
            self.close_after_run = false;
            self.request(ctx, Intent::Close);
        } else if self.page == Page::Simulation
            && self.runner.status == "Completed"
            && let Some(i) = load
        {
            self.open_results(ctx, i);
        }
    }

    pub fn use_receipt(&mut self, r: Record, continuation: bool) {
        if self.runner.running() {
            self.fail("Wait for the current batch to finish or stop it first.");
            return;
        }
        let mut config = self.runner.config.clone();
        let result = if continuation {
            config.continuation(&r)
        } else {
            config.replay(&self.root(), &r)
        };
        match result {
            Ok(()) => {
                self.runner.reset();
                self.runner.config = config;
                self.page = Page::Simulation;
                self.note(if continuation {
                    "Continue the saved stream. Select a new segment name and absolute final index."
                } else {
                    "Replay uses the recorded input snapshot, coordinates and initial seed."
                });
            }
            Err(e) => self.fail(e),
        }
    }

    pub fn record_csv(&mut self, records: &[Record]) {
        let mut path = self.root().join("run-records.csv");
        for n in 1.. {
            if !path.exists() {
                break;
            }
            path = self.root().join(format!("run-records-{n}.csv"));
        }
        match run::save_records(records, &path) {
            Ok(()) => self.note(format!("Saved {}", display(&path))),
            Err(e) => self.fail(e),
        }
    }

    pub fn simulation(&mut self, ui: &mut Ui) {
        if self.runner.inspect {
            self.monitor(ui);
            return;
        }
        if self.runner.config.input.is_empty()
            && self.editor.as_ref().is_some_and(|d| !d.dirty() && !d.mol())
        {
            self.configure();
        }
        let busy = self.runner.preparing.is_some();
        let draft = self.editor.as_ref().is_some_and(Draft::dirty);
        let fresh = self.runner.config.resume.is_none();
        let mut browse = None;
        let mut new = false;
        let mut prepare = false;
        let mut start = false;
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(if fresh {
                    "Local simulation"
                } else {
                    "Continue simulation"
                })
                .size(22.)
                .strong()
                .color(ink(ui)),
            );
            if !fresh && ui.button("New experiment").clicked() {
                new = true;
            }
            if busy {
                ui.spinner();
                ui.label("Checking the model and files…");
            } else {
                prepare = ui.add_enabled(!draft, primary("Preview   F8")).clicked()
                    || ui.is_enabled() && !draft && ui.input(|i| i.key_pressed(Key::F8));
                let ready = self.runner.ready.is_some() && !self.runner.dirty() && !draft;
                start = ui.add_enabled(ready, primary("Start   F9")).clicked()
                    || ui.is_enabled() && ready && ui.input(|i| i.key_pressed(Key::F9));
            }
        });
        if draft {
            ui.colored_label(
                warn(ui),
                "Unsaved edits. Save a checked copy or reload before running.",
            );
        }
        ui.separator();
        let c = &mut self.runner.config;
        ScrollArea::vertical().id_salt("run-setup").show(ui,|ui|{
            ui.add_enabled_ui(!busy,|ui|{
                if path_row(ui,"Executable",&mut c.exe,"groove or groove-rayon",Key::X){browse=Some(Target::Program);}
                if c.exe.contains("rayon"){field(ui,"Rayon workers per process",&mut c.workers,"1",Key::W,60.);}
                if fresh{
                    if path_row(ui,"Input model",&mut c.input,"Choose a saved .inp file",Key::I){browse=Some(Target::Deck);}
                    if path_row(ui,"Coordinates",&mut c.coords,"Optional initial coordinates",Key::C){browse=Some(Target::Coordinates);}
                    if path_row(ui,"Output",&mut c.out,"Folder for numbered replicas",Key::O){browse=Some(Target::Output);}
                }else if let Some(parent)=&c.resume{
                    kicker(ui,"Native restart   /   saved state and stream");
                    ellipsis(ui,display(&parent.dir.join("DATA/restart.rsdat")));
                    ellipsis(ui,format!("Original input    {}",c.input));
                    field(ui,"New segment",&mut c.segment,"Name",Key::G,200.);
                }
                ui.horizontal_wrapped(|ui|{
                    field(ui,"Absolute final step",&mut c.until,"nItr − 1",Key::U,109.);
                    if fresh{ui.checkbox(&mut c.optimized,"NERDSS 1.4");}else{faint(ui,if c.optimized{"Inherited 1.4 profile"}else{"Inherited original profile"});}
                });
                if fresh{
                    ui.separator();
                    ui.horizontal_wrapped(|ui|{
                        field(ui,"Replicas",&mut c.number,"1",Key::R,63.);
                        field(ui,"Concurrent jobs",&mut c.jobs,"1",Key::J,63.);
                        faint(ui,"Each replica uses its own directory.");
                    });
                    ui.horizontal_wrapped(|ui|{
                        kicker(ui,"Seed policy");
                        for (s,key) in [(Strategy::Automatic,Key::A),(Strategy::Index,Key::B),(Strategy::First,Key::S),(Strategy::List,Key::L)]{
                            if ui.selectable_label(c.strategy==s,s.title()).on_hover_text(format!("Alt+{key:?}")).clicked()||hot(ui,key){c.strategy=s;}
                        }
                    });
                    match c.strategy{
                        Strategy::Automatic=>faint(ui,"Preview generates distinct nonzero seeds. Start uses the displayed values."),
                        Strategy::Index=>faint(ui,"Replica 1 uses seed 1, replica 2 uses 2, and so on. Repeating the batch replays the streams."),
                        Strategy::First=>field(ui,"First seed, then increment by one",&mut c.seed,"e.g. 123",Key::S,170.),
                        Strategy::List=>field(ui,"One per replica, comma separated",&mut c.seed,"123, 124",Key::L,280.),
                    }
                    faint(ui,"Seeds 0 and 4357 select the same sequence. Duplicates are rejected.");
                }else{
                    faint(ui,"Resuming reuses the checkpoint. No fresh seed or new coordinates will be passed.");
                }
            });
            if let Some(plan)=&self.runner.ready&&plan.config==*c{
                ui.separator();
                inset(ui).show(ui,|ui|{
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(format!("Ready    •    steps {} to {}    /    Δt {} µs    /    {} local process(es) at once",plan.initial,plan.target,plan.dt,plan.launches.len().min(c.jobs.parse().unwrap_or(1)))).strong().color(accent(ui)));
                    for s in &plan.notes{ui.colored_label(warn(ui),s);}
                    faint(ui,"Equivalent commands inside the staged replica folders. Outputs are created on Start.");
                    ScrollArea::vertical().max_height(176.).id_salt("preview").show_rows(ui,26.,plan.launches.len(),|ui,rows|{
                        for i in rows{
                            let command=plan.command(i);
                            ui.horizontal(|ui|{
                                if ui.small_button("Copy").clicked(){ui.ctx().copy_text(command.clone());}
                                ui.label(format!("#{}  seed {}",plan.launches[i].index,plan.launches[i].initial_seed.map_or_else(||"inherited".to_owned(),|v|v.to_string())));
                                ui.add(egui::Label::new(RichText::new(&command).monospace()).truncate()).on_hover_text(command);
                            });
                        }
                    });
                });
            }
            else{faint(ui,"Preview checks the deck, templates, destination and seed policy. Start runs the solver as a separate process.");}
        });
        if self.runner.dirty() {
            self.runner.reset();
        }
        if new {
            self.configure();
        }
        if let Some(kind) = browse {
            self.choose(ui.ctx(), kind, self.root());
        }
        if prepare {
            self.runner.prepare(ui.ctx());
        }
        if start {
            if self.experiments.running() {
                self.fail("Finish or stop the experiment before starting another local batch.");
                return;
            }
            match self.runner.start(ui.ctx()) {
                Ok(()) => self.note("Started the local batch"),
                Err(e) => self.fail(e),
            }
        }
    }

    fn monitor(&mut self, ui: &mut Ui) {
        let m = &mut self.runner;
        let running = m.running();
        let mut configure = false;
        let mut use_receipt = None;
        let mut open = None;
        let mut export = false;
        let mut select = None;
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("Simulation   /   {}", m.status))
                    .size(22.)
                    .strong()
                    .color(if m.status == "Completed" || running {
                        accent(ui)
                    } else {
                        warn(ui)
                    }),
            );
            if running {
                if ui.add_enabled(!m.stopping, danger("Stop   F10")).clicked() {
                    m.stop();
                }
                ui.spinner();
                ui.label(format!("{:.1} s elapsed", m.elapsed().as_secs_f64()));
            } else {
                configure = ui.button("New experiment").clicked();
                export = ui
                    .add_enabled(!m.finished.is_empty(), Button::new("Export run records"))
                    .clicked()
                    || hot(ui, Key::E);
            }
        });
        if let Some(plan) = &m.ready {
            ellipsis(
                ui,
                format!(
                    "{}   •   {}",
                    filename(Path::new(&m.config.input)),
                    m.config.out
                ),
            );
            ui.separator();
            let selected = m.current;
            if let Some(r) = m.reading.get(selected) {
                let step = r.step.map_or_else(
                    || "Waiting for a sample".into(),
                    |n| format!("Step {n} / {}", plan.target),
                );
                ui.add(
                    ProgressBar::new(r.percent as f32 / 100.)
                        .text(format!("{step}     {}%", r.percent)),
                );
                faint(
                    ui,
                    "Live progress follows saved count samples. The final status comes from the run record.",
                );
            }
            let width = ui.available_width();
            ScrollArea::vertical()
                .id_salt("jobs")
                .max_height(155.)
                .auto_shrink([false, true])
                .show_rows(ui, 32., plan.launches.len(), |ui, rows| {
                    for i in rows {
                        let launch = &plan.launches[i];
                        let r = &m.reading[i];
                        let seed = launch
                            .initial_seed
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "saved".into());
                        let label = format!(
                            "Replica {}     /     seed {}     /     {}     {}     {}",
                            launch.index,
                            seed,
                            r.status,
                            r.elapsed.map_or_else(String::new, |t| format!("{t:.3} s")),
                            if launch.checkpoint.is_some() {
                                "native restart"
                            } else {
                                ""
                            }
                        );
                        if ui
                            .add_sized([width, 30.], Button::selectable(selected == i, label))
                            .clicked()
                        {
                            select = Some(i);
                        }
                    }
                });
            if let Some(r) = m.finished.get(selected) {
                if let Some(s) = r.receipt["error"].as_str() {
                    ui.colored_label(warn(ui), s);
                }
                ui.horizontal_wrapped(|ui| {
                    if r.count_file().is_file() && ui.add(primary("View results")).clicked() {
                        open = Some(r.run.path.clone());
                    }
                    if r.run.path.join("DATA/restart.rsdat").is_file()
                        && ui.button("Continue…").clicked()
                    {
                        use_receipt = Some((r.clone(), true));
                    }
                    if r.receipt["stream"] == "seed" && ui.button("Replay…").clicked() {
                        use_receipt = Some((r.clone(), false));
                    }
                });
            }
            if let Some(s) = m.reading.get(selected) {
                ui.separator();
                kicker(ui, "Combined output and errors");
                ellipsis(
                    ui,
                    display(&plan.launches[selected].directory.join("output.log")),
                );
                inset(ui).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ScrollArea::vertical()
                        .id_salt("run-log")
                        .stick_to_bottom(true)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if s.tail.is_empty() {
                                faint(ui, "The solver has not written any log messages.");
                            } else {
                                ui.monospace(&s.tail);
                            }
                        });
                });
            }
        }
        if let Some(i) = select {
            m.choose_replica(i);
        }
        if export {
            self.record_csv(&self.runner.finished.clone());
        }
        if let Some(path) = open
            && let Some(i) = self
                .project
                .as_ref()
                .and_then(|p| p.records.iter().position(|r| r.run.path == path))
        {
            self.open_results(ui.ctx(), i);
        }
        if let Some((r, cont)) = use_receipt {
            self.use_receipt(r, cont);
        }
        if configure {
            self.new_experiment();
        }
    }
    pub fn new_experiment(&mut self) {
        if self.runner.running() {
            return;
        }
        if self.runner.config.resume.is_some() {
            self.runner.config = run::Config::default();
        }
        self.runner.reset();
        self.runner.config.out = display(&default_output(&self.root(), "runs"));
        self.page = Page::Simulation;
    }
}
pub fn progress_strip(ui: &mut Ui, m: &mut Manager) {
    ui.spinner();
    ui.label(&m.status);
    let (done, total) = (
        m.reading.iter().filter(|r| r.status == "completed").count(),
        m.reading.len(),
    );
    ui.label(format!(
        "{done} / {total} runs   •   {:.1} s",
        m.elapsed().as_secs_f64()
    ));
    if let Some(r) = m.reading.get(m.current) {
        ui.add(
            ProgressBar::new(r.percent as f32 / 100.)
                .desired_width(100.)
                .show_percentage(),
        );
    }
    if ui.add_enabled(!m.stopping, danger("Stop   F10")).clicked() {
        m.stop();
    }
}
