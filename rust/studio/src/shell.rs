use super::*;
use egui::{Color32, Frame, ViewportCommand};

impl Studio {
    fn top(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.x = 6.;
        ui.horizontal(|ui| {
            logo(ui);
            ui.label(
                RichText::new("GROOVE")
                    .size(20.)
                    .color(Color32::WHITE)
                    .strong(),
            );
            if ui.available_width() > 740. {
                ui.label(RichText::new("Studio").size(20.).color(MINT));
            }
            ui.add_space(if ui.available_width() < 770. { 2. } else { 20. });
            for &(page, label, _) in TABS {
                let active = self.page == page;
                let mut b = Button::new(
                    RichText::new(label)
                        .color(if active {
                            MINT
                        } else {
                            Color32::from_rgb(215, 227, 235)
                        })
                        .strong(),
                )
                .min_size(vec2(0., 32.));
                b = b.fill(if active {
                    Color32::from_rgb(32, 74, 86)
                } else {
                    NAVY
                });
                let response = ui.add(b.stroke(egui::Stroke::NONE));
                if response.clicked() {
                    if page == Page::Trajectory {
                        self.open_trajectory(ui.ctx())
                    } else {
                        self.page = page
                    }
                }
                if active {
                    let r = response.rect;
                    ui.painter().line_segment(
                        [r.left_bottom(), r.right_bottom()],
                        egui::Stroke::new(2., MINT),
                    );
                }
            }
            right(ui, |ui| {
                let key = |text: &str| {
                    Button::new(RichText::new(text.to_owned()).color(Color32::WHITE))
                        .fill(Color32::from_rgb(38, 62, 82))
                        .stroke(egui::Stroke::NONE)
                };
                if ui
                    .add(key("Help"))
                    .on_hover_text("Shortcuts and guidance   F1")
                    .clicked()
                {
                    self.prompt = Some(Prompt::Help);
                }
                if ui
                    .add(key(if self.night { "Light" } else { "Dark" }))
                    .clicked()
                {
                    self.night = !self.night;
                    style(ui.ctx(), self.night);
                }
                if ui
                    .add(key("Open…"))
                    .on_hover_text("Open a project, input or model JSON   Ctrl+O")
                    .clicked()
                {
                    self.choose(ui.ctx(), Target::Project, self.root());
                }
            });
        });
    }
    fn bottom(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui
                .button(if self.console { "Hide log" } else { "Console" })
                .clicked()
            {
                self.console = !self.console;
            }
            if self.project.is_some()
                && !matches!(self.page, Page::Trajectory | Page::Experiments)
                && ui
                    .button(if self.sidebar {
                        "Show tree"
                    } else {
                        "Hide tree"
                    })
                    .clicked()
            {
                self.sidebar = !self.sidebar;
            }
            ui.separator();
            if self.runner.running() {
                run_ui::progress_strip(ui, &mut self.runner);
            } else if self.experiments.running() {
                self.experiments.strip(ui);
            } else if let Some(t) = &self.pending {
                ui.spinner();
                ui.label(t.label);
                if ui.button("Cancel").clicked() {
                    self.pending = None;
                    self.note("Read cancelled");
                }
            } else if let Some(t) = &self.exporting {
                ui.spinner();
                ui.label(t.label);
            } else if let Some(t) = &self.joining {
                ui.spinner();
                ui.label(t.label);
            } else if let Some(t) = &self.saving {
                ui.spinner();
                ui.label(t.label);
            } else {
                let text = if self.message.is_empty() {
                    "Ready   •   Native desktop"
                } else {
                    &self.message
                };
                ui.add(
                    egui::Label::new(RichText::new(text).color(if self.error {
                        warn(ui)
                    } else {
                        accent(ui)
                    }))
                    .truncate(),
                )
                .on_hover_text(text);
            }
        });
    }
    fn console_view(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            kicker(ui, "Activity");
            right(ui, |ui| {
                if ui.small_button("Hide").clicked() {
                    self.console = false;
                }
            });
        });
        ScrollArea::vertical()
            .id_salt("console")
            .stick_to_bottom(true)
            .show(ui, |ui| {
                if self.log.is_empty() {
                    faint(ui, "Files, checks and tasks will appear here.");
                }
                for line in &self.log {
                    let color = if line.starts_with("Error") {
                        warn(ui)
                    } else {
                        ink(ui)
                    };
                    ui.label(RichText::new(line).color(color).monospace());
                }
            });
    }
    fn nav(&mut self, ui: &mut Ui) {
        let Some(p) = &self.project else { return };
        let mut model = None;
        let mut result = None;
        let mut data_file = None;
        let mut refresh = false;
        let row = |ui: &mut Ui, label: String, sel: bool, tooltip: String| {
            let b = Button::selectable(sel, label)
                .truncate()
                .min_size(vec2(ui.available_width(), 28.));
            let resp = ui.add(b).on_hover_text(&tooltip);
            resp.context_menu(|ui| {
                if ui.button("Copy full path").clicked() {
                    ui.ctx().copy_text(tooltip);
                    ui.close();
                }
            });
            resp.clicked()
        };
        ui.horizontal(|ui| {
            kicker(ui, "Workspace");
            right(ui, |ui| {
                if ui
                    .small_button("Refresh")
                    .on_hover_text("Reload   F5")
                    .clicked()
                {
                    refresh = true;
                }
            });
        });
        if ui
            .add(
                egui::Button::new(
                    RichText::new(filename(&p.root))
                        .strong()
                        .size(17.)
                        .color(ink(ui)),
                )
                .truncate()
                .frame(false),
            )
            .on_hover_text(display(&p.root))
            .clicked()
        {
            self.page = Page::Project;
        }
        ui.separator();
        ScrollArea::vertical().id_salt("tree").show(ui, |ui| {
            ui.add_space(4.);
            kicker(ui, &format!("Model files    {}", p.models.len()));
            if p.models.is_empty() {
                faint(ui, "No input files");
            }
            for file in &p.models {
                let prefix = if is(file, "mol") { "MOL" } else { "INP" };
                if row(
                    ui,
                    format!("{prefix}   {}", relative(&p.root, file)),
                    self.editor.as_ref().is_some_and(|e| e.path == *file),
                    display(file),
                ) {
                    model = Some(file.clone());
                }
            }
            ui.add_space(10.);
            ui.separator();
            kicker(ui, &format!("Runs    {}", p.records.len()));
            if p.records.is_empty() {
                faint(ui, "No runs yet");
            }
            ScrollArea::vertical()
                .id_salt("run-list")
                .max_height((ui.ctx().content_rect().height() * 0.50).max(130.))
                .show_rows(ui, 28., p.records.len(), |ui, rows| {
                    for i in rows {
                        let r = &p.records[i];
                        if row(
                            ui,
                            format!("{}   ·   {}", r.label(), r.state),
                            i == self.selected
                                && matches!(
                                    self.page,
                                    Page::Results | Page::Analysis | Page::Export
                                ),
                            display(&r.run.path),
                        ) {
                            result = Some(i);
                        }
                    }
                });
            if !p.tables.is_empty() {
                ui.separator();
                kicker(ui, "Files");
                for f in &p.tables {
                    if row(ui, relative(&p.root, f), false, display(f)) {
                        data_file = Some(f.clone());
                    }
                }
            }
        });
        if let Some(file) = data_file {
            self.open_table(ui.ctx(), file);
        }
        if let Some(path) = model {
            self.request(ui.ctx(), Intent::Document(path));
        }
        if let Some(i) = result {
            self.open_results(ui.ctx(), i);
        }
        if refresh {
            self.refresh(ui.ctx());
        }
    }
    fn welcome(&mut self, ui: &mut Ui) {
        ui.add_space((ui.available_height() * 0.115).clamp(12., 92.));
        ui.horizontal(|ui| {
            let w = ui.available_width().min(785.);
            ui.add_space(((ui.available_width() - w) / 2.).max(0.));
            ui.vertical(|ui| {
                ui.set_width(w - 25.);
                ui.label(
                    RichText::new("GROOVE    /    NATIVE STUDIO")
                        .size(12.)
                        .strong()
                        .extra_letter_spacing(1.4)
                        .color(accent(ui)),
                );
                ui.label(
                    RichText::new("Open your research workspace")
                        .size(32.)
                        .strong()
                        .color(ink(ui)),
                );
                ui.add_space(6.);
                ui.label(
                    RichText::new(
                        "Start from a model, a project folder or saved simulation results.",
                    )
                    .size(17.)
                    .color(muted(ui)),
                );
                ui.add_space(16.);
                ui.horizontal(|ui| {
                    let field = ui.add(
                        TextEdit::singleline(&mut self.path)
                            .hint_text("Path to an .inp file or project folder")
                            .desired_width(ui.available_width() - 222.)
                            .margin(10),
                    );
                    if ui.button("Browse…").clicked() {
                        self.choose(ui.ctx(), Target::Project, self.root());
                    }
                    if ui.add(primary("Open project")).clicked()
                        || ui.is_enabled()
                            && field.lost_focus()
                            && ui.input(|i| i.key_pressed(Key::Enter))
                    {
                        if self.path.is_empty() {
                            self.choose(ui.ctx(), Target::Project, self.root());
                        } else {
                            self.request(ui.ctx(), Intent::Open(PathBuf::from(&self.path)));
                        }
                    }
                });
                ui.horizontal(|ui| {
                    if ui.button("New directory…").clicked() {
                        self.choose(
                            ui.ctx(),
                            Target::New,
                            default_output(&self.root(), "project"),
                        );
                    }
                    if let Some(example) = example_path()
                        && ui.button("Open example model").clicked()
                    {
                        self.request(ui.ctx(), Intent::Open(example));
                    }
                    if ui.button("Keyboard shortcuts").clicked() {
                        self.prompt = Some(Prompt::Help);
                    }
                });
                ui.add_space(22.);
                ui.separator();
                ui.add_space(12.);
                kicker(ui, "First simulation");
                ui.add_space(6.);
                ui.horizontal_wrapped(|ui| {
                    let ready = self.pending.is_none() && self.transfer.is_none();
                    let copy = ui
                        .add_enabled(ready, primary("Create example copy…"))
                        .on_hover_text("Ctrl+I   ·   Choose a new folder for a five-frame run");
                    if ready && (copy.clicked() || shortcut(ui, Key::I)) {
                        match snapshot::Dialog::example() {
                            Ok(dialog) => self.transfer = Some(dialog),
                            Err(error) => self.fail(error),
                        }
                    }
                    ui.label("Try a small model in your own folder, with coordinates included.");
                });
                ui.add_space(4.);
                faint(
                    ui,
                    "Check input  F4     ·     Simulation  Alt+3     ·     Preview  F8     ·     Run  F9",
                );
                ui.add_space(15.);
                ui.separator();
                ui.add_space(10.);
                for (name, details) in [
                    (
                        "Model inputs",
                        "Browse .inp decks and .mol templates. Save changes as a checked copy.",
                    ),
                    (
                        "Run history",
                        "Open a project with numbered experiments or native continuations.",
                    ),
                    (
                        "Saved results",
                        "Choose a DATA directory to explore counts without rerunning a simulation.",
                    ),
                ] {
                    ui.horizontal(|ui| {
                        ui.allocate_ui(vec2(135., 22.), |ui| {
                            ui.set_width(135.);
                            ui.label(RichText::new(name).strong().color(ink(ui)));
                        });
                        ui.colored_label(muted(ui), details);
                    });
                }
                ui.add_space(24.);
                faint(
                    ui,
                    "Existing projects keep their directory layout. No conversion is required.",
                );
            });
        });
    }
    fn project_view(&mut self, ui: &mut Ui) {
        let Some(p) = &self.project else {
            self.welcome(ui);
            return;
        };
        let mut file = None;
        let mut run = None;
        let mut open = false;
        let mut save = false;
        ScrollArea::vertical()
            .id_salt("project-info")
            .show(ui, |ui| {
                kicker(ui, "Project overview");
                heading(ui, &filename(&p.root), "");
                ellipsis(ui, display(&p.root));
                ui.horizontal_wrapped(|ui| {
                    open = ui.add(primary("Open file or folder…")).clicked();
                    save = ui.button("Save project settings…").clicked();
                    if ui.button("Copy path").clicked() {
                        ui.ctx().copy_text(display(&p.root));
                    }
                });
                for message in &p.notes {
                    ui.colored_label(warn(ui), message);
                }
                ui.add_space(8.);
                ui.separator();
                ui.add_space(4.);
                ui.label(
                    RichText::new("Model files")
                        .size(19.)
                        .strong()
                        .color(ink(ui)),
                );
                faint(
                    ui,
                    "Inputs stay in place. Run snapshots are listed under their own experiments.",
                );
                if p.models.is_empty() {
                    faint(
                        ui,
                        "No .inp or .mol files found. Open a model or add files and refresh.",
                    );
                }
                for path in &p.models {
                    ui.horizontal(|ui| {
                        ui.allocate_ui(vec2(106., 30.), |ui| {
                            kicker(
                                ui,
                                if is(path, "inp") {
                                    "Input deck"
                                } else {
                                    "Template"
                                },
                            )
                        });
                        if ui
                            .add(Button::new(relative(&p.root, path)).truncate())
                            .on_hover_text(display(path))
                            .clicked()
                        {
                            file = Some(path.clone());
                        }
                    });
                }
                ui.add_space(14.);
                ui.separator();
                ui.add_space(4.);
                ui.label(
                    RichText::new("Run history")
                        .size(19.)
                        .strong()
                        .color(ink(ui)),
                );
                if p.records.is_empty() {
                    faint(ui, "No simulations recorded in this project.");
                }
                ScrollArea::vertical()
                    .id_salt("history")
                    .max_height(300.)
                    .show_rows(ui, 32., p.records.len(), |ui, rows| {
                        for i in rows {
                            let r = &p.records[i];
                            ui.horizontal(|ui| {
                                if ui.button(r.label()).clicked() {
                                    run = Some(i);
                                }
                                ui.label(RichText::new(&r.state).strong());
                                if let Some(seed) = r.seed() {
                                    ui.label(format!("Seed {seed}"));
                                }
                                if let Some(name) = r.arg("-f") {
                                    ui.label(name);
                                }
                                faint(ui, format!("{} data files", r.data.len()));
                            });
                        }
                    });
            });
        if let Some(path) = file {
            self.request(ui.ctx(), Intent::Document(path));
        }
        if let Some(i) = run {
            self.open_results(ui.ctx(), i);
        }
        if open {
            self.choose(ui.ctx(), Target::Project, self.root());
        }
        if save {
            self.prompt = Some(Prompt::Metadata);
        }
    }
    fn dialogs(&mut self, ctx: &egui::Context) {
        if let Some(d) = &mut self.pick {
            if let Some(accept) = d.show(ctx) {
                let (kind, p) = (d.kind, PathBuf::from(&d.text));
                self.pick = None;
                if accept {
                    self.picked(ctx, kind, p);
                }
            }
            return;
        }
        if self.transfer.is_some() {
            self.snapshot_dialog(ctx);
            return;
        }
        let Some(prompt) = &self.prompt else { return };
        let mut result = None;
        let modal=egui::Modal::new(egui::Id::unique("prompt")).show(ctx,|ui|{
            ui.set_width(505.);
            let ok=match prompt{
                Prompt::StopClose=>{heading(ui,"A simulation is still running","Cancel returns to the workspace with every task active. Stop and close waits for each child and keeps the logs and cancelled records.");"Stop and close"}
                Prompt::Discard(_)=>{heading(ui,"Discard unsaved edits?","Return to the editor to save a copy before continuing.");"Discard changes"}
                Prompt::Replace=>{heading(ui,"Replace the open file?","The current version will be saved beside it as a numbered .bak file. This action also checks for external edits.");"Back up and replace"}
                Prompt::Metadata=>{heading(ui,"Save project settings?","Write .groove-studio.json with the current model and profile. An existing settings file will be backed up. Files outside the project cannot be linked.");"Save settings"}
                Prompt::Help=>{
                    heading(ui,"Keyboard shortcuts","GROOVE Studio   /   Native desktop");
                    for (key,action) in [("Ctrl+O  /  Ctrl+N","Open project or model  /  new directory"),("Ctrl+I","Create a working example on the welcome page"),("Alt+1 through Alt+8","Project, Model, Simulation, Results, Analysis, Export, 3D, Experiments"),("3D   /   Space, Left, Right","Play or pause, previous, next"),("3D   /   Alt+O   Alt+E","Open trajectory, export frame"),("F8 / F9 / F10","Preview, start or stop"),("Alt+K  /  Alt+Y","Continue a run or replay its initial seed"),("Alt+M","Join saved segments in Results"),("Ctrl+E","Edit the first visible field"),("Ctrl+S  /  Alt+J","Save a checked copy  /  portable snapshot"),("Alt+G  /  Alt+E","Template geometry  /  open template or site"),("Ctrl+Z  /  Ctrl+Y","Undo  /  redo"),("Alt+T  /  Alt+P","Source  /  parameters"),("F4  /  F5","Check input  /  refresh"),("F6  /  F7","Next column  /  export"),("F1  /  Esc","Help  /  cancel or close")]{
                        ui.horizontal(|ui|{ui.allocate_ui(vec2(150.,22.),|ui|{ui.monospace(key);});ui.label(action);});
                    }
                    "Done"
                }
            };
            ui.add_space(8.);
            ui.horizontal(|ui|{
                if ui.add(if matches!(prompt,Prompt::Discard(_)|Prompt::Replace|Prompt::StopClose){danger(ok)}else{primary(ok)}).clicked(){result=Some(true);}
                if !matches!(prompt,Prompt::Help)&&ui.button("Cancel").clicked(){result=Some(false);}
            });
        });
        if modal.should_close() {
            result = Some(false);
        }
        if let Some(accept) = result {
            let p = self.prompt.take();
            if !accept {
                return;
            }
            match p {
                Some(Prompt::StopClose) => {
                    if self.experiments.running() {
                        self.close_after_run = true;
                        self.experiments.stop();
                    } else if self.runner.running() {
                        self.close_after_run = true;
                        self.runner.stop();
                    } else {
                        self.request(ctx, Intent::Close);
                    }
                }
                Some(Prompt::Discard(action)) => self.perform(ctx, action),
                Some(Prompt::Replace) => {
                    if let Some(doc) = &self.editor {
                        self.saving = Some(doc.save(ctx, None));
                    }
                }
                Some(Prompt::Metadata) => {
                    if let Some(p) = &self.project {
                        match p.remember(
                            self.editor.as_ref().map(|e| e.path.as_path()),
                            (!self.runner.config.coords.is_empty())
                                .then_some(Path::new(&self.runner.config.coords)),
                            self.editor.as_ref().is_some_and(|e| e.profile),
                        ) {
                            Ok(path) => self.note(format!("Saved {}", display(&path))),
                            Err(e) => self.fail(e),
                        }
                    }
                }
                _ => {}
            }
        }
    }
    fn keys(&mut self, ui: &Ui) {
        let ctx = ui.ctx();
        if ctx.input(|i| i.viewport().close_requested()) && !self.closing {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.pick = None;
            self.request(ctx, Intent::Close);
            return;
        }
        if self.pick.is_some()
            || self.prompt.is_some()
            || self.saving.is_some()
            || self.transfer.is_some()
        {
            return;
        }
        // The menu handles Escape during its own UI pass, after these shell shortcuts.
        if egui::Popup::is_any_open(ctx) {
            return;
        }
        if let Some(path) = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_owned()))
        {
            self.request(ctx, Intent::Open(path));
        }
        if ui.input(|i| i.key_pressed(Key::F10)) {
            if self.runner.running() {
                self.runner.stop();
            }
            self.experiments.stop();
        }
        if self.page == Page::Results && hot(ui, Key::M) {
            self.join_history(ctx);
        }
        if self.page == Page::Simulation || self.page == Page::Results {
            if hot(ui, Key::N) {
                self.new_experiment();
            }
            let restart = hot(ui, Key::K);
            if (restart || hot(ui, Key::Y)) && !self.runner.running() {
                let receipt = if self.page == Page::Simulation {
                    self.runner.finished.get(self.runner.current)
                } else {
                    self.project
                        .as_ref()
                        .and_then(|p| p.records.get(self.selected))
                };
                if let Some(r) = receipt {
                    self.use_receipt(r.clone(), restart);
                }
            }
        }
        if shortcut(ui, Key::O) {
            self.choose(ctx, Target::Project, self.root());
        }
        if shortcut(ui, Key::N) {
            self.choose(ctx, Target::New, default_output(&self.root(), "project"));
        }
        for &(page, _, k) in TABS {
            if hot(ui, k) {
                if page == Page::Trajectory {
                    self.open_trajectory(ui.ctx())
                } else {
                    self.page = page
                }
            }
        }
        if hot(ui, Key::D) {
            self.night = !self.night;
            style(ui.ctx(), self.night);
        }
        if ui.input(|i| i.key_pressed(Key::F1)) {
            self.prompt = Some(Prompt::Help);
        }
        if self.page == Page::Trajectory {
            if ui.input(|i| i.key_pressed(Key::F5)) {
                self.viewer.reload(ctx);
            }
            if ui.input(|i| i.key_pressed(Key::F7)) {
                self.viewer.save(ctx);
            }
            if ui.input(|i| i.key_pressed(Key::Escape)) && self.viewer.cancel() {
                return;
            }
        } else if self.page != Page::Experiments {
            if ui.input(|i| i.key_pressed(Key::F5)) && self.project.is_some() {
                self.refresh(ctx);
            }
            if ui.input(|i| i.key_pressed(Key::F6))
                && let Some(s) = &mut self.table
            {
                s.next();
            }
            if ui.input(|i| i.key_pressed(Key::F7)) {
                self.export(ctx);
            }
        }
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            if self.editor.as_mut().is_some_and(Draft::escape) {
                return;
            }
            if self.pending.take().is_some() {
                self.note("Read cancelled");
                return;
            }
            self.request(ctx, Intent::Close);
        }
    }
}

fn example_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let file = exe.parent()?.parent()?.join("examples/replay/model.inp");
    file.is_file().then_some(file)
}

impl eframe::App for Studio {
    fn raw_input_hook(&mut self, _: &egui::Context, raw: &mut egui::RawInput) {
        // X11 can report both a key binding and its printable character. Keep the
        // binding, but do not append its echo to the previously focused field.
        let mut echo = None;
        raw.events.retain(|event| {
            match event {
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    echo = (modifiers.alt
                        && !modifiers.command
                        && !modifiers.ctrl
                        && !modifiers.shift)
                        .then_some(*key);
                }
                egui::Event::Text(s) => {
                    if let Some(key) = echo.take()
                        && s.len() == 1
                        && s.eq_ignore_ascii_case(key.name())
                    {
                        return false;
                    }
                }
                _ => {}
            }
            true
        });
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll(&ctx);
        if self.display_check.is_none() {
            self.keys(ui);
        }
        let frame = Frame::new().inner_margin(egui::Margin::symmetric(15, 10));
        egui::Panel::top("top")
            .frame(frame.fill(NAVY))
            .show(ui, |ui| self.top(ui));
        egui::Panel::bottom("status")
            .frame(frame.fill(paper(ui)))
            .show(ui, |ui| self.bottom(ui));
        if self.console {
            egui::Panel::bottom("console")
                .resizable(true)
                .default_size(125.)
                .size_range(75.0..=240.0)
                .frame(frame.fill(ui.visuals().panel_fill).stroke(line(ui)))
                .show(ui, |ui| self.console_view(ui));
        }
        if self.project.is_some()
            && !self.sidebar
            && !matches!(self.page, Page::Trajectory | Page::Experiments)
        {
            egui::Panel::left("nav")
                .resizable(true)
                .default_size(239.)
                .size_range(155.0..=400.0)
                .frame(Frame::new().inner_margin(15).fill(paper(ui)))
                .show(ui, |ui| self.nav(ui));
        }
        egui::CentralPanel::default()
            .frame(Frame::new().fill(ui.visuals().panel_fill).inner_margin(21))
            .show(ui, |ui| {
                // egui blocks mouse input behind its modal. Block page shortcuts too.
                let active = self.saving.is_none()
                    && self.pick.is_none()
                    && self.prompt.is_none()
                    && self.transfer.is_none();
                ui.add_enabled_ui(active, |ui| match self.page {
                    Page::Project => self.project_view(ui),
                    Page::Model => self.model(ui),
                    Page::Simulation => self.simulation(ui),
                    Page::Results => self.results(ui),
                    Page::Analysis => self.analysis(ui),
                    Page::Export => self.export_page(ui),
                    Page::Trajectory => self.trajectory_page(ui),
                    Page::Experiments => self.experiment_view(ui),
                });
            });
        self.dialogs(&ctx);
        if let Some(check) = &mut self.display_check {
            check.update(
                &ctx,
                self.editor.as_ref(),
                self.error.then_some(self.message.as_str()),
            );
        }
    }
}
