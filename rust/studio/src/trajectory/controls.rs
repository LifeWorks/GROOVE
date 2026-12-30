//! Shared playback and pointer controls. The strip uses physical time,
//! while the seek slider counts recorded frames, including gaps.
use super::*;
use egui::{Align2, FontId, Pos2, Rect, Sense, Stroke};
use egui_plot::{Line, Plot, Points, VLine};

impl Session {
    fn jump(&mut self, ctx: &Context, to: usize) {
        self.playing = false;
        self.seek(ctx, to);
    }
    pub fn controls(&mut self, ui: &mut Ui, compact: bool) {
        let ctx = ui.ctx().clone();
        let n = self.study.items.len();
        let current = self.pending.as_ref().map_or(self.at, |v| v.0);
        let mut target = None;
        let keys =
            ui.is_enabled() && !ctx.egui_wants_keyboard_input() && !egui::Popup::is_any_open(&ctx);
        let key = |k| keys && ctx.input(|i| i.key_pressed(k));
        ui.horizontal(|ui| {
            if ui
                .add_enabled(n > 1, primary(if self.playing { "Pause" } else { "Play" }))
                .on_hover_text("Space")
                .clicked()
                || n > 1 && key(Key::Space)
            {
                self.play(&ctx)
            }
            if ui
                .button("‹")
                .on_hover_text("Previous frame   Left arrow")
                .clicked()
                || key(Key::ArrowLeft)
            {
                target = Some(current.saturating_sub(1));
            }
            if ui
                .button("›")
                .on_hover_text("Next frame   Right arrow")
                .clicked()
                || key(Key::ArrowRight)
            {
                target = Some((current + 1).min(n - 1));
            }
            if key(Key::Home) {
                target = Some(0)
            }
            if key(Key::End) {
                target = Some(n - 1)
            }
            let mut value = self.scrub.unwrap_or(current) + 1;
            let space = ui.available_width();
            ui.spacing_mut().slider_width = (space - if compact { 203. } else { 282. }).max(72.);
            let slider = ui.add_enabled(
                n > 1,
                egui::Slider::new(&mut value, 1..=n)
                    .show_value(false)
                    .integer(),
            );
            if slider.changed() {
                self.playing = false;
                self.scrub = Some(value - 1);
            }
            if !slider.dragged()
                && let Some(at) = self.scrub.take()
            {
                target = Some(at)
            }
            ui.monospace(format!("{value}/{n}"));
            if !compact {
                ui.checkbox(&mut self.repeat, "Loop");
            }
            ui.add(
                egui::DragValue::new(&mut self.fps)
                    .range(0.25..=30.)
                    .speed(0.2)
                    .suffix(" fps"),
            )
            .on_hover_text(
                "Target playback speed. Simulation time and saved samples stay unchanged.",
            );
        });
        if let Some(to) = target {
            self.jump(&ctx, to)
        }
    }

    pub fn strip(&mut self, ui: &mut Ui, height: f32) {
        let Some(us) = self.study.items[self.at].us else {
            return;
        };
        if self.series.is_empty() {
            return;
        }
        let t = &self.study.counts;
        let before = self.column;
        ui.horizontal(|ui| {
            kicker(ui, "Copy number");
            egui::ComboBox::from_id_salt("movie-count")
                .width((ui.available_width() * 0.3).clamp(84., 240.))
                .selected_text(&t.fields[before])
                .show_ui(ui, |ui| {
                    for (i, v) in t.fields.iter().enumerate() {
                        ui.selectable_value(&mut self.column, i, v);
                    }
                });
            let pos = t.times.partition_point(|s| *s * 1e6 < us);
            let sample = if pos == 0 {
                0
            } else if pos >= t.times.len() || us <= (t.times[pos - 1] + t.times[pos]) * 0.5e6 {
                pos - 1
            } else {
                pos
            };
            let stamp = t.times[sample] * 1e6;
            ui.colored_label(
                accent(ui),
                format!(
                    "{} at {} µs",
                    t.columns[self.column][sample],
                    time_string(stamp)
                ),
            )
            .on_hover_text(
                "Nearest recorded count. A sparse count series can have a different timestamp.",
            );
            if ui.available_width() > 170. {
                faint(
                    ui,
                    if self.series.len() < t.times.len() {
                        "Display sampled   ·   Click to seek"
                    } else {
                        "Click the plot to seek"
                    },
                );
            }
        });
        if before != self.column {
            self.trace()
        }
        let x = self.series.as_slice();
        let stroke = accent(ui);
        let cursor = if ui.visuals().dark_mode {
            Color32::GOLD
        } else {
            Color32::from_rgb(196, 82, 25)
        };
        let response = Plot::new(("frame-count", &self.study.root, self.column))
            .height(height.max(56.))
            .allow_drag(false)
            .allow_scroll(false)
            .allow_zoom(false)
            .allow_boxed_zoom(false)
            .include_y(0.)
            .include_x(self.study.items[0].us.unwrap_or(0.))
            .include_x(self.study.items.last().and_then(|s| s.us).unwrap_or(us))
            .x_axis_label("Time (µs)")
            .y_axis_min_width(32.)
            .show(ui, |p| {
                let label = &self.study.counts.fields[self.column];
                if x.len() > 1 {
                    p.line(
                        Line::new(label, x)
                            .allow_band(false)
                            .width(2.)
                            .color(stroke),
                    )
                }
                if x.len() < 145 {
                    p.points(Points::new(label, x).radius(3.4).color(stroke))
                }
                p.vline(VLine::new("Frame", us).width(2.).color(cursor));
                p.pointer_coordinate().map(|pt| pt.x)
            });
        if response.response.clicked()
            && let Some(value) = response.inner
        {
            self.jump(ui.ctx(), self.study.nearest(value))
        }
    }
    pub fn fit_visible(&mut self) {
        let mut cam = self.scene.camera.clone();
        cam.fit_where(&self.obs.frame, |i| self.scene.visible(&self.obs, i));
        self.scene.camera = cam;
    }
    pub fn viewport(&mut self, ui: &mut Ui, size: egui::Vec2) {
        let (rect, r) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let cursor = r.hover_pos();
        let min = rect.width().min(rect.height()).max(1.);
        self.scene.camera.gestures(ui, &r);
        if r.double_clicked() {
            self.fit_visible()
        }
        let scale = ui
            .ctx()
            .pixels_per_point()
            .clamp(1., 2.)
            .min(2304. / size.x.max(size.y));
        let pixels = [
            (size.x * scale).round() as usize,
            (size.y * scale).round() as usize,
        ];
        self.draw(ui.ctx(), pixels);
        let painter = ui.painter_at(rect);
        let empty = Color32::from_rgb(16, 31, 48);
        painter.rect_filled(rect, 4., empty);
        let Some(s) = &self.screen else {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Preparing frame…",
                FontId::proportional(15.),
                Color32::WHITE,
            );
            return;
        };
        painter.image(
            s.texture.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, egui::pos2(1., 1.)),
            Color32::WHITE,
        );
        let [w, h] = s.image.size;
        let hit = |pos: Pos2| {
            let uv = (pos - rect.min) / size;
            s.image
                .pick((uv.x * w as f32) as usize, (uv.y * h as f32) as usize)
        };
        if self.ready()
            && r.clicked()
            && let Some(pos) = r.interact_pointer_pos()
        {
            self.scene.selected = hit(pos);
            if self.scene.selected.is_some() {
                self.tab = Tab::Inspect;
                self.playing = false;
            }
            ui.ctx().request_repaint();
        }
        let fg = if s.request.scene.light {
            NAVY
        } else {
            Color32::from_rgb(224, 242, 248)
        };
        let top = rect.min + vec2(16., 14.);
        let stamp = &self.study.items[self.at];
        let label = stamp.us.map_or_else(
            || "Iteration only".into(),
            |us| format!("{} µs", time_string(us)),
        );
        painter.text(top, Align2::LEFT_TOP, &label, FontId::proportional(21.), fg);
        painter.text(
            top + vec2(0., 27.),
            Align2::LEFT_TOP,
            format!("Step {}   /   Part {}", stamp.step, stamp.part + 1),
            FontId::monospace(12.),
            fg,
        );
        let info = if let Some(next) = self.scrub {
            format!("Seek to step {}", self.study.items[next].step)
        } else if self.pending.is_some() {
            "Reading…".into()
        } else {
            format!(
                "{} visible   ·   {}",
                s.image.count,
                self.obs
                    .details
                    .bond_label(s.request.scene.bonds, s.image.links)
            )
        };
        painter.text(
            rect.right_top() + vec2(-15., 15.),
            Align2::RIGHT_TOP,
            info,
            FontId::proportional(13.),
            fg,
        );
        let camera = &s.request.scene.camera;
        let (len, frac) = camera.bar();
        let base = rect.right_bottom() - vec2(19., 20.);
        let start = base - vec2(frac as f32 * min, 0.);
        painter.line_segment([start, base], Stroke::new(2., fg));
        for p in [start, base] {
            painter.line_segment([p - vec2(0., 4.), p + vec2(0., 4.)], Stroke::new(2., fg));
        }
        painter.text(
            start.lerp(base, 0.5) - vec2(0., 6.),
            Align2::CENTER_BOTTOM,
            format!("{} nm", time_string(len)),
            FontId::monospace(12.),
            fg,
        );
        let origin = rect.left_bottom() + vec2(48., -45.);
        let basis = camera.project(w, h).basis;
        for (i, (letter, rgb)) in [
            ("X", [243, 109, 83]),
            ("Y", [31, 191, 143]),
            ("Z", [103, 155, 245]),
        ]
        .into_iter()
        .enumerate()
        {
            let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
            let dir = vec2(basis[0][i] as f32, basis[1][i] as f32);
            painter.line_segment([origin, origin + dir * 25.], Stroke::new(2., c));
            painter.text(
                origin + dir * 35.,
                Align2::CENTER_CENTER,
                letter,
                FontId::monospace(12.),
                fg,
            );
        }
        if self.ready()
            && let Some(pos) = cursor
            && let Some(i) = hit(pos)
        {
            let m = &self.obs.frame.molecules[i];
            let [x, y, z] = m.center;
            r.on_hover_text_at_pointer(format!(
                "{}  ·  Row {}\n{x:.4}, {y:.4}, {z:.4} nm\nClick for details",
                m.name,
                i + 1
            ));
        }
    }
}

impl Camera {
    /// Reuse one physical camera and pointer convention in both 3D workspaces.
    pub(crate) fn gestures(&mut self, ui: &Ui, r: &egui::Response) {
        let cursor = r.hover_pos();
        let rect = r.rect;
        let min = rect.width().min(rect.height()).max(1.);
        if r.dragged() {
            let movement = r.drag_delta();
            if r.dragged_by(egui::PointerButton::Secondary) || ui.input(|i| i.modifiers.shift) {
                self.pan[0] += (movement.x / min) as f64;
                self.pan[1] += (movement.y / min) as f64;
            } else {
                self.az -= movement.x as f64 * 0.009;
                self.el = (self.el + movement.y as f64 * 0.009)
                    .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
            }
        }
        if let Some(pos) = cursor {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0. {
                let delta = (pos - rect.center()) / min;
                self.zoom(
                    (0.0035 * scroll as f64).exp(),
                    [delta.x as f64, delta.y as f64],
                );
            }
        }
    }
}
