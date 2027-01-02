use super::*;
use crate::{plot::Trace, table::format_value};
use egui_plot::{Line, LineStyle, Plot, Points, VLine};

fn stat(x: Option<f64>) -> String {
    x.map_or_else(|| "—".into(), |v| format_value(v, 5))
}

impl Workspace {
    pub(super) fn comparison(&mut self, ui: &mut Ui, ctx: &Context) {
        let Some(review) = self.columns_bar(ui, ctx) else {
            return;
        };
        let report = &review.reports[self.columns.current];
        let rows = report.rows.len();
        let n = report.groups.len();
        if !report.complete {
            ui.colored_label(warn(ui),"Incomplete experiment · Only observed values are summarized. No contrasts, slope or final export.");
            for g in &report.groups {
                for (id, why) in &g.excluded {
                    faint(ui, format!("{}     {id}   {why}", g.name));
                }
            }
        }
        if rows == 0 {
            ui.label(
                "No completed samples to display. Return to Tasks to inspect the run history.",
            );
            return;
        }
        ui.horizontal_wrapped(|ui| {
            let role = if report.column == review.primary {
                "Planned"
            } else {
                "Post hoc"
            };
            ui.strong(format!("{}   /   {role} means", report.column));
            ui.separator();
            for (i, g) in report.groups.iter().enumerate() {
                let color = Trace::new(i).on_screen(ui.visuals().dark_mode);
                let text = RichText::new(format!("{}  n={}", g.name, g.observations.len()))
                    .color(color)
                    .strong();
                ui.checkbox(&mut self.visible[i], text)
                    .on_hover_text(&g.parameters);
            }
            if ui.small_button("Reset view").clicked() {
                self.reset = true
            }
        });
        if hot(ui, Key::T) && n > 1 {
            self.visible[n - 1] = !self.visible[n - 1]
        }
        let step = rows.div_ceil(4000);
        let last = report.times[rows - 1]
            .parse::<f64>()
            .expect("validated seconds");
        let (scale, axis) = if last > 0. && last < 0.001 {
            (1e6, "Time (µs)")
        } else {
            (1., "Time (s)")
        };
        let mut plot = Plot::new(("experiment-means", &report.plan_id, &report.column))
            .width(ui.available_width())
            .height(
                (ui.ctx().content_rect().height()
                    * if self.columns.sources { 0.17 } else { 0.245 })
                .clamp(132., 276.),
            )
            .x_axis_label(axis)
            .y_axis_label("Copies")
            .y_axis_min_width(48.);
        if std::mem::take(&mut self.reset) {
            plot = plot.reset();
        }
        let night = ui.visuals().dark_mode;
        let ui_color = ui.visuals().text_color().gamma_multiply(0.53);
        plot.show(ui, |p| {
            let time = report.times[self.row]
                .parse::<f64>()
                .expect("validated seconds");
            p.vline(
                VLine::new("Saved row", time * scale)
                    .color(ui_color)
                    .width(1.25),
            );
            // Paint the dashed reference last so coincident curves remain visible.
            for i in (0..n)
                .filter(|i| *i != report.baseline)
                .chain([report.baseline])
            {
                let g = &report.groups[i];
                if !self.visible[i] || g.points.is_empty() {
                    continue;
                }
                let color = Trace::new(i).on_screen(night);
                let points = (0..rows)
                    .step_by(step)
                    .chain((!(rows - 1).is_multiple_of(step)).then_some(rows - 1))
                    .map(|r| {
                        [
                            report.times[r].parse::<f64>().expect("validated seconds") * scale,
                            g.points[r].mean,
                        ]
                    })
                    .collect::<Vec<_>>();
                if points.len() > 1 {
                    let style = if i == report.baseline {
                        LineStyle::dashed_loose()
                    } else {
                        LineStyle::Solid
                    };
                    p.line(
                        Line::new(g.name.clone(), points.clone())
                            .allow_band(false)
                            .color(color)
                            .width(2.2)
                            .style(style),
                    );
                }
                if points.len() <= 180 {
                    p.points(Points::new(g.name.clone(), points).color(color).radius(3.2));
                }
            }
        });
        if step > 1 {
            faint(
                ui,
                format!(
                    "Chart shows every {step}th saved row and the last sample. Estimates and export use all rows."
                ),
            );
        }
        let k = &mut self.row;
        if hot(ui, Key::G) {
            *k = rows - 1;
        }
        if hot(ui, Key::M) {
            *k = k.saturating_sub(1);
        }
        ui.horizontal_wrapped(|ui| {
            if ui.small_button("Previous").clicked() {
                *k = k.saturating_sub(1);
            }
            if ui.small_button("Next").clicked() {
                *k = (*k + 1).min(rows - 1);
            }
            if ui
                .small_button("Last")
                .on_hover_text("Last saved row   Alt+G")
                .clicked()
            {
                *k = rows - 1;
            }
            ui.label(format!(
                "Row {} of {}     /     {} s",
                report.rows[*k], rows, report.times[*k]
            ));
            if rows > 1 {
                ui.add(egui::Slider::new(k, 0..=rows - 1).show_value(false));
            }
            ui.separator();
            faint(
                ui,
                format!(
                    "Baseline: {}   ·   dashed line",
                    report.groups[report.baseline].name
                ),
            );
        });
        let r = *k;
        ui.add_space(5.);
        inset(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ScrollArea::both()
                .id_salt("comparison-values")
                .max_height(176.)
                .show(ui, |ui| {
                    egui::Grid::new("study-stats")
                        .striped(true)
                        .spacing(vec2(23., 7.))
                        .show(ui, |ui| {
                            for s in [
                                "Condition",
                                "Parameters",
                                "n / plan",
                                "Mean",
                                "SD",
                                "SEM",
                                "Δ copies",
                                "Δ %",
                            ] {
                                kicker(ui, s);
                            }
                            ui.end_row();
                            for (i, g) in report.groups.iter().enumerate() {
                                let color = Trace::new(i).on_screen(ui.visuals().dark_mode);
                                ui.colored_label(color, RichText::new(&g.name).strong());
                                ui.label(&g.parameters);
                                ui.monospace(format!("{} / {}", g.observations.len(), g.planned));
                                if let Some(y) = g.points.get(r) {
                                    for value in
                                        [Some(y.mean), y.sd, y.sem, y.difference, y.percent]
                                    {
                                        ui.monospace(stat(value));
                                    }
                                } else {
                                    for _ in 0..5 {
                                        ui.label("—");
                                    }
                                }
                                ui.end_row();
                            }
                        });
                });
        });
        ui.add_space(5.);
        ui.horizontal_wrapped(|ui|{
            ui.strong("Local slope");
            if let Some(reason)=&report.slope_reason{
                ui.label(reason);
            }else{
                ui.colored_label(accent(ui),format!("{}   {}",stat(Some(report.slopes[r])),report.slope_unit.as_deref().unwrap_or("")));
                faint(ui,"Exploratory central difference. Random variation and spacing limit interpretation.");
            }
        });
        faint(
            ui,
            "Δ = mean − baseline. SEM = sample SD / √n. A dash means unavailable. Curve visibility affects only the view.",
        );
        if report.complete && report.groups[report.baseline].points[r].mean == 0. {
            faint(
                ui,
                "Zero baseline    /    Δ is available, Δ % is undefined.",
            );
        }
        self.sources(ui, &review);
        if report.complete {
            if hot(ui, Key::W) {
                self.columns.one_row = !self.columns.one_row;
            }
            ui.horizontal_wrapped(|ui| {
                ui.strong("Export");
                ui.selectable_value(&mut self.columns.one_row, false, "All saved rows");
                ui.selectable_value(
                    &mut self.columns.one_row,
                    true,
                    format!("Only row {}", report.rows[r]),
                );
                ui.separator();
                if self.columns.explicit() {
                    faint(
                        ui,
                        format!(
                            "{} columns   /   CSV, SVG, JSON and sources",
                            review.reports.len()
                        ),
                    );
                } else {
                    faint(ui, "Planned column   /   original seven files");
                }
            });
            self.path(
                ui,
                Location::Export,
                "New folder",
                "Choose a fresh comparison directory",
                Key::U,
            );
            ui.horizontal_wrapped(|ui| {
                if ui.add(primary("Export   F7")).clicked() || pressed(ui, Key::F7) {
                    let path = PathBuf::from(&self.paths.export);
                    let row = self.columns.one_row.then_some(report.rows[r]);
                    let explicit = self.columns.explicit();
                    self.start(Task::start(ctx, "Exporting comparison", move |_| {
                        let subset = row.map(|n| review.saved_row(n)).transpose()?;
                        let view = subset.as_ref().unwrap_or(&review);
                        if explicit {
                            view.export(&path)?;
                        } else {
                            view.check_destination(&path)?;
                            view.reports[0].export(&path)?;
                        }
                        Ok(Event::Exported(display(&path)))
                    }));
                }
                faint(
                    ui,
                    "All conditions. Browsing a row does not limit an all-rows export.",
                );
            });
        }
    }
}
