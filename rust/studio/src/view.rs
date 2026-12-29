//! Results and plot state. Reads, plot preparation and exports can all run on
//! independent workers sharing one immutable sheet.
use crate::{
    plot::{self, Band, Chart, Preview, Trace},
    table::{Kind, Sheet},
    task::{Result, Task},
    theme::*,
};
use eframe::egui::{self, Button, Key, RichText, ScrollArea, TextEdit, Ui, vec2};
use std::sync::Arc;

type Prepared = (Result<Preview>, Option<Vec<usize>>);
pub struct View {
    pub data: Arc<Sheet>,
    pub chart: Chart,
    pub current: usize,
    pub filter: String,
    pub low: String,
    pub high: String,
    digits: usize,
    focus_selected: bool,
    preview: Option<Result<Preview>>,
    building: Option<Task<Prepared>>,
    rows: Option<Vec<usize>>,
    reset: bool,
    pub settings: bool,
    pub extra: bool,

    pub search: bool,
}
impl View {
    pub fn new(s: Sheet) -> Box<Self> {
        let chart = Chart::new(&s);
        Box::new(Self {
            data: Arc::new(s),
            chart,
            current: 0,
            filter: String::new(),
            low: String::new(),
            high: String::new(),
            digits: 5,
            focus_selected: false,
            preview: None,
            building: None,
            rows: None,
            reset: true,
            settings: false,
            extra: false,
            search: false,
        })
    }
    pub fn label(&self) -> String {
        format!(
            "{} | {} | {}",
            self.data.source,
            self.data.kind.title(),
            self.data.fields[self.current]
        )
    }
    fn invalidate(&mut self) {
        self.preview = None;
        self.building = None;
        self.reset = true;
    }
    pub fn single(&mut self, i: usize) {
        self.chart.curves = vec![Trace::new(i)];
        self.current = i;
        self.invalidate();
    }
    pub fn next(&mut self) {
        self.single((self.current + 1) % self.data.fields.len())
    }
    pub fn toggle(&mut self, i: usize) {
        if let Some(n) = self.chart.curves.iter().position(|c| c.index == i) {
            if self.chart.curves.len() == 1 {
                return;
            }
            self.chart.curves.remove(n);
            self.current = self.chart.curves[0].index;
        } else {
            self.chart.curves.push(Trace::new(i));
            self.current = i;
        }
        self.invalidate();
    }

    pub fn window(&mut self) -> Result<()> {
        let a = self.low.trim();
        let b = self.high.trim();
        let range = if a.is_empty() && b.is_empty() {
            None
        } else {
            let parse = |s: &str| {
                s.parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite())
                    .ok_or("Enter both finite bounds in the original data units.")
            };
            let pair = (parse(a)?, parse(b)?);
            if pair.0 > pair.1 {
                return Err("The lower bound must not exceed the upper bound.".into());
            }
            Some(pair)
        };
        self.rows = None;
        self.chart.range = range;
        self.invalidate();
        Ok(())
    }

    pub fn ensure(&mut self, ctx: &egui::Context) {
        if self.preview.is_none() && self.building.is_none() {
            let sheet = self.data.clone();
            let opt = self.chart.clone();
            self.building = Some(Task::start(ctx, "Preparing the plot", move |stop| {
                let rows = opt.range.map(|_| {
                    sheet
                        .x
                        .iter()
                        .enumerate()
                        .filter_map(|(i, &x)| opt.accepts(x).then_some(i))
                        .collect::<Vec<_>>()
                });
                // Send the row list even for text-only tables without a chart.
                Ok((Preview::build(&sheet, &opt, stop), rows))
            }));
        }
        if let Some(result) = self.building.as_ref().and_then(Task::poll) {
            self.building = None;
            match result {
                Ok((preview, rows)) => {
                    self.rows = rows;
                    self.preview = Some(preview);
                }
                Err(e) => self.preview = Some(Err(e)),
            }
        }
    }
    pub fn ready(&self) -> bool {
        self.preview.is_some()
    }
    pub fn nrows(&self) -> usize {
        self.rows.as_ref().map_or_else(
            || {
                if self.chart.range.is_some() {
                    0
                } else {
                    self.data.x.len()
                }
            },
            Vec::len,
        )
    }
    pub fn range_bar(&mut self, ui: &mut Ui) -> Result<()> {
        let mut apply = false;
        let mut clear = false;
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{}   from", self.data.axis));
            let a = ui.add(
                TextEdit::singleline(&mut self.low)
                    .desired_width(84.)
                    .hint_text("Min")
                    .id_salt("range-a"),
            );
            if hot(ui, Key::L) {
                a.request_focus()
            }
            ui.label("to");
            let b = ui.add(
                TextEdit::singleline(&mut self.high)
                    .desired_width(84.)
                    .hint_text("Max")
                    .id_salt("range-b"),
            );
            if hot(ui, Key::U) {
                b.request_focus()
            }
            apply = ui
                .button("Apply")
                .on_hover_text("Include both endpoints, using original units   Alt+W")
                .clicked()
                || hot(ui, Key::W);
            clear = ui.button("All rows").clicked() || hot(ui, Key::Z);
            faint(ui, format!("{} / {} rows", self.nrows(), self.data.x.len()));
            if self.chart.range.is_some() {
                ui.label(RichText::new("Range applied").color(accent(ui)));
            }
        });
        if clear {
            self.low.clear();
            self.high.clear();
        }
        if apply || clear {
            self.window()?
        }
        Ok(())
    }
    pub fn controls(&mut self, ui: &mut Ui) {
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            if ui
                .button("Reset view")
                .on_hover_text("Restore zoom and pan   Alt+R")
                .clicked()
                || hot(ui, Key::R)
            {
                self.reset = true;
            }
            if self.data.kind != Kind::Frequency {
                changed |= ui.checkbox(&mut self.chart.log, "Log Y").changed();
                if hot(ui, Key::G) {
                    self.chart.log = !self.chart.log;
                    changed = true
                }
            }
            if self.data.kind == Kind::Ensemble && self.chart.curves.iter().any(|c| c.index == 0) {
                ui.separator();
                ui.label("Band");
                for b in [Band::None, Band::Sd, Band::Sem] {
                    changed |= ui
                        .selectable_value(&mut self.chart.band, b, b.label())
                        .changed();
                }
                if hot(ui, Key::B) {
                    self.chart.band = match self.chart.band {
                        Band::None => Band::Sd,
                        Band::Sd => Band::Sem,
                        Band::Sem => Band::None,
                    };
                    changed = true
                }
            }
            if ui
                .selectable_label(self.settings, "Style and labels")
                .clicked()
                || hot(ui, Key::T)
            {
                self.settings = !self.settings
            }
            if ui.selectable_label(self.extra, "Columns").clicked() || hot(ui, Key::F) {
                self.extra = !self.extra;
            }
        });
        if changed {
            self.invalidate()
        }
        if self.settings {
            ui.horizontal_wrapped(|ui| {
                ui.label("Title");
                ui.add(
                    TextEdit::singleline(&mut self.chart.title)
                        .desired_width(235.)
                        .hint_text("Automatic"),
                );
                ui.label("X");
                ui.add(TextEdit::singleline(&mut self.chart.horizontal).desired_width(137.));
                ui.label("Y");
                ui.add(TextEdit::singleline(&mut self.chart.vertical).desired_width(137.));
            });
            ScrollArea::vertical()
                .id_salt("styles")
                .max_height(69.)
                .show(ui, |ui| {
                    for c in &mut self.chart.curves {
                        ui.horizontal(|ui| {
                            let mut rgb = [c.color.r(), c.color.g(), c.color.b()];
                            if ui.color_edit_button_srgb(&mut rgb).changed() {
                                c.color = egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                            }
                            if !matches!(self.data.kind, Kind::Frequency | Kind::Lifetimes) {
                                ui.checkbox(&mut c.dashed, "Dashed");
                            }
                            plot::key(ui, c, &self.data.fields[c.index]);
                        });
                    }
                });
        }
    }
    pub fn columns(&mut self, ui: &mut Ui) {
        let mut toggle = None;
        let mut only = None;
        ui.horizontal(|ui| {
            let r = ui.add(
                TextEdit::singleline(&mut self.filter)
                    .desired_width(160.)
                    .hint_text("Filter column names"),
            );
            if self.search {
                r.request_focus();
                self.search = false;
            }
            let needle = self.filter.to_lowercase();
            ScrollArea::horizontal().id_salt("traces").show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, name) in
                        self.data.fields.iter().enumerate().filter(|(_, n)| {
                            needle.is_empty() || n.to_lowercase().contains(&needle)
                        })
                    {
                        let visible = self.chart.curves.iter().any(|c| c.index == i);
                        let b = ui.add(Button::selectable(visible, name)).on_hover_text(
                            "Click to show or hide. Right-click for a single curve.",
                        );
                        if b.clicked() {
                            toggle = Some(i)
                        }
                        if b.secondary_clicked() {
                            only = Some(i)
                        }
                    }
                });
            });
        });
        if let Some(i) = toggle {
            self.toggle(i)
        }
        if let Some(i) = only {
            self.single(i)
        }
    }
    pub fn grid(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.focus_selected, "Selected columns only");
            ui.separator();
            ui.label("Decimal places");
            ui.add(egui::DragValue::new(&mut self.digits).range(1..=15));
            faint(ui, "Click a heading to plot. Hover for the stored value.");
        });
        let s = &self.data;
        let cols = if self.focus_selected {
            self.chart.indices()
        } else {
            (0..s.fields.len())
                .filter(|&i| {
                    self.filter.is_empty()
                        || s.fields[i]
                            .to_lowercase()
                            .contains(&self.filter.to_lowercase())
                })
                .collect()
        };
        let width = (77. + self.digits as f32 * 9.).max(138.);
        let line = 27.;
        let mut select = None;
        let rows = self.nrows();
        let height = (rows + 1) as f32 * line;
        let digits = self.digits;
        // Paint only visible cells on both axes. The source table remains whole.
        ScrollArea::both()
            .id_salt(("data", &s.inputs, s.kind.stem()))
            .auto_shrink([false, false])
            .show_viewport(ui, |ui, viewport| {
                let start = ui.cursor().min;
                ui.set_min_size(vec2((cols.len() + 1) as f32 * width, height));
                let top = (viewport.min.y / line).floor() as usize;
                let left = (viewport.min.x / width).floor() as usize;
                let bottom = ((viewport.max.y / line).ceil() as usize + 1).min(rows + 1);
                let right = ((viewport.max.x / width).ceil() as usize + 1).min(cols.len() + 1);
                let mut draw = |r: usize, j: usize, heading: bool| {
                    let mut pos = start + vec2(j as f32 * width, r as f32 * line);
                    if heading {
                        pos.y = start.y + viewport.min.y
                    }
                    let rect = egui::Rect::from_min_size(pos, vec2(width - 1., line - 1.));
                    let col = j.checked_sub(1).map(|n| cols[n]);
                    let selected =
                        col.is_some_and(|k| self.chart.curves.iter().any(|c| c.index == k));
                    let (text, tip) = if heading {
                        let t = col.map_or(&s.axis, |k| &s.fields[k]);
                        (t.clone(), t.clone())
                    } else {
                        let i = self.rows.as_ref().map_or(r - 1, |list| list[r - 1]);
                        if let Some(k) = col {
                            (s.columns[k].formatted(i, digits), s.columns[k].cell(i))
                        } else {
                            let raw = s.x_text(i);
                            (
                                if s.x[i].is_finite() {
                                    crate::table::format_value(s.x[i], digits)
                                } else {
                                    raw.clone()
                                },
                                raw,
                            )
                        }
                    };
                    let bg = if heading && selected {
                        soft(ui)
                    } else if heading || r.is_multiple_of(2) {
                        paper(ui)
                    } else {
                        ui.visuals().panel_fill
                    };
                    ui.painter().rect_filled(rect, 0., bg);
                    let click = if heading {
                        egui::Sense::click()
                    } else {
                        egui::Sense::hover()
                    };
                    let response = ui.interact(rect, ui.scope_id().with((r, j)), click);
                    if response.clicked() {
                        select = col
                    }
                    if response.hovered() {
                        ui.painter().rect_stroke(
                            rect,
                            1.,
                            egui::Stroke::new(1., accent(ui)),
                            egui::StrokeKind::Inside,
                        );
                    }
                    response.on_hover_text(tip);
                    ui.painter().with_clip_rect(rect.shrink(2.)).text(
                        rect.left_center() + vec2(8., 0.),
                        egui::Align2::LEFT_CENTER,
                        text,
                        if heading {
                            egui::FontId::proportional(14.)
                        } else {
                            egui::FontId::monospace(13.)
                        },
                        if heading && selected {
                            accent(ui)
                        } else {
                            ink(ui)
                        },
                    );
                };
                for r in (top + 1)..bottom {
                    for j in left..right {
                        draw(r, j, false)
                    }
                }
                for j in left..right {
                    draw(0, j, true)
                }
            });
        if let Some(i) = select {
            self.single(i)
        }
    }
    pub fn draw(&mut self, ui: &mut Ui, id: u64, height: f32) {
        match &self.preview {
            Some(Ok(preview)) => {
                let opt = &self.chart;
                let s = &self.data;
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(opt.heading(s))
                                .size(18.)
                                .color(ink(ui))
                                .strong(),
                        )
                        .truncate(),
                    )
                    .on_hover_text(opt.heading(s));
                });
                let mut hide = None;
                ScrollArea::horizontal().id_salt("plot-key").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for c in &opt.curves {
                            let label = &s.fields[c.index];
                            let caption = if opt.error_index(s, c).is_some() {
                                format!("{label} ± {}", opt.band.label())
                            } else {
                                label.clone()
                            };
                            ui.allocate_ui(
                                vec2((caption.chars().count() as f32 * 8. + 42.).min(320.), 22.),
                                |ui| {
                                    let r = ui.horizontal(|ui| plot::key(ui, c, &caption)).response;
                                    if r.interact(egui::Sense::click())
                                        .on_hover_text("Hide curve")
                                        .clicked()
                                    {
                                        hide = Some(c.index);
                                    }
                                },
                            );
                        }
                    });
                });
                let available = ui.available_height().min(height);
                preview.show(ui, s, opt, id, available - 42., self.reset);
                self.reset = false;
                if preview.displayed == preview.samples {
                    faint(
                        ui,
                        "Hover for values   •   Drag to pan   •   Ctrl + scroll to zoom   •   Double-click to reset",
                    );
                }
                if let Some(i) = hide {
                    self.toggle(i)
                }
            }
            Some(Err(e)) => {
                ui.colored_label(warn(ui), e);
            }
            None => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Preparing data…");
                });
            }
        }
    }
}
