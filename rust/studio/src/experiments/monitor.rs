use super::*;

impl Workspace {
    pub(super) fn progress(&self) -> String {
        let n = self
            .tasks
            .iter()
            .filter(|t| t.status() == "completed")
            .count();
        let total = self
            .plan
            .as_ref()
            .map_or(0, |p| p.conditions().iter().map(|g| g.seeds.len()).sum());
        format!("{n} / {total} completed")
    }
    pub fn strip(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(format!("Experiments    {}", self.progress()));
            if self.stopping {
                ui.label("Stopping children…");
            } else if ui.add(danger("Stop   F10")).clicked() {
                self.stop()
            }
        });
    }

    pub(super) fn execute(&mut self, ctx: &Context, action: Action) {
        if self.busy() {
            return;
        }
        let mut opts = Execution::new(action, PathBuf::from(&self.paths.solver));
        let plan = self.plan.clone().unwrap();
        let path = PathBuf::from(&self.paths.folder);
        if !matches!(action, Action::Run | Action::Resume) {
            let Some(task) = self.tasks.get(self.selected) else {
                return;
            };
            opts.task = Some(task.id.clone());
            opts.reviewed =
                action == Action::Retry && task.status() == "interrupted" && self.reviewed;
        }
        let step = match action {
            Action::Continue => Some(self.endpoint.as_str()),
            Action::Run if !self.initial.trim().is_empty() => Some(self.initial.as_str()),
            _ => None,
        };
        if let Some(step) = step {
            let Ok(n) = step.trim().parse() else {
                self.error = "Choose a non-negative absolute stop step.".into();
                return;
            };
            opts.until = Some(n);
        }
        // A live experiment owns the worker until its terminal event. Leave
        // Preview before the next key press so Save cannot replace the worker.
        self.page = Screen::Tasks;
        self.running = true;
        self.log.clear();
        self.report = None;
        self.start(Task::start(ctx, "Running experiment", move |stop| {
            if action == Action::Run {
                plan.preview(Some(&path))?;
            }
            let result = plan.execute(&path, &opts, stop);
            let tasks = match plan.status(&path) {
                Ok(tasks) => tasks,
                Err(e) => return Err(result.err().unwrap_or(e)),
            };
            Ok(Event::Finished(path, tasks, result.err()))
        }));
    }

    fn history(&mut self, ui: &mut Ui, ctx: &Context) {
        let Some(t) = self.tasks.get(self.selected) else {
            return;
        };
        let mut action = None;
        let mut log = None;
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!("{}    /    Seed {}", t.id, t.seed));
            ui.separator();
            match t.status() {
                "failed" | "cancelled" | "interrupted" => {
                    let lost = t.status() == "interrupted";
                    if lost {
                        ui.checkbox(
                            &mut self.reviewed,
                            "I checked the job and solver. Both have stopped.",
                        );
                    }
                    if ui
                        .add_enabled(!lost || self.reviewed, primary("Retry selected"))
                        .clicked()
                    {
                        action = Some(Action::Retry)
                    }
                    faint(ui, "Same inputs and seed. Keeps the old attempt.");
                }
                "partial" => {
                    design::edit(ui, "Absolute step", &mut self.endpoint, "Step", Key::H, 85.);
                    if ui.add(primary("Continue checkpoint")).clicked() {
                        action = Some(Action::Continue)
                    }
                }
                "completed" => {
                    if ui.button("Replay from start").clicked() {
                        action = Some(Action::Replay)
                    }
                    faint(
                        ui,
                        "An exact replay is separate from the independent sample.",
                    );
                }
                "pending" => faint(
                    ui,
                    "Resume pending to start this and the other unclaimed tasks.",
                ),
                _ => faint(ui, "Wait for a terminal record, then refresh."),
            }
        });
        for a in t.history.iter().rev() {
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!(
                    "#{}    {}   ·   {}   ·   step {}",
                    a.number, a.action, a.state, a.until
                ));
                if ui.small_button("Read log").clicked() {
                    log = Some(a.directory.clone())
                }
                if ui.small_button("Attempt info").clicked() {
                    self.log = a.details()
                }
                faint(ui, display(&a.directory));
            });
            if let Some(err) = &a.error {
                ui.colored_label(warn(ui), err);
            }
        }
        if let Some(action) = action {
            self.execute(ctx, action)
        } else if let Some(dir) = log {
            let path = self.root.as_ref().unwrap().join(dir).join("output.log");
            self.start(Task::start(ctx, "Reading log", move |_| {
                let content = run::tail(&path);
                if content.is_empty() {
                    return Err(format!(
                        "No log text at {}. Check the attempt info for a launch error.",
                        display(&path)
                    ));
                }
                Ok(Event::Log(content))
            }));
        }
        if !self.log.is_empty() {
            ScrollArea::both()
                .max_height(165.)
                .id_salt("attempt-log")
                .show(ui, |ui| {
                    ui.monospace(&self.log);
                });
        }
    }

    pub(super) fn tasks_page(&mut self, ui: &mut Ui, ctx: &Context, allow_start: bool) {
        let root = self
            .root
            .clone()
            .unwrap_or_else(|| PathBuf::from(&self.paths.folder));
        let plan = self.plan.clone().unwrap();
        ui.horizontal_wrapped(|ui| {
            ui.strong(self.progress());
            ui.separator();
            if ui
                .add_enabled(!self.busy(), Button::new("Refresh   F5"))
                .clicked()
                || (!self.busy() && pressed(ui, Key::F5))
            {
                let p = plan.clone();
                let dir = root.clone();
                self.start(Task::start(ctx, "Refreshing records", move |_| {
                    p.status(&dir).map(Event::Status)
                }));
            }
            let pending = self.tasks.iter().any(|t| t.status() == "pending");
            if allow_start
                && !self.busy()
                && pending
                && (ui.add(primary("Resume pending   Alt+R")).clicked() || hot(ui, Key::R))
            {
                self.execute(ctx, Action::Resume);
            }
            if !self.busy() {
                let complete = self.tasks.iter().all(|t| t.status() == "completed");
                if !complete {
                    ui.checkbox(&mut self.partial, "Allow descriptive preview");
                }
                if ui
                    .add_enabled(complete || self.partial, primary("Compare   Alt+K"))
                    .clicked()
                    || ((complete || self.partial) && hot(ui, Key::K))
                {
                    let partial = self.partial;
                    let p = plan.clone();
                    let dir = root.clone();
                    self.start(Task::start(ctx, "Comparing groups", move |_| {
                        Ok(Event::Compared(Arc::new(p.compare(
                            &dir,
                            &Selection::All,
                            partial,
                        )?)))
                    }));
                }
            }
        });
        ellipsis(ui, display(&root));
        ui.add_space(4.);
        inset(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ScrollArea::both()
                .id_salt("study-tasks")
                .max_height(304.)
                .show(ui, |ui| {
                    egui::Grid::new("task-rows")
                        .striped(true)
                        .min_row_height(24.)
                        .spacing(vec2(28., 4.))
                        .show(ui, |ui| {
                            for title in [
                                "Task",
                                "Condition",
                                "Replica",
                                "Seed",
                                "State",
                                "Attempts",
                                "Last action",
                            ] {
                                kicker(ui, title);
                            }
                            ui.end_row();
                            for (i, t) in self.tasks.iter().enumerate() {
                                if ui
                                    .selectable_label(
                                        i == self.selected,
                                        RichText::new(&t.id).monospace(),
                                    )
                                    .clicked()
                                {
                                    self.selected = i;
                                    self.log.clear();
                                    self.reviewed = false;
                                }
                                ui.label(&plan.conditions()[t.group].name);
                                ui.label(t.replica.to_string());
                                ui.monospace(t.seed.to_string());
                                let c = match t.status() {
                                    "completed" => accent(ui),
                                    "interrupted" | "failed" | "cancelled" => warn(ui),
                                    _ => ink(ui),
                                };
                                ui.colored_label(c, t.status());
                                ui.label(t.history.len().to_string());
                                if let Some(a) = t.history.last() {
                                    ui.label(format!("{} · {}", a.action, a.state));
                                } else {
                                    ui.label("—");
                                }
                                ui.end_row();
                            }
                        });
                });
        });
        ui.add_space(6.);
        if !self.running {
            self.path(
                ui,
                Location::Solver,
                "Serial program",
                "Installed groove executable",
                Key::X,
            );
            ui.separator();
            ui.add_enabled_ui(allow_start && !self.busy(), |ui| self.history(ui, ctx));
        }
    }
}
