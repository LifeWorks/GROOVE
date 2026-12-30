//! One draft at a time. The parser and all durable writes are in the core.
use crate::{
    project::{display, filename, is},
    task::{Result, Task},
    theme::*,
};
use eframe::egui::{self, Button, Key, RichText, ScrollArea, TextEdit, Ui, vec2};
use nerdss_rs::editor::{self, Check, Inventory};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Fields,
    Text,
    Changes,
    Geometry,
}
pub enum EditAction {
    Template(String),
    Snapshot(String),
    Check,
    Copy,
    Replace,
    Reload,
    Simulate,
}
pub struct Draft {
    pub path: PathBuf,
    original: String,
    text: String,
    inventory: Result<Inventory>,
    mode: Mode,
    geometry: Option<crate::geometry::Inspector>,
    section: String,
    undo: Vec<String>,
    redo: Vec<String>,
    field: Option<(usize, String, bool)>,
    jump: Option<usize>,
    pub checked: Option<Result<Check>>,
    pub checking: Option<Task<Check>>,
    pub profile: bool,
    error: Option<String>,
}
impl Draft {
    pub fn read(path: &Path, opt: bool) -> Result<Self> {
        let text = fs::read_to_string(path).map_err(|e| format!("{} ({e})", path.display()))?;
        let inventory = Inventory::parse(&text, is(path, "mol"));
        Ok(Self {
            path: path.to_owned(),
            original: text.clone(),
            geometry: None,
            text,
            mode: if inventory.is_ok() {
                Mode::Fields
            } else {
                Mode::Text
            },
            inventory,
            section: String::new(),
            undo: vec![],
            redo: vec![],
            field: None,
            jump: None,
            checked: None,
            checking: None,
            profile: opt,
            error: None,
        })
    }
    pub fn dirty(&self) -> bool {
        self.original != self.text || self.field.is_some()
    }
    pub fn mol(&self) -> bool {
        is(&self.path, "mol")
    }
    pub fn open_geometry(&mut self) {
        self.geometry = None;
        self.mode = Mode::Geometry;
    }
    pub fn geometry_frame(&self) -> Option<Result<String>> {
        self.geometry.as_ref()?.frame()
    }
    pub fn geometry_label(&self) -> Option<String> {
        if self.mode == Mode::Geometry {
            self.geometry.as_ref().map(|g| g.label())
        } else {
            None
        }
    }
    fn invalidate(&mut self) {
        self.geometry = None;
        self.checked = None;
        self.checking = None;
        self.error = None;
    }
    fn refresh(&mut self) {
        self.invalidate();
        self.inventory = Inventory::parse(&self.text, self.mol());
        self.field = None;
    }
    fn checkpoint(&mut self, prior: String) {
        if self.undo.len() >= 80 {
            self.undo.remove(0);
        }
        self.undo.push(prior);
        self.redo.clear();
        self.refresh();
    }
    fn undo(&mut self, redo: bool) {
        self.field = None;
        let (before, after) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(text) = before.pop() {
            after.push(std::mem::replace(&mut self.text, text));
            self.refresh();
        }
    }
    fn edit(&mut self, line: usize, value: &str) {
        match editor::replace_value(&self.text, self.mol(), line, value) {
            Ok(text) => {
                let prior = std::mem::replace(&mut self.text, text);
                self.field = None;
                if self.text != prior {
                    self.checkpoint(prior);
                }
            }
            Err(e) => self.error = Some(e),
        }
    }
    fn commit_field(&mut self) -> bool {
        if let Some((line, value, _)) = self.field.clone() {
            self.edit(line, &value);
        }
        self.field.is_none()
    }
    pub fn save(
        &self,
        ctx: &egui::Context,
        target: Option<PathBuf>,
    ) -> Task<(Draft, Option<PathBuf>)> {
        let (path, base, text, opt) = (
            self.path.clone(),
            self.original.clone(),
            self.text.clone(),
            self.profile,
        );
        Task::start(ctx, "Saving checked input", move |_| {
            let backup = editor::save_draft(&path, target.as_deref(), &base, &text, opt)?;
            Ok((
                Draft::read(target.as_deref().unwrap_or(&path), opt)?,
                backup,
            ))
        })
    }
    pub fn check(&mut self, ctx: &egui::Context) {
        if !self.commit_field() {
            return;
        }
        let (path, text, opt) = (self.path.clone(), self.text.clone(), self.profile);
        self.checked = None;
        self.checking = Some(Task::start(ctx, "Input validation", move |_| {
            editor::check_draft(&path, &text, opt)
        }));
    }
    pub fn poll(&mut self) -> Option<Result<String>> {
        let result = self.checking.as_ref()?.poll()?;
        self.checking = None;
        let note = result
            .as_ref()
            .map(|_| format!("Input checked • {}", filename(&self.path)))
            .map_err(Clone::clone);
        self.checked = Some(result);
        Some(note)
    }
    fn line(&self, message: &str) -> Option<usize> {
        if let Some(raw) = message
            .split_once("line ")
            .and_then(|p| p.1.split(|c: char| !c.is_ascii_digit()).next())
            .and_then(|s| s.parse().ok())
        {
            return Some(raw);
        }
        let inv = self.inventory.as_ref().ok()?;
        if message.contains("iteration count and intervals must be positive") {
            let mut zero = inv.fields.iter().filter(|f| {
                matches!(
                    f.name.to_ascii_lowercase().as_str(),
                    "nitr" | "timewrite" | "trajwrite" | "restartwrite"
                ) && f.value.parse::<u64>() == Ok(0)
            });
            let line = zero.next()?.line;
            return zero.next().is_none().then_some(line);
        }
        let mut hits = inv.fields.iter().filter(|f| {
            message.ends_with(&format!(" {}", f.value))
                || message.to_lowercase().contains(&f.name.to_lowercase()) && f.name.len() >= 4
        });
        let line = hits.next()?.line;
        hits.next().is_none().then_some(line)
    }
    fn report(&mut self, ui: &mut Ui) {
        if self.checking.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Checking the current draft and resolving files…");
            });
        }
        if let Some(message) = &self.error {
            ui.colored_label(warn(ui), message);
        }
        if let Some(report) = &self.checked {
            let mut jump = None;
            let color = if report.is_ok() {
                soft(ui)
            } else if ui.visuals().dark_mode {
                egui::Color32::from_rgb(70, 46, 35)
            } else {
                egui::Color32::from_rgb(255, 241, 233)
            };
            inset(ui).fill(color).show(ui,|ui|{
                ui.set_width(ui.available_width());
                match report {
                    Ok(r)=>{
                        ui.horizontal_wrapped(|ui|{
                            ui.label(RichText::new("Input check passed").strong().color(accent(ui)));
                            ui.separator();
                            if let (Some(last),Some(dt))=(r.last_step,r.step_us){
                                ui.label(format!("{} molecule type(s)   •   {} reaction(s)   •   step {last}   •   Δt {dt} µs",r.types,r.reactions));
                            }else{ui.label("Molecule template");}
                        });
                        ScrollArea::vertical().id_salt("warnings").max_height(70.).show(ui,|ui|{
                            for s in &r.notes {ui.colored_label(warn(ui),s);}
                            faint(ui,"Validation checks input support. Confirm scientific behavior with a run.");
                        });
                    },
                    Err(message)=>{
                        ui.colored_label(warn(ui),format!("Check failed   •   {message}"));
                        if let Some(line)=self.line(message)&&ui.button(format!("Review line {line}")).clicked(){jump=Some(line)}
                    }
                }
            });
            if let Some(line) = jump {
                self.mode = Mode::Text;
                self.jump = Some(line);
            }
        }
    }

    pub fn show(&mut self, ui: &mut Ui) -> Option<EditAction> {
        let mut action = None;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(filename(&self.path))
                    .size(21.)
                    .strong()
                    .color(ink(ui)),
            );
            if self.dirty() {
                ui.colored_label(warn(ui), "Unsaved changes");
            }
            right(ui, |ui| {
                if ui.add(primary("Check input   F4")).clicked()
                    || ui.is_enabled() && ui.input(|i| i.key_pressed(Key::F4))
                {
                    action = Some(EditAction::Check);
                }
                if ui.button("Save copy…").clicked() || shortcut(ui, Key::S) {
                    action = Some(EditAction::Copy);
                }
                ui.menu_button("File", |ui| {
                    if ui.button("Reload from disk").clicked() {
                        action = Some(EditAction::Reload);
                        ui.close();
                    }
                    if ui.button("Replace original…").clicked() {
                        action = Some(EditAction::Replace);
                        ui.close();
                    }
                });
            });
        });
        ellipsis(ui, display(&self.path));
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            for (mode, label) in [
                (Mode::Fields, "Parameters"),
                (Mode::Text, "Source"),
                (Mode::Changes, "Changes"),
            ] {
                if ui.selectable_label(self.mode == mode, label).clicked() && self.commit_field() {
                    self.mode = mode;
                }
            }
            ui.separator();
            if ui
                .add_enabled(!self.undo.is_empty(), Button::new("Undo"))
                .clicked()
                || shortcut(ui, Key::Z) && self.mode != Mode::Text
            {
                self.undo(false)
            }
            if ui
                .add_enabled(!self.redo.is_empty(), Button::new("Redo"))
                .clicked()
                || shortcut(ui, Key::Y) && self.mode != Mode::Text
            {
                self.undo(true)
            }
            if !self.mol() {
                if ui.checkbox(&mut self.profile, "NERDSS 1.4").changed() {
                    self.invalidate();
                }
                if ui
                    .add_enabled(!self.dirty(), Button::new("Configure run"))
                    .on_disabled_hover_text("Save your draft first")
                    .clicked()
                {
                    action = Some(EditAction::Simulate);
                }
            }
            if (ui
                .selectable_label(self.mode == Mode::Geometry, "Geometry")
                .on_hover_text("View a template in 3D   Alt+G")
                .clicked()
                || hot(ui, Key::G))
                && self.commit_field()
            {
                self.open_geometry();
            }
            if !self.mol()
                && (ui
                    .button("Snapshot…")
                    .on_hover_text("Save a portable model with templates   Alt+J")
                    .clicked()
                    || hot(ui, Key::J))
                && self.commit_field()
            {
                action = Some(EditAction::Snapshot(self.text.clone()));
            }
        });
        self.report(ui);
        if hot(ui, Key::T) {
            self.mode = Mode::Text;
        }
        if hot(ui, Key::P) {
            self.mode = Mode::Fields;
        }
        match self.mode {
            Mode::Geometry => {
                if self.geometry.is_none() {
                    self.geometry = Some(crate::geometry::Inspector::load(
                        ui.ctx(),
                        self.path.clone(),
                        self.text.clone(),
                        self.profile,
                        self.mol(),
                    ));
                }
                if let Some(next) = self.geometry.as_mut().and_then(|g| g.show(ui)) {
                    match next {
                        crate::geometry::Action::Edit(name) => {
                            if let Ok(inventory) = &self.inventory
                                && let Some(site) = inventory
                                    .fields
                                    .iter()
                                    .find(|f| f.section == "sites" && f.name == name)
                            {
                                self.section = "sites".into();
                                self.mode = Mode::Fields;
                                self.field = Some((site.line, site.value.clone(), true));
                            }
                        }
                        crate::geometry::Action::Template(file) => {
                            action = Some(EditAction::Template(file))
                        }
                    }
                }
            }
            Mode::Fields => self.fields(ui),
            Mode::Text => self.source(ui),
            Mode::Changes => self.diff(ui),
        }
        if action.is_some() && !self.commit_field() {
            return None;
        }
        action
    }

    fn fields(&mut self, ui: &mut Ui) {
        let Ok(inventory) = &self.inventory else {
            ui.colored_label(warn(ui), self.inventory.as_ref().unwrap_err());
            ui.label("Use Source to edit complex input directly.");
            return;
        };
        let mut sections = Vec::new();
        for f in &inventory.fields {
            if !sections.contains(&&f.section) {
                sections.push(&f.section);
            }
        }
        ui.horizontal_wrapped(|ui| {
            kicker(ui, "Section");
            if ui
                .selectable_label(self.section.is_empty(), "All")
                .clicked()
            {
                self.section.clear()
            }
            for s in sections {
                if ui.selectable_label(&self.section == s, s).clicked() {
                    self.section = s.clone()
                }
            }
        });
        let first = inventory
            .fields
            .iter()
            .find(|f| self.section.is_empty() || f.section == self.section);
        if shortcut(ui, Key::E)
            && let Some(f) = first
        {
            self.field = Some((f.line, f.value.clone(), true));
        }
        let mut selected = None;
        let mut commit = false;
        let mut cancel = false;
        let field = &mut self.field;
        inset(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                kicker(ui, "Line");
                ui.add_space(24.);
                ui.allocate_ui(vec2(205., 18.), |ui| {
                    ui.set_width(205.);
                    kicker(ui, "Parameter / site");
                });
                kicker(ui, "Value   ·   click to edit");
            });
        });
        ScrollArea::vertical()
            .id_salt("field-table")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut last = ("", None);
                for f in &inventory.fields {
                    if !self.section.is_empty() && f.section != self.section {
                        continue;
                    }
                    let key = (f.section.as_str(), f.reaction.as_deref());
                    if key != last {
                        ui.add_space(4.);
                        ui.label(
                            RichText::new(match &f.reaction {
                                Some(s) => format!("{}    /    {s}", f.section),
                                None => f.section.to_owned(),
                            })
                            .color(accent(ui))
                            .strong(),
                        );
                        last = key;
                    }
                    ui.push_id(f.line, |ui| {
                        ui.horizontal(|ui| {
                            ui.add_sized(
                                [48., 25.],
                                egui::Label::new(
                                    RichText::new(format!("{:>3}", f.line))
                                        .monospace()
                                        .color(muted(ui)),
                                ),
                            );
                            if ui
                                .add_sized(
                                    [205., 25.],
                                    Button::new(&f.name).frame(false).truncate(),
                                )
                                .on_hover_text("Show in source")
                                .clicked()
                            {
                                self.jump = Some(f.line);
                                self.mode = Mode::Text;
                            }
                            if let Some((line, value, focus)) = field
                                && *line == f.line
                            {
                                let edit = ui.add(
                                    TextEdit::singleline(value)
                                        .font(egui::TextStyle::Monospace)
                                        .desired_width((ui.available_width() - 135.).max(60.))
                                        .margin(6),
                                );
                                if *focus {
                                    edit.request_focus();
                                    *focus = false;
                                }
                                commit |= ui.add(primary("Apply")).clicked()
                                    || ui.is_enabled()
                                        && edit.lost_focus()
                                        && ui.input(|i| i.key_pressed(Key::Enter));
                                cancel |= ui.button("Cancel").clicked();
                            } else {
                                let response = ui.add_sized(
                                    [ui.available_width(), 25.],
                                    Button::new(RichText::new(&f.value).monospace()).truncate(),
                                );
                                if f.value.len() > 35 {
                                    response.clone().on_hover_text(&f.value);
                                }
                                if response.clicked() {
                                    selected = Some((f.line, f.value.clone(), true));
                                }
                                response.context_menu(|ui| {
                                    if ui.button("Copy value").clicked() {
                                        ui.ctx().copy_text(f.value.clone());
                                        ui.close();
                                    }
                                    if ui.button("Show in source").clicked() {
                                        self.jump = Some(f.line);
                                        self.mode = Mode::Text;
                                        ui.close();
                                    }
                                });
                            }
                        });
                    });
                }
            });
        if cancel {
            self.field = None;
            self.error = None;
        }
        if commit {
            self.commit_field();
        }
        if selected.is_some() && self.commit_field() {
            self.field = selected;
        }
    }
    pub fn escape(&mut self) -> bool {
        self.field.take().is_some()
    }
    fn source(&mut self, ui: &mut Ui) {
        let current = self.text.clone();
        let jump = self.jump.take();
        ScrollArea::both().id_salt("raw").show(ui, |ui| {
            let mut out = TextEdit::multiline(&mut self.text)
                .code_editor()
                .desired_width(ui.available_width())
                .desired_rows(28)
                .id_salt(&self.path)
                .show(ui);
            if let Some(line) = jump {
                use egui::text::{CCursor, CCursorRange};
                let pos = self
                    .text
                    .split_inclusive('\n')
                    .take(line.saturating_sub(1))
                    .map(|s| s.chars().count())
                    .sum::<usize>();
                let end = pos
                    + self
                        .text
                        .lines()
                        .nth(line.saturating_sub(1))
                        .unwrap_or("")
                        .chars()
                        .count();
                out.state.cursor.set_char_range(Some(CCursorRange::two(
                    CCursor::new(pos),
                    CCursor::new(end),
                )));
                out.state.store(ui.ctx(), out.response.id);
                out.response.request_focus();
                let r = out
                    .galley
                    .pos_from_cursor(CCursor::new(pos))
                    .translate(out.galley_pos.to_vec2());
                ui.scroll_to_rect(r, Some(egui::Align::Center));
            }
        });
        if current != self.text {
            self.checkpoint(current);
        }
    }
    fn diff(&self, ui: &mut Ui) {
        faint(
            ui,
            "Changed lines by position. Save copy leaves the original intact.",
        );
        if self.original == self.text {
            ui.label("No edits yet.");
        }
        let a = self.original.split('\n').collect::<Vec<_>>();
        let b = self.text.split('\n').collect::<Vec<_>>();
        ScrollArea::both().show(ui, |ui| {
            for i in 0..a.len().max(b.len()) {
                if a.get(i) != b.get(i) {
                    if let Some(s) = a.get(i) {
                        ui.colored_label(
                            warn(ui),
                            RichText::new(format!("− {:4}   {s}", i + 1)).monospace(),
                        );
                    }
                    if let Some(s) = b.get(i) {
                        ui.colored_label(
                            accent(ui),
                            RichText::new(format!("+ {:4}   {s}", i + 1)).monospace(),
                        );
                    }
                }
            }
        });
    }
}
