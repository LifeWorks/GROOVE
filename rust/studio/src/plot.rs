//! The visible trace and publication figure share one coordinate transform.
//! Decimation is a property of the interactive view only.
use crate::{
    table::{Kind, Sheet, axis_index, format_value},
    task::{Result, check},
    theme::*,
};
use eframe::egui::{self, Color32, RichText, Ui};
use egui_plot::{
    Bar, BarChart, FilledArea, HoverPosition, Line, LineStyle, Plot, PlotPoint, Points,
};
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Band {
    #[default]
    None,
    Sd,
    Sem,
}
impl Band {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Sd => "Sample SD",
            Self::Sem => "SEM",
        }
    }
    pub fn column(self) -> Option<usize> {
        match self {
            Self::None => None,
            Self::Sd => Some(1),
            Self::Sem => Some(2),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Trace {
    pub index: usize,
    pub color: Color32,
    pub dashed: bool,
}
impl Trace {
    pub fn new(index: usize) -> Self {
        Self {
            index,
            color: PALETTE[index % PALETTE.len()],
            dashed: false,
        }
    }
    pub fn on_screen(self, dark: bool) -> Color32 {
        let c = self.color;
        if dark && c.intensity() < 0.55 {
            c.lerp_to_gamma(Color32::WHITE, 0.41)
        } else {
            c
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Chart {
    pub curves: Vec<Trace>,
    pub band: Band,
    pub log: bool,
    pub title: String,
    pub horizontal: String,
    pub vertical: String,
    pub scale: f64,
    pub range: Option<(f64, f64)>,
}
impl Chart {
    pub fn new(s: &Sheet) -> Self {
        let small = axis_index(&s.axis) && s.x.iter().all(|&v| v.abs() < 1.0e-3);
        let mut curves = vec![Trace::new(0)];
        if s.kind == Kind::Sizes {
            curves.push(Trace::new(1))
        }
        let band = if s.kind == Kind::Ensemble {
            for i in 4..s.fields.len().min(8) {
                let mut c = Trace::new(i);
                c.dashed = true;
                curves.push(c);
            }
            Band::Sd
        } else {
            Band::None
        };
        Self {
            curves,
            band,
            log: false,
            title: String::new(),
            horizontal: if small {
                "Time (µs)".into()
            } else {
                s.axis.clone()
            },
            vertical: s.measure.clone(),
            scale: if small { 1e6 } else { 1. },
            range: None,
        }
    }
    pub fn heading(&self, s: &Sheet) -> String {
        if !self.title.trim().is_empty() {
            self.title.clone()
        } else if self.curves.len() == 1 {
            format!(
                "{}   /   {}",
                s.kind.title(),
                s.fields[self.curves[0].index]
            )
        } else {
            format!("{}   /   {}", s.kind.title(), s.source)
        }
    }
    pub fn accepts(&self, x: f64) -> bool {
        self.range.is_none_or(|(a, b)| x >= a && x <= b)
    }
    pub fn indices(&self) -> Vec<usize> {
        self.curves.iter().map(|c| c.index).collect()
    }
    pub fn error_index(&self, s: &Sheet, c: &Trace) -> Option<usize> {
        if s.kind == Kind::Ensemble && c.index == 0 {
            self.band.column()
        } else {
            None
        }
    }
    pub fn project(&self, s: &Sheet, c: &Trace, i: usize) -> Result<Option<Point>> {
        let x = s.x[i];
        if !self.accepts(x) {
            return Ok(None);
        }
        let y = s.columns[c.index].value(i);
        if !x.is_finite() || !y.is_finite() {
            return Ok(None);
        }
        let delta = self.error_index(s, c).map_or(0., |k| s.columns[k].value(i));
        if !delta.is_finite() {
            return Ok(None);
        }
        if self.log && y - delta <= 0. {
            return Err("Log Y requires positive samples and lower bounds. Switch to linear or choose a positive range.".into());
        }
        let transform = |v: f64| if self.log { v.log10() } else { v };
        Ok(Some(Point {
            i,
            xy: PlotPoint::new(x * self.scale, transform(y)),
            low: transform(y - delta),
            high: transform(y + delta),
        }))
    }
    pub fn unscale(&self, y: f64) -> f64 {
        if self.log { 10f64.powf(y) } else { y }
    }
}

#[derive(Debug, Copy, Clone)]
pub struct Point {
    pub i: usize,
    pub xy: PlotPoint,
    pub low: f64,
    pub high: f64,
}
#[derive(Default)]
struct Segment {
    points: Vec<PlotPoint>,
    xs: Vec<f64>,
    lo: Vec<f64>,
    hi: Vec<f64>,
}
impl Segment {
    fn push(&mut self, p: Point, band: bool) {
        self.points.push(p.xy);
        if band {
            self.xs.push(p.xy.x);
            self.lo.push(p.low);
            self.hi.push(p.high);
        }
    }
}
#[derive(Default)]
pub struct Preview {
    curves: Vec<Vec<Segment>>,
    pub displayed: usize,
    pub samples: usize,
}
const DISPLAY: usize = 8192;
impl Preview {
    pub fn build(s: &Sheet, opt: &Chart, stop: &AtomicBool) -> Result<Self> {
        let mut preview = Self::default();
        for c in &opt.curves {
            let band = opt.error_index(s, c).is_some();
            let mut groups = vec![];
            let mut segment = Segment::default();
            let stride = if s.kind == Kind::Frequency {
                1
            } else {
                s.x.len().div_ceil(DISPLAY).max(1)
            };
            let mut block = vec![];
            let mut samples = 0;
            let mut flush = |segment: &mut Segment, block: &mut Vec<Point>| {
                if block.is_empty() {
                    return;
                }
                // Plot in file order, preserving the first and last sample and
                // both envelope extremes per bin. Never cross a missing value.
                if block.len() <= 4 {
                    for p in block.drain(..) {
                        segment.push(p, band);
                        preview.displayed += 1;
                    }
                } else {
                    let mut keep = [
                        block[0],
                        *block.last().unwrap(),
                        *block.iter().min_by(|x, y| x.low.total_cmp(&y.low)).unwrap(),
                        *block
                            .iter()
                            .max_by(|x, y| x.high.total_cmp(&y.high))
                            .unwrap(),
                    ];
                    keep.sort_by_key(|p| p.i);
                    let mut last = None;
                    for p in keep {
                        if last != Some(p.i) {
                            segment.push(p, band);
                            preview.displayed += 1;
                            last = Some(p.i);
                        }
                    }
                    block.clear()
                }
            };
            for i in 0..s.x.len() {
                if i % 1024 == 0 {
                    check(stop)?
                }
                if let Some(p) = opt.project(s, c, i)? {
                    block.push(p);
                    samples += 1;
                    if block.len() >= stride {
                        flush(&mut segment, &mut block)
                    }
                } else {
                    flush(&mut segment, &mut block);
                    if !segment.points.is_empty() {
                        groups.push(std::mem::take(&mut segment))
                    }
                }
            }
            flush(&mut segment, &mut block);
            if !segment.points.is_empty() {
                groups.push(segment)
            }
            if groups.is_empty() {
                return Err(format!(
                    "No numeric coordinate pairs for {}. Choose a numeric field or use CSV export.",
                    s.fields[c.index]
                ));
            }
            preview.samples += samples;
            preview.curves.push(groups);
        }
        Ok(preview)
    }

    pub fn show(&self, ui: &mut Ui, s: &Sheet, opt: &Chart, id: u64, height: f32, reset: bool) {
        let night = ui.visuals().dark_mode;
        let mut plot = Plot::new(("workbench", id))
            .height(height.max(90.))
            .width(ui.available_width())
            .x_axis_label(&opt.horizontal)
            .y_axis_label(&opt.vertical)
            .y_axis_min_width(46.)
            .label_formatter(|p| {
                if let HoverPosition::NearDataPoint {
                    plot_name,
                    position,
                    ..
                } = p
                {
                    Some(format!(
                        "{plot_name}\n{}    {}\n{}    {}",
                        opt.horizontal,
                        format_value(position.x, 7),
                        opt.vertical,
                        format_value(opt.unscale(position.y), 7)
                    ))
                } else {
                    None
                }
            });
        if reset {
            plot = plot.reset();
        }
        if opt.log {
            plot = plot.y_axis_formatter(|m, _| format_value(10f64.powf(m.value), 4));
        } else if s.kind != Kind::Csv {
            plot = plot.include_y(0.);
        }
        plot.show(ui, |p| {
            for (c, groups) in opt.curves.iter().zip(&self.curves) {
                let color = c.on_screen(night);
                let label = &s.fields[c.index];
                for g in groups {
                    if !g.xs.is_empty() {
                        p.add(
                            FilledArea::new(opt.band.label(), &g.xs, &g.lo, &g.hi)
                                .fill_color(color.gamma_multiply(0.20))
                                .allow_hover(false),
                        );
                    }
                    let v = g.points.as_slice();
                    if s.kind == Kind::Frequency {
                        let bars = v.iter().map(|t| Bar::new(t.x, t.y)).collect();
                        p.bar_chart(BarChart::new(label, bars).width(0.76).color(color));
                    } else {
                        if s.kind != Kind::Lifetimes && v.len() > 1 {
                            // We already reduce long traces above. egui_plot's second
                            // automatic band pass can extend dense binary reversals
                            // past their extrema. Keep line vertices and SD/SEM
                            // shading independent at every camera scale.
                            p.line(
                                Line::new(label, v)
                                    .allow_band(false)
                                    .width(2.3)
                                    .color(color)
                                    .style(if c.dashed {
                                        LineStyle::dashed_loose()
                                    } else {
                                        LineStyle::Solid
                                    }),
                            );
                        }
                        if v.len() < 160 || s.kind == Kind::Lifetimes {
                            p.points(Points::new(label, v).color(color).radius(if v.len() > 500 {
                                1.6
                            } else {
                                3.7
                            }));
                        }
                    }
                }
            }
        });
        if self.displayed < self.samples {
            ui.label(
                RichText::new(format!(
                    "Display sample   {} of {} points. Analysis and export use every selected row.",
                    self.displayed, self.samples
                ))
                .color(accent(ui)),
            );
        }
    }
}
pub fn key(ui: &mut Ui, c: &Trace, name: &str) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(22., 14.), egui::Sense::hover());
    let stroke = egui::Stroke::new(2.6, c.on_screen(ui.visuals().dark_mode));
    let a = r.left_center();
    if c.dashed {
        for dx in [0., 9., 18.] {
            ui.painter().line_segment(
                [a + egui::vec2(dx, 0.), a + egui::vec2(dx + 5., 0.)],
                stroke,
            );
        }
    } else {
        ui.painter().line_segment([a, r.right_center()], stroke);
    }
    ui.add(egui::Label::new(name).truncate())
        .on_hover_text(name);
}
