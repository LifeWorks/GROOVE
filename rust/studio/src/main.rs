//! Optional read-only native results explorer. Keep the serial and Python builds independent.
mod results;

use eframe::egui::{
    self, Align, Button, Color32, Frame, Key, Layout, RichText, ScrollArea, TextEdit, Ui,
};
use egui_plot::{Line, Plot, Points};
use nerdss_rs::analysis::Run;
use results::{Result, Series, Snapshot};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, TryRecvError};

const HELP: &str = "groove-studio [PROJECT] [--out NEW_FOLDER]
Open a saved run or project to explore copy numbers. Requires a display.
F5 opens or reloads the project. F6 selects the next column.
F7 exports the selected CSV and SVG into a new folder. Esc closes the window.";
const SEA: Color32 = Color32::from_rgb(0, 113, 109);
const INK: Color32 = Color32::from_rgb(23, 48, 68);
const MUTED: Color32 = Color32::from_rgb(78, 101, 118);
const PAPER: Color32 = Color32::from_rgb(243, 248, 250);

fn main() -> eframe::Result {
    let mut app = Explorer::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            "--version" | "-V" => {
                println!("groove-studio {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--out" if app.out.is_empty() => {
                app.out = args.next().filter(|s| !s.is_empty()).unwrap_or_else(usage)
            }
            _ if !arg.starts_with('-') && app.project.is_empty() => app.project = arg,
            _ => {
                usage();
            }
        }
    }
    if cfg!(target_os = "linux") && std::env::var_os("DISPLAY").is_none() {
        eprintln!(
            "The native preview needs an X11 display. Use groove inspect and groove plot on a headless host."
        );
        std::process::exit(2);
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1060., 715.])
            .with_min_inner_size([780., 510.]),
        ..Default::default()
    };
    eframe::run_native(
        "GROOVE Studio",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_theme(egui::Theme::Light);
            cc.egui_ctx.global_style_mut(|style| {
                style.spacing.item_spacing = egui::vec2(10., 8.);
                style.spacing.button_padding = egui::vec2(12., 8.);
                style.visuals.selection.bg_fill = Color32::from_rgb(189, 233, 228);
                style.visuals.selection.stroke.color = SEA;
            });
            if !app.project.is_empty() {
                app.open(&cc.egui_ctx);
            }
            Ok(Box::new(app))
        }),
    )
}

fn usage() -> String {
    eprintln!("{HELP}");
    std::process::exit(2)
}

enum Loaded {
    Runs(Vec<Run>),
    Table(Snapshot),
}

#[derive(Default)]
struct Explorer {
    project: String,
    out: String,
    runs: Vec<Run>,
    selected: usize,
    table: Option<Snapshot>,
    series: Series,
    pending: Option<Receiver<Result<Loaded>>>,
    message: String,
    failure: bool,
    generation: u64,
}

impl Explorer {
    fn request(
        &mut self,
        ctx: &egui::Context,
        read: impl FnOnce() -> Result<Loaded> + Send + 'static,
    ) {
        self.table = None;
        self.series = Series::default();
        self.message.clear();
        self.failure = false;
        let ctx = ctx.clone();
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(read());
            ctx.request_repaint();
        });
    }

    fn open(&mut self, ctx: &egui::Context) {
        let project = self.project.clone();
        self.runs.clear();
        self.request(ctx, move || {
            results::scan(Path::new(&project)).map(Loaded::Runs)
        });
    }

    fn read(&mut self, ctx: &egui::Context, index: usize) {
        self.selected = index;
        let run = self.runs[index].clone();
        self.request(ctx, move || Snapshot::read(&run).map(Loaded::Table));
    }

    fn poll(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.pending else { return };
        let result = match rx.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(_) => Err("The reader stopped. Reopen the project.".into()),
        };
        self.pending = None;
        match result {
            Ok(Loaded::Runs(runs)) => {
                self.runs = runs;
                self.read(ctx, 0);
            }
            Ok(Loaded::Table(snapshot)) => {
                self.table = Some(snapshot);
                self.select(ctx, 0);
            }
            Err(error) => {
                self.failure = true;
                self.message = error;
            }
        }
    }

    fn select(&mut self, ctx: &egui::Context, index: usize) {
        if let Some(data) = &self.table {
            self.series = data.select(index);
            self.generation += 1;
            self.failure = false;
            self.message.clear();
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
                "GROOVE Studio | {} | {}",
                data.source, data.table.fields[index]
            )));
        }
    }

    fn export(&mut self) {
        if let Some(data) = &self.table {
            let result = data.export(&self.series, Path::new(&self.out));
            self.failure = result.is_err();
            self.message = match result {
                Ok(()) => format!("Saved counts.csv and counts.svg in {}", self.out),
                Err(e) => e,
            };
        }
    }

    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("GROOVE").size(20.).strong().color(SEA));
            ui.label(RichText::new("Studio").size(20.).color(INK));
            ui.separator();
            ui.label(RichText::new("Results explorer").size(15.).color(MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new("Native preview").strong().color(MUTED));
            });
        });
        ui.add_space(3.);
        let mut open = ui.input(|i| i.key_pressed(Key::F5));
        ui.horizontal(|ui| {
            ui.label("Project");
            let path = ui.add(
                TextEdit::singleline(&mut self.project)
                    .desired_width(ui.available_width() - 151.)
                    .margin(7)
                    .hint_text("Path to a project or run with a DATA directory"),
            );
            open |= path.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            open |= ui.add(primary("Open project  F5")).clicked();
        });
        if open && self.pending.is_none() {
            self.open(ui.ctx());
        }
    }

    fn footer(&mut self, ui: &mut Ui) {
        let mut export = ui.input(|i| i.key_pressed(Key::F7));
        ui.horizontal(|ui| {
            ui.label("Export");
            ui.add(
                TextEdit::singleline(&mut self.out)
                    .desired_width(ui.available_width() - 183.)
                    .margin(7)
                    .hint_text("New folder for the selected CSV and SVG"),
            );
            export |= ui
                .add_enabled(self.table.is_some(), primary("Save CSV + SVG  F7"))
                .clicked();
        });
        if export {
            self.export();
        }
        if self.message.is_empty() {
            ui.colored_label(
                MUTED,
                "Only the selected column is saved. Exported time is in seconds.",
            );
        } else {
            ui.colored_label(
                if self.failure {
                    Color32::from_rgb(157, 52, 32)
                } else {
                    SEA
                },
                &self.message,
            );
        }
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        ui.label(
            RichText::new(format!("Saved runs   {}", self.runs.len()))
                .strong()
                .color(INK),
        );
        let width = ui.available_width();
        let mut select_run = None;
        ScrollArea::vertical()
            .id_salt("runs")
            .max_height(ui.available_height() * 0.35)
            .show(ui, |ui| {
                for (i, run) in self.runs.iter().enumerate() {
                    let label = if run.relative == "." {
                        &run.id
                    } else {
                        &run.relative
                    };
                    let button = Button::selectable(i == self.selected, label)
                        .truncate()
                        .min_size(egui::vec2(width, 31.));
                    if ui
                        .add(button)
                        .on_hover_text(run.path.display().to_string())
                        .clicked()
                    {
                        select_run = Some(i);
                    }
                }
            });
        if let Some(index) = select_run
            && self.pending.is_none()
        {
            self.read(ui.ctx(), index);
        }
        ui.add_space(5.);
        ui.separator();
        ui.label(RichText::new("Copy number columns").strong().color(INK));
        if let Some(snapshot) = &self.table {
            let mut selection = None;
            if ui.input(|i| i.key_pressed(Key::F6)) {
                selection = Some((self.series.field + 1) % snapshot.table.fields.len());
            }
            ui.small("Select a series or press F6");
            ScrollArea::vertical().id_salt("fields").show(ui, |ui| {
                for (i, field) in snapshot.table.fields.iter().enumerate() {
                    let button = Button::selectable(i == self.series.field, field)
                        .truncate()
                        .min_size(egui::vec2(width, 31.));
                    if ui.add(button).on_hover_text(field).clicked() {
                        selection = Some(i);
                    }
                }
            });
            if let Some(index) = selection {
                self.select(ui.ctx(), index);
            }
        }
    }

    fn chart(&self, ui: &mut Ui) {
        let Some(snapshot) = &self.table else {
            ui.add_space(ui.available_height() * 0.29);
            ui.vertical_centered(|ui| {
                if self.pending.is_some() {
                    ui.spinner();
                    ui.label("Reading saved results");
                } else {
                    ui.heading("Open a saved run");
                    ui.label("Choose a project above, then select a copy number column.");
                    ui.colored_label(MUTED, "The explorer reads DATA/copy_numbers_time.dat");
                }
            });
            return;
        };
        let field = self.series.field;
        let name = &snapshot.table.fields[field];
        let samples = &snapshot.table.columns[field];
        ui.label(RichText::new(name).size(20.).color(INK).strong());
        ui.horizontal(|ui| {
            ui.colored_label(MUTED, format!("{} samples", samples.len()));
            ui.separator();
            ui.colored_label(MUTED, format!("Last value    {}", samples.last().unwrap()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.small("Double-click the chart to reset the view");
            });
        });
        ui.add_space(8.);
        let points = self.series.points.as_slice();
        Plot::new(("copy-numbers", self.generation))
            .height(ui.available_height().max(90.))
            .x_axis_label(self.series.axis)
            .y_axis_label("Copies")
            .include_y(0.)
            .show(ui, |plot| {
                plot.line(Line::new(name, points).color(SEA).width(2.5));
                if points.len() <= 1500 {
                    plot.points(Points::new(name, points).radius(4.).color(SEA));
                }
            });
    }
}

fn primary(text: &'static str) -> Button<'static> {
    Button::new(RichText::new(text).strong().color(Color32::WHITE)).fill(SEA)
}

impl eframe::App for Explorer {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.poll(ui.ctx());
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let plain = Frame::new().inner_margin(16).fill(Color32::WHITE);
        egui::Panel::top("header")
            .frame(plain)
            .show(ui, |ui| self.header(ui));
        egui::Panel::bottom("export")
            .frame(plain)
            .show(ui, |ui| self.footer(ui));
        egui::Panel::left("project")
            .default_size(236.)
            .frame(plain.fill(PAPER))
            .show(ui, |ui| self.sidebar(ui));
        egui::CentralPanel::default()
            .frame(plain)
            .show(ui, |ui| self.chart(ui));
    }
}
