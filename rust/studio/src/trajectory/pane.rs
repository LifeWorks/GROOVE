use super::*;
use egui::ScrollArea;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::FRAC_PI_2;

impl Viewer {
    pub fn configure(&mut self, ctx: &Context, path: PathBuf) {
        if !self.busy() {
            self.folder.clear();
            self.open(
                ctx,
                Request {
                    path,
                    history: true,
                    ..Default::default()
                },
            );
        }
    }
    pub fn model(&mut self, ctx: &Context, p: PathBuf) {
        self.request.model = Some(p);
        self.reload(ctx)
    }
    pub fn show(&mut self, ui: &mut Ui) -> Option<Target> {
        let mut next = None;
        let mut reload = false;
        let mut save = false;
        let busy = self.busy();
        let compact = ui.available_width() < 920.;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Trajectory")
                    .size(21.)
                    .strong()
                    .color(ink(ui)),
            );
            ui.add_space(3.);
            if ui
                .add_enabled(!busy, primary("Open…"))
                .on_hover_text(HELP)
                .clicked()
                || hot(ui, Key::O) && !busy
            {
                next = Some(Target::Movie);
            }
            if !self.request.path.as_os_str().is_empty() {
                let mut selected = self
                    .session
                    .as_ref()
                    .map(|s| s.study.format)
                    .or(self.request.source);
                ui.add_enabled_ui(!busy, |ui| {
                    for f in [Format::Pdb, Format::Xyz] {
                        if ui
                            .selectable_value(&mut selected, Some(f), name(f))
                            .changed()
                        {
                            self.request.source = selected;
                            if let Some(s) = &self.session {
                                self.request.path = s.study.root.clone();
                            }
                            reload = true;
                        }
                    }
                    if ui
                        .checkbox(
                            &mut self.request.history,
                            if compact {
                                "History"
                            } else {
                                "Follow restarts"
                            },
                        )
                        .on_hover_text("Join only verified parent checkpoints in this replica.")
                        .changed()
                    {
                        reload = true
                    }
                    if ui
                        .button("Model…")
                        .on_hover_text("Select the .inp for a raw trajectory")
                        .clicked()
                    {
                        next = Some(Target::FrameModel);
                    }
                    if self.request.model.is_some()
                        && ui
                            .button("Auto")
                            .on_hover_text("Use the run's input")
                            .clicked()
                    {
                        self.request.model = None;
                        reload = true
                    }
                    if ui
                        .button("Refresh")
                        .on_hover_text("Rebuild the frame index   F5")
                        .clicked()
                    {
                        reload = true;
                    }
                });
            }
            if let Some(s) = &mut self.session {
                right(ui, |ui| {
                    if ui
                        .button("Export…")
                        .on_hover_text("Frame, data and view settings   Alt+E")
                        .clicked()
                        || hot(ui, Key::E)
                    {
                        s.tab = Tab::Save;
                        s.playing = false;
                    }
                });
            }
        });
        if reload {
            self.reload(ui.ctx())
        }
        if !self.error.is_empty() {
            let mut dismiss = false;
            ui.horizontal_wrapped(|ui| {
                dismiss = ui.small_button("Dismiss").clicked();
                ui.colored_label(warn(ui), format!("Check input   ·   {}", self.error));
            });
            if dismiss {
                self.error.clear()
            }
        }
        if let Some(t) = &self.loading {
            ui.add_space(24.);
            let cancel = ui
                .horizontal(|ui| {
                    ui.spinner();
                    ui.label(t.label);
                    ui.button("Cancel").clicked()
                })
                .inner;
            if cancel {
                self.cancel();
            }
            ellipsis(ui, display(&self.request.path));
            return next;
        }
        let Some(s) = &mut self.session else {
            ui.add_space(25.);
            heading(
                ui,
                "Inspect a recorded simulation",
                "Choose a run folder, a numbered PDB snapshot or trajectory.xyz.",
            );
            ui.separator();
            for (a, b) in [
                (
                    "From Results",
                    "Choose a run in the project tree and press Alt+7.",
                ),
                (
                    "From a folder",
                    "Use Open… above. Keep saved outputs, the input file and its templates together.",
                ),
                (
                    "Time and positions",
                    "The viewer reads stored iterations. A matching model supplies the clock and XYZ site order.",
                ),
                (
                    "Binding information",
                    "Numbered PDB files store group membership. Exact-step complex records or a matching checkpoint supply site pairs.",
                ),
            ] {
                ui.add_space(8.);
                ui.strong(a);
                faint(ui, b);
            }
            return next;
        };
        let study = &s.study;
        let stamp = &study.items[s.at];
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "{}   /   {} frame{}",
                    name(study.format),
                    study.items.len(),
                    plural(study.items.len())
                ))
                .color(accent(ui))
                .strong(),
            );
            ui.separator();
            faint(ui, format!("Part {} of {}", stamp.part + 1, study.parts()));
            ui.separator();
            ellipsis(ui, display(&s.obs.file));
        });
        for note in &study.notes {
            ui.colored_label(warn(ui), note);
        }
        if !s.obs.details.warning.is_empty() {
            ui.colored_label(warn(ui), &s.obs.details.warning);
        }
        let h = ui.available_height().max(270.);
        let sidebar = (ui.available_width() * 0.256).clamp(245., 336.);
        let width = (ui.available_width() - sidebar - 14.).max(310.);
        let compact = width < 580.;
        let linked = !s.series.is_empty();
        let chart = if linked {
            (h * 0.19).clamp(64., 148.)
        } else {
            0.
        };
        let view_height = (h - 54. - if linked { chart + 45. } else { 0. }).max(145.);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                vec2(width, h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_max_width(width);
                    s.viewport(ui, vec2(width, view_height));
                    s.controls(ui, compact);
                    if linked {
                        s.strip(ui, chart)
                    }
                },
            );
            ui.allocate_ui_with_layout(
                vec2(sidebar, h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_max_width(sidebar);
                    ui.horizontal(|ui| {
                        for (tab, text) in [
                            (Tab::Display, "Display"),
                            (Tab::Inspect, "Inspect"),
                            (Tab::Save, "Export"),
                        ] {
                            if ui.selectable_value(&mut s.tab, tab, text).clicked()
                                && s.tab == Tab::Save
                            {
                                s.playing = false;
                            }
                        }
                    });
                    ui.separator();
                    ScrollArea::vertical()
                        .id_salt(("frame-controls", s.tab as u8))
                        .max_height((h - 46.).max(190.))
                        .auto_shrink([false, false])
                        .show(ui, |ui| match s.tab {
                            Tab::Display => s.options(ui, compact),
                            Tab::Inspect => s.inspector(ui),
                            Tab::Save => {
                                ui.add_enabled_ui(!busy, |ui| {
                                    if s.export_panel(ui, &mut self.folder, &mut save) {
                                        next = Some(Target::FrameOut)
                                    }
                                });
                                if busy {
                                    ui.spinner();
                                    ui.label("Writing image and data…");
                                }
                                if let Some(saved) = &self.saved {
                                    ui.strong("Last export");
                                    ui.colored_label(accent(ui), &saved.message);
                                }
                            }
                        });
                },
            );
        });
        if save {
            self.save(ui.ctx())
        }
        next
    }
}
impl Session {
    fn options(&mut self, ui: &mut Ui, compact: bool) {
        kicker(ui, "Camera");
        ui.horizontal(|ui| {
            if ui
                .button("Fit visible")
                .on_hover_text("Center only visible particles. Double-click the scene to fit.")
                .clicked()
            {
                self.fit_visible();
            }
            if ui.button("Cell").clicked() {
                self.scene.camera.fit_cell(self.obs.frame.cell);
                self.scene.cell = true;
            }
            if ui.button("Reset").clicked() {
                self.scene.camera = Default::default();
                self.fit_visible();
            }
        });
        ui.horizontal(|ui| {
            for (label, az, el) in [("XY", 0., FRAC_PI_2), ("XZ", 0., 0.), ("YZ", FRAC_PI_2, 0.)] {
                if ui.button(label).clicked() {
                    self.scene.camera.az = az;
                    self.scene.camera.el = el;
                }
            }
            for (s, factor) in [("−", 1. / 1.3), ("+", 1.3)] {
                if ui.button(s).clicked() {
                    self.scene.camera.zoom(factor, [0.; 2])
                }
            }
        });
        faint(
            ui,
            "Drag to orbit · Wheel to zoom\nShift + drag to pan · Click to inspect",
        );
        ui.separator();
        kicker(ui, "Scene");
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.scene.cell, "Cell");
            ui.checkbox(&mut self.scene.sites, "Sites");
            ui.checkbox(&mut self.scene.bonds, "Bonds");
        });
        ui.checkbox(&mut self.scene.light, "Light background");
        let cell = self.obs.frame.cell;
        let [x, y, z] = cell.lengths.map(time_string);
        if let Some(r) = cell.sphere_nm {
            faint(ui, format!("Sphere radius   {} nm", time_string(r)))
        } else {
            faint(ui, format!("{x} × {y} × {z} nm"))
        }
        if let Some(r) = cell.compartment_nm {
            faint(ui, format!("Compartment radius   {} nm", time_string(r)))
        }
        ui.separator();
        kicker(ui, "Filter");
        let d = &self.obs.details;
        let states = d.states.iter().flatten().collect::<BTreeSet<_>>();
        let before = self.scene.filter.clone();
        egui::ComboBox::from_id_salt("frame-filter")
            .selected_text(self.scene.filter.label())
            .width(ui.available_width() - 5.)
            .show_ui(ui, |ui| {
                for f in [
                    Filter::All,
                    Filter::Single,
                    Filter::Cluster,
                    Filter::Unknown,
                ] {
                    ui.selectable_value(&mut self.scene.filter, f.clone(), f.label());
                }
                for s in &states {
                    ui.selectable_value(&mut self.scene.filter, Filter::State((*s).clone()), *s);
                }
            });
        if self.scene.filter != before {
            self.scene.selected = None
        }
        faint(ui, &d.evidence);
        if states.is_empty() {
            faint(ui, "No site states recorded for this frame.")
        }
        if self.scene.filter != Filter::All
            && !self
                .obs
                .frame
                .molecules
                .iter()
                .enumerate()
                .any(|(i, _)| self.scene.visible(&self.obs, i))
        {
            ui.colored_label(warn(ui), "No match in this frame. Try All molecules.");
        }
        ui.separator();
        kicker(ui, "Molecule types");
        let mut solo = None;
        for (species, style) in &mut self.scene.styles {
            ui.push_id(species, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut style.visible, "");
                    ui.color_edit_button_srgb(&mut style.rgb);
                    ui.add_sized(
                        [ui.available_width() - 51., 21.],
                        egui::Label::new(species).truncate(),
                    )
                    .on_hover_text(species);
                    if ui.small_button("Only").clicked() {
                        solo = Some(species.clone())
                    }
                });
                ui.spacing_mut().slider_width = (ui.available_width() - 80.).max(88.);
                ui.add(egui::Slider::new(&mut style.scale, 0.35..=3.).suffix("×"));
            });
        }
        if let Some(name) = solo {
            self.scene.selected = None;
            for (key, style) in &mut self.scene.styles {
                style.visible = *key == name;
            }
        }
        if ui.small_button("Show all").clicked() {
            for v in self.scene.styles.values_mut() {
                v.visible = true;
            }
            self.scene.filter = Filter::All;
        }
        faint(ui, "Sizes are display symbols. Coordinates stay in nm.");
        if compact && self.study.items.len() > 1 {
            ui.checkbox(&mut self.repeat, "Loop playback");
        }
    }

    fn inspector(&mut self, ui: &mut Ui) {
        let frame = &self.obs.frame;
        let d = &self.obs.details;
        let count = frame.molecules.len();
        if count == 0 {
            ui.label("No molecules recorded in this frame.");
            return;
        }
        kicker(ui, "Molecule");
        ui.horizontal(|ui| {
            let mut n = self.scene.selected.unwrap_or(0) + 1;
            let changed = ui
                .add(egui::DragValue::new(&mut n).range(1..=count).prefix("Row "))
                .changed();
            if ui.button("Select").clicked() || changed {
                self.scene.selected = Some(n - 1);
                self.playing = false;
            }
            if self.scene.selected.is_some() && ui.small_button("Clear").clicked() {
                self.scene.selected = None;
            }
        });
        let Some(i) = self.scene.selected else {
            faint(
                ui,
                "Click a molecule or enter a row number. Selection is local to this frame.",
            );
            return;
        };
        let m = &frame.molecules[i];
        let coord = |p: [f64; 3]| p.map(time_string).join(", ");
        ui.strong(format!("{}    /    {} of {count}", m.name, i + 1));
        if !self.scene.visible(&self.obs, i) {
            ui.colored_label(warn(ui), "Hidden by the display filter.");
        }
        if let Some(id) = d.ids[i] {
            ui.label(format!("Recorded ID    {id}"));
        } else {
            faint(ui, "Row number applies to this frame only.")
        }
        ui.label(format!("Center in nm\n{}", coord(m.center)));
        if let Some(g) = d.groups[i] {
            ui.separator();
            kicker(ui, "Complex");
            let mut comp = BTreeMap::new();
            for (other, group) in frame.molecules.iter().zip(&d.groups) {
                if *group == Some(g) {
                    *comp.entry(other.name.as_str()).or_insert(0) += 1
                }
            }
            ui.label(format!(
                "Group {}    /    {}",
                g + 1,
                comp.into_iter()
                    .map(|(nm, n)| format!("{nm} × {n}"))
                    .collect::<Vec<_>>()
                    .join("  ·  ")
            ));
            ui.checkbox(&mut self.scene.highlight, "Highlight group");
            ui.horizontal(|ui| {
                if ui.button("Fit group").clicked() {
                    self.scene
                        .camera
                        .fit_where(frame, |j| d.groups[j] == Some(g));
                }
                if ui.button("Show cell").clicked() {
                    self.scene.camera.fit_cell(frame.cell);
                }
            });
        } else {
            faint(ui, "Complex membership unknown.")
        }
        if !d.states[i].is_empty() {
            ui.label(format!("States    {}", d.states[i].join(", ")));
        }
        if !m.sites.is_empty() {
            ui.separator();
            kicker(ui, "Sites   /   nm");
            for (label, p) in &m.sites {
                ui.label(format!("{label}    {}", coord(*p)));
            }
        }
        ui.separator();
        kicker(ui, "Recorded bonds");
        let mut found = false;
        for link in &d.links {
            let (a, b) = if link.a[0] == i {
                (link.a, link.b)
            } else if link.b[0] == i {
                (link.b, link.a)
            } else {
                continue;
            };
            found = true;
            let other = &frame.molecules[b[0]];
            let dest = format!(
                "{} binds {}.{}   (row {})",
                m.sites[a[1]].0,
                other.name,
                other.sites[b[1]].0,
                b[0] + 1
            );
            if ui.link(dest).on_hover_text(&link.label).clicked() {
                self.scene.selected = Some(b[0]);
            }
        }
        if !found {
            faint(ui, "No explicit site pairs for this row.")
        }
        faint(ui, &d.evidence);
    }
    fn export_panel(&mut self, ui: &mut Ui, folder: &mut String, save: &mut bool) -> bool {
        kicker(ui, "Image");
        ui.horizontal(|ui| {
            for w in [1400, 2400, 3200] {
                ui.selectable_value(&mut self.pixels, w, format!("{w} px"));
            }
        });
        faint(
            ui,
            "The PNG uses the current camera, symbols and display filters.",
        );
        ui.separator();
        kicker(ui, "Coordinate rows");
        let picked = self.scene.selected;
        let group = picked.is_some_and(|i| self.obs.details.groups[i].is_some());
        ui.horizontal_wrapped(|ui| {
            for scope in [Rows::Visible, Rows::Picked, Rows::Group, Rows::All] {
                let enabled = match scope {
                    Rows::Picked => picked.is_some(),
                    Rows::Group => group,
                    _ => true,
                };
                ui.add_enabled_ui(enabled, |ui| {
                    ui.selectable_value(&mut self.scope, scope, scope.label());
                });
            }
        });
        let valid = match self.scope {
            Rows::Picked => picked.is_some(),
            Rows::Group => group,
            _ => true,
        };
        if !valid {
            ui.colored_label(warn(ui), "Select a matching row or change scope.");
        }
        faint(
            ui,
            "CSV includes centers and sites in nm. All and Complex include hidden members.",
        );
        ui.separator();
        kicker(ui, "New folder");
        ui.add(egui::TextEdit::singleline(folder).desired_width(f32::INFINITY));
        let browse = ui.button("Choose…").clicked();
        ui.add_space(6.);
        if ui
            .add_enabled(valid && self.ready(), primary("Export frame   F7"))
            .clicked()
        {
            *save = true;
        }
        faint(ui, "frame.png\ncoordinates.csv\nview.json");
        browse
    }
}
