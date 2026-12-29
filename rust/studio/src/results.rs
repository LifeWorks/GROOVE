//! Interaction routes for result files, signed and sparse analysis, history,
//! run comparison, plotting and export. No solver process is needed here.
use super::*;
use crate::{
    project::Record,
    table::{Kind, Query, Sheet},
};
use eframe::egui::Context;
use std::collections::BTreeSet;

#[derive(Default)]
pub struct Explorer {
    pub history: bool,
    advanced: bool,
    compare: bool,
    query: Query,
    start: String,
    end: String,
    chosen: BTreeSet<usize>,
    unknown: bool,
    log: Option<Task<String>>,
    tail: String,
    latest: Option<(String, PathBuf)>,
}
fn mini(ui: &mut Ui, s: &mut String, name: &str, key: Key, width: f32) {
    let r = ui.add(
        TextEdit::singleline(s)
            .desired_width(width)
            .hint_text(name)
            .id_salt(("analysis", key)),
    );
    if hot(ui, key) {
        r.request_focus()
    }
    r.on_hover_text(format!("{name}   Alt+{key:?}"));
}
fn subheading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(21.).strong().color(ink(ui)));
}

impl Studio {
    fn record(&self) -> Option<&Record> {
        self.project.as_ref()?.records.get(self.selected)
    }
    pub fn open_results(&mut self, ctx: &Context, i: usize) {
        let Some(r) = self.project.as_ref().and_then(|p| p.records.get(i)) else {
            return;
        };
        let counts = r.count_file();
        let label = r.label().to_owned();
        let has = r.data.contains(&counts);
        let log = r.run.path.join("output.log");
        let partial = r.state != "completed" && r.state != "Saved data" && r.state != "Joined";
        self.page = Page::Results;
        self.selected = i;
        self.table = None;
        self.pending = None;
        self.explore = Explorer {
            history: !has || partial,
            latest: self.explore.latest.take(),
            ..Default::default()
        };
        self.explore.log = Some(Task::start(ctx, "Reading output log", move |_| {
            Ok(run::tail(&log))
        }));
        if has && !partial {
            self.load_sheet(ctx, Kind::Counts, label, counts, Query::default());
        } else {
            self.note("Review the run status and available files. Partial data may be incomplete.");
        }
    }
    pub fn open_table(&mut self, ctx: &Context, p: PathBuf) {
        let source = filename(&p);
        let kind = Kind::from_file(&p);
        let path = std::path::absolute(&p).unwrap_or(p);
        if self.record().is_none_or(|r| !r.data.contains(&path)) {
            self.selected = usize::MAX;
            self.explore = Default::default();
        }
        if self.out.is_empty() {
            self.out = display(&default_output(
                path.parent().unwrap_or(Path::new(".")),
                "export",
            ));
        }
        self.page = Page::Results;
        self.load_sheet(ctx, kind, source, path, self.explore.query.clone());
    }
    fn load_sheet(&mut self, ctx: &Context, k: Kind, source: String, path: PathBuf, query: Query) {
        self.table = None;
        self.explore.history = false;
        self.explore.compare = false;
        self.pending = Some(Task::start(ctx, "Reading table", move |stop| {
            Sheet::read(k, &source, &path, &query, stop)
                .map(View::new)
                .map(Loaded::Sheet)
        }));
    }
    fn load_kind(&mut self, ctx: &Context, k: Kind) -> Result<()> {
        let mut q = self.explore.query.clone();
        if matches!(k, Kind::Matrix | Kind::Lifetimes) {
            let a = self.explore.start.trim();
            let b = self.explore.end.trim();
            if !a.is_empty() || !b.is_empty() {
                let parse = |v: &str| {
                    v.parse::<f64>()
                        .map_err(|_| "Enter both window endpoints in seconds.".to_string())
                };
                q.window = Some((parse(a)?, parse(b)?));
            }
        }
        let r = self.record().ok_or("Choose a run first.")?;
        let path = r
            .run
            .path
            .join("DATA")
            .join(k.filename().ok_or("Choose a table first.")?);
        let name = r.label().to_owned();
        self.load_sheet(ctx, k, name, path, q);
        Ok(())
    }
    pub fn explorer_poll(&mut self, ctx: &Context) {
        if let Some(done) = self.explore.log.as_ref().and_then(Task::poll) {
            self.explore.log = None;
            self.explore.tail = done.unwrap_or_else(|e| e);
        }
        if let Some(done) = self.exporting.as_ref().and_then(Task::poll) {
            self.exporting = None;
            match done {
                Ok(message) => {
                    let last = PathBuf::from(&self.out);
                    self.explore.latest = Some((message.clone(), last.clone()));
                    self.note(message);
                    self.out = display(&figure::next_folder(&last));
                    self.custom_out = false;
                }
                Err(e) => self.fail(e),
            }
        }
        if let Some(v) = &mut self.table {
            v.ensure(ctx);
        }
    }
    pub fn export(&mut self, ctx: &Context) {
        if self.exporting.is_some() {
            return;
        }
        let Some(v) = &self.table else {
            self.fail("Open a result table before exporting.");
            return;
        };
        if self.out.trim().is_empty() {
            self.fail("Choose a new export directory.");
            return;
        }
        let data = v.data.clone();
        let chart = v.chart.clone();
        let prefs = self.export_opts.clone();
        let directory = PathBuf::from(&self.out);
        self.explore.latest = None;
        self.exporting = Some(Task::start(ctx, "Writing data and figures…", move |_| {
            prefs.write(&directory, &data, &chart)
        }));
    }

    fn run_panel(&mut self, ui: &mut Ui) {
        let Some(record) = self.record() else { return };
        let mut input = None;
        let mut data = None;
        let mut next = None;
        let mut export = false;
        let mut join = false;
        ScrollArea::vertical()
            .id_salt("run-details")
            .show(ui, |ui| {
                let v = &record.receipt;
                ui.horizontal_wrapped(|ui| {
                    subheading(ui, &format!("{}   •   {}", record.label(), record.state));
                    if let Some(seed) = record.seed() {
                        ui.label(format!("Initial seed  {seed}"));
                    }
                    if let Some(n) = v["effective_seed"].as_u64() {
                        ui.label(format!("Effective  {n}"));
                    }
                });
                ellipsis(ui, display(&record.run.path));
                if let Some(e) = v["error"].as_str() {
                    ui.colored_label(warn(ui), e);
                }
                ui.horizontal_wrapped(|ui| {
                    if record.data.iter().any(|p| p.ends_with("restart.rsdat"))
                        && ui.add(primary("Continue…   Alt+K")).clicked()
                    {
                        next = Some(true);
                    }
                    if v["stream"] == "seed" && ui.button("Replay…   Alt+Y").clicked() {
                        next = Some(false);
                    }
                    if v["stream"] == "native_checkpoint"
                        && ui.button("Join segments   Alt+M").clicked()
                    {
                        join = true;
                    }
                    if v["index"].is_number() {
                        export = ui.button("Export record").clicked();
                    }
                    if let Some(name) = record.arg("-f")
                        && ui.button("Open staged input").clicked()
                    {
                        input = Some(record.run.path.join(name));
                    }
                });
                for key in [
                    "stream",
                    "profile",
                    "elapsed_s",
                    "checkpoint",
                    "command",
                    "exit",
                ] {
                    if !v[key].is_null() {
                        ui.horizontal(|ui| {
                            ui.allocate_ui(vec2(112., 18.), |ui| kicker(ui, key));
                            let value = &v[key];
                            ellipsis(
                                ui,
                                value
                                    .as_str()
                                    .map_or_else(|| value.to_string(), String::from),
                            );
                        });
                    }
                }
                if let Some(parts) = v["segments"].as_array() {
                    for part in parts {
                        ellipsis(
                            ui,
                            format!("{}   {}", part["segment"], part["receipt"]["directory"]),
                        )
                    }
                }
                ui.separator();
                kicker(ui, "Stored files   /   DATA");
                if record.data.is_empty() {
                    faint(ui, "No data files. Check the recorded exit and log below.")
                }
                ui.horizontal_wrapped(|ui| {
                    for file in &record.data {
                        if is(file, "csv") || is(file, "dat") && Kind::from_file(file) != Kind::Csv
                        {
                            if ui
                                .button(filename(file))
                                .on_hover_text(display(file))
                                .clicked()
                            {
                                data = Some(file.clone());
                            }
                        } else {
                            faint(ui, filename(file))
                        }
                    }
                });
                ui.separator();
                kicker(ui, "Output log   /   last 16 KiB");
                if self.explore.tail.is_empty() {
                    faint(ui, "No messages recorded.")
                } else {
                    ui.monospace(&self.explore.tail);
                }
            });
        if join {
            self.join_history(ui.ctx())
        }
        if let Some(r) = self.record().cloned() {
            if let Some(resume) = next {
                self.use_receipt(r.clone(), resume);
            }
            if export {
                self.record_csv(&[r]);
            }
        }
        if let Some(path) = input {
            self.request(ui.ctx(), Intent::Document(path))
        }
        if let Some(path) = data {
            self.open_table(ui.ctx(), path)
        }
    }

    fn same_batch(&mut self) {
        if let Some(r) = self.record() {
            let base = r.run.path.parent();
            self.explore.chosen = self
                .project
                .as_ref()
                .unwrap()
                .records
                .iter()
                .enumerate()
                .filter(|(_, s)| {
                    s.run.path.parent() == base
                        && s.data.iter().any(|f| f.ends_with("copy_numbers_time.dat"))
                        && (s.state == "Saved data"
                            || s.state == "completed" && s.receipt["stream"] == "seed")
                })
                .map(|(i, _)| i)
                .collect();
        }
    }
    fn estimates(&mut self, ui: &mut Ui) {
        if hot(ui, Key::V) {
            self.explore.compare = true;
            self.same_batch();
        }
        let Some(view) = &self.table else { return };
        if view.data.kind != Kind::Counts {
            return;
        }
        let name = view.data.fields[view.current].clone();
        let mut start = false;
        let mut group = false;
        let mut sum = false;
        ui.horizontal_wrapped(|ui| {
            let enough = view.chart.curves.len() > 1;
            if ui
                .button("Compare runs…")
                .on_hover_text("Use same-batch starts   Alt+V")
                .clicked()
            {
                self.explore.compare = !self.explore.compare;
                if self.explore.compare && self.explore.chosen.is_empty() {
                    group = true;
                }
            }
            sum = ui
                .add_enabled(enough, Button::new("Sum selected"))
                .on_hover_text("Add checked count columns   Alt+X")
                .clicked()
                || hot(ui, Key::X);
            faint(ui, format!("Active field   {name}"));
        });
        if self.explore.compare {
            if let Some(p) = &self.project {
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("Same batch").clicked() {
                        group = true
                    }
                    if ui.small_button("Clear").clicked() {
                        self.explore.chosen.clear()
                    }
                    ui.checkbox(
                        &mut self.explore.unknown,
                        "I confirm independence for data without receipts",
                    );
                });
                ScrollArea::vertical()
                    .max_height(114.)
                    .id_salt("replicas")
                    .show_rows(ui, 22., p.records.len(), |ui, rows| {
                        for i in rows {
                            let r = &p.records[i];
                            let mut checked = self.explore.chosen.contains(&i);
                            let seed = r.seed().map_or_else(|| "unknown".into(), |n| n.to_string());
                            if ui
                                .checkbox(
                                    &mut checked,
                                    format!("{}   /   {}   /   seed {seed}", r.label(), r.state),
                                )
                                .changed()
                            {
                                if checked {
                                    self.explore.chosen.insert(i);
                                } else {
                                    self.explore.chosen.remove(&i);
                                }
                            }
                        }
                    });
                let n = self.explore.chosen.len();
                ui.horizontal_wrapped(|ui| {
                    start = ui
                        .add_enabled(n >= 2, primary(&format!("Mean, SD and SEM   •   {n} runs")))
                        .clicked()
                        || hot(ui, Key::J);
                    faint(
                        ui,
                        "Use comparable models on an identical printed time grid.",
                    );
                });
            }
        }
        if group {
            self.same_batch();
        }
        if start {
            let runs = self
                .explore
                .chosen
                .iter()
                .filter_map(|&i| self.project.as_ref()?.records.get(i).cloned())
                .collect::<Vec<_>>();
            let confirm = self.explore.unknown;
            self.pending = Some(Task::start(
                ui.ctx(),
                "Comparing independent runs",
                move |stop| {
                    Sheet::compare(&runs, &name, confirm, stop)
                        .map(View::new)
                        .map(Loaded::Sheet)
                },
            ));
        }
        if sum && let Some(v) = &self.table {
            if v.chart.curves.len() < 2 {
                self.fail("Select at least two copy number columns to add.");
                return;
            }
            let data = v.data.clone();
            let selected = v.chart.indices();
            self.pending = Some(Task::start(ui.ctx(), "Adding columns", move |_| {
                data.sum(&selected).map(View::new).map(Loaded::Sheet)
            }));
        }
    }

    pub fn results(&mut self, ui: &mut Ui) {
        let mut open = false;
        let mut chose = None;
        let mut join = false;
        let selected = self.record().map(|r| {
            (
                r.label().to_owned(),
                r.state.clone(),
                r.receipt["stream"] == "native_checkpoint",
            )
        });
        ui.horizontal_wrapped(|ui| {
            subheading(ui, "Results");
            open = ui
                .button("Open table…")
                .on_hover_text("CSV or DATA table   Alt+P")
                .clicked()
                || hot(ui, Key::P);
            if let Some((name, state, cont)) = &selected {
                if ui
                    .selectable_label(self.explore.history, "Run details")
                    .clicked()
                    || hot(ui, Key::Q)
                {
                    self.explore.history = !self.explore.history;
                }
                if *cont && ui.button("Join segments   Alt+M").clicked() {
                    join = true;
                }
                ellipsis(ui, format!("{name}   •   {state}"));
            }
        });
        if open {
            self.choose(ui.ctx(), Target::Table, self.root())
        }
        if join {
            self.join_history(ui.ctx())
        }
        if selected.is_some() {
            ui.horizontal_wrapped(|ui| {
                for (kind, key) in [
                    (Kind::Counts, Key::C),
                    (Kind::Observables, Key::O),
                    (Kind::Composition, Key::H),
                    (Kind::Sizes, Key::S),
                    (Kind::Frequency, Key::B),
                ] {
                    let active = !self.explore.history
                        && self.table.as_ref().is_some_and(|v| v.data.kind == kind);
                    let present = self.record().is_some_and(|r| {
                        r.data.iter().any(|p| p.ends_with(kind.filename().unwrap()))
                    });
                    let tip = if present {
                        format!("Alt+{key:?}")
                    } else {
                        format!("Missing {}", kind.filename().unwrap())
                    };
                    if ui
                        .add_enabled(present, Button::selectable(active, kind.title()))
                        .on_hover_text(tip)
                        .clicked()
                        || hot(ui, key)
                    {
                        chose = Some(kind);
                    }
                }
                if ui
                    .selectable_label(self.explore.advanced, "Frame and type…")
                    .clicked()
                    || hot(ui, Key::F)
                {
                    self.explore.advanced = !self.explore.advanced;
                }
            });
            if self.explore.advanced {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Frame");
                    mini(ui, &mut self.explore.query.frame, "Last", Key::R, 59.);
                    ui.label("Type");
                    mini(ui, &mut self.explore.query.molecule, "Auto", Key::I, 76.);
                    ui.label("Window (s)");
                    mini(ui, &mut self.explore.start, "From", Key::G, 77.);
                    mini(ui, &mut self.explore.end, "To", Key::E, 77.);
                    if ui.button("Matrix").clicked() {
                        chose = Some(Kind::Matrix);
                    }
                    if ui.button("Lifetimes").clicked() {
                        chose = Some(Kind::Lifetimes);
                    }
                });
                faint(
                    ui,
                    "Size distribution uses a 1-based frame. Choose a molecule for multi-type records. Leave both times blank for cumulative values.",
                );
            }
            if hot(ui, Key::T) {
                chose = Some(Kind::Matrix)
            }
            if hot(ui, Key::L) {
                chose = Some(Kind::Lifetimes)
            }
        }
        if let Some(k) = chose
            && let Err(e) = self.load_kind(ui.ctx(), k)
        {
            self.fail(e)
        }
        ui.separator();
        if self.explore.history && selected.is_some() {
            self.run_panel(ui);
            return;
        }
        let Some(v) = &self.table else {
            if self.pending.is_none() {
                heading(
                    ui,
                    "Explore existing data",
                    "Choose a run from the project or open an analysis CSV. No new simulation is required.",
                );
                if ui.add(primary("Open a results folder…")).clicked() {
                    self.choose(ui.ctx(), Target::Project, self.root());
                }
            } else {
                ui.spinner();
            }
            return;
        };
        if selected.is_some()
            && selected.as_ref().is_some_and(|(_, state, _)| {
                !matches!(state.as_str(), "Saved data" | "Joined" | "completed")
            })
        {
            ui.colored_label(
                warn(ui),
                "This run is incomplete. Its saved values are partial.",
            );
        }
        let s = &v.data;
        ui.horizontal(|ui| {
            if ui.add(primary("Plot   Alt+5")).clicked() {
                self.page = Page::Analysis;
            }
            if ui.button("Export…").clicked() {
                self.page = Page::Export;
            }
            ui.label(
                RichText::new(format!("{}   •   {} rows", s.kind.title(), s.x.len()))
                    .strong()
                    .color(accent(ui)),
            );
            ellipsis(ui, display(&s.inputs[0]));
        });
        faint(ui, s.method.clone());
        if s.inputs.len() > 1 {
            ui.collapsing(format!("{} source files", s.inputs.len()), |ui| {
                ScrollArea::vertical().max_height(77.).show(ui, |ui| {
                    for f in &s.inputs {
                        ellipsis(ui, display(f))
                    }
                });
            });
        }
        self.estimates(ui);
        if let Some(v) = &mut self.table {
            if hot(ui, Key::A) {
                v.toggle((v.current + 1) % v.data.fields.len())
            }
            v.columns(ui);
            let result = if self.explore.advanced || self.explore.compare {
                Ok(())
            } else {
                v.range_bar(ui)
            };
            v.grid(ui);
            if let Err(e) = result {
                self.fail(e)
            }
        }
    }

    pub fn analysis(&mut self, ui: &mut Ui) {
        let Some(v) = &mut self.table else {
            if self.pending.is_some() {
                ui.spinner();
                return;
            }
            heading(
                ui,
                "Plot your data",
                "Choose a table in Results. Compare independent starts there for a mean curve and a sample SD or SEM band.",
            );
            if ui.add(primary("Browse results")).clicked() {
                self.page = Page::Results
            }
            return;
        };
        ui.horizontal_wrapped(|ui| {
            subheading(ui, "Analysis");
            if ui.button("Table").clicked() {
                self.page = Page::Results
            }
            if ui.add(primary("Export…   Alt+6")).clicked() {
                self.page = Page::Export
            }
            ellipsis(ui, v.data.method.clone());
        });
        let mut err = None;
        ScrollArea::vertical()
            .id_salt("chart-panel")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                v.controls(ui);
                if v.extra {
                    v.columns(ui)
                }
                if hot(ui, Key::A) {
                    v.toggle((v.current + 1) % v.data.fields.len())
                }
                if let Err(e) = v.range_bar(ui) {
                    err = Some(e)
                }
                ui.separator();
                let h = (ui.available_height() - 64.).max(246.);
                v.draw(ui, self.generation, h);
            });
        if let Some(e) = err {
            self.fail(e)
        }
    }
    pub fn export_page(&mut self, ui: &mut Ui) {
        let Some(v) = &self.table else {
            heading(
                ui,
                "Export data and figures",
                "Choose a table first. For seed and run metadata, use Run details or the Simulation monitor.",
            );
            if ui.add(primary("Browse results")).clicked() {
                self.page = Page::Results
            }
            return;
        };
        let s = &v.data;
        let busy = self.exporting.is_some();
        let mut save = false;
        let mut browse = false;
        ScrollArea::vertical().id_salt("export-form").show(ui,|ui|{
            heading(ui,"Export data and figures","Each export creates a new folder with provenance.json. Existing files stay in place.");
            inset(ui).show(ui,|ui|{
                ui.set_width(ui.available_width());
                ui.label(RichText::new(v.chart.heading(s)).size(18.).color(accent(ui)).strong());
                ellipsis(ui,format!("Source   {}",display(&s.inputs[0])));
                faint(ui,format!("{}   •   {}",s.method,s.axis));
                ui.horizontal_wrapped(|ui|for c in &v.chart.curves{ui.label(&s.fields[c.index]);});
            });
            ui.add_enabled_ui(!busy,|ui|{
                let prefs=&mut self.export_opts;
                ui.horizontal_wrapped(|ui|{
                    ui.checkbox(&mut prefs.csv,"CSV data");
                    ui.checkbox(&mut prefs.svg,"SVG vector");
                    ui.checkbox(&mut prefs.png,"PNG raster");
                    if prefs.svg||prefs.png{
                        ui.label("Width");ui.add(egui::DragValue::new(&mut prefs.width).range(800..=4800).speed(10.).suffix(" px"));
                    }
                });
                if prefs.csv{
                    ui.horizontal_wrapped(|ui|{
                        ui.label("CSV columns");
                        ui.selectable_value(&mut prefs.all,false,"Shown curves");
                        ui.selectable_value(&mut prefs.all,true,"All columns");
                    });
                    if s.kind==Kind::Ensemble{faint(ui,"The mean includes SD, SEM and sample size in CSV. Use All columns for every replica.");}
                }
                ui.horizontal_wrapped(|ui|{
                    ui.label("Rows");
                    ui.selectable_value(&mut prefs.selected_range,false,format!("Entire table ({})",s.x.len()));
                    if let Some((lo,hi))=v.chart.range{
                        ui.selectable_value(&mut prefs.selected_range,true,format!("Selected interval   {lo} … {hi}   /   {} rows",v.nrows()));
                    }else{faint(ui,"No interval applied. All rows will be exported.");}
                });
                if hot(ui,Key::A){prefs.all=!prefs.all}
                if hot(ui,Key::R){prefs.selected_range=!prefs.selected_range}
                if hot(ui,Key::C){prefs.csv=true;prefs.svg=false;prefs.png=false}
                if hot(ui,Key::I){prefs.csv=true;prefs.svg=true;prefs.png=true}
                faint(ui,"No display sampling or camera crop. Choose an explicit interval in Analysis to limit the output.");
                ui.separator();
                ui.horizontal(|ui|{
                    let w=(ui.available_width()-120.).max(120.);
                    let f=ui.add(TextEdit::singleline(&mut self.out).id_salt("export-path").margin(6).desired_width(w));
                    if hot(ui,Key::O){f.request_focus()}
                    f.on_hover_text(&self.out);
                    browse=ui.button("Browse…").clicked();
                });
                ui.horizontal(|ui|{
                    save=ui.add(primary("Export   F7")).clicked();
                    if ui.button("Back to plot").clicked(){self.page=Page::Analysis}
                });
            });
            if let Some((message,path))=&self.explore.latest{
                ui.separator();
                ui.label(RichText::new("Export complete").strong().color(accent(ui)));
                ui.label(message);
                if ui.button("Copy saved path").clicked(){ui.ctx().copy_text(display(path))}
            }
        });
        if browse {
            self.choose(ui.ctx(), Target::Export, PathBuf::from(&self.out));
        }
        if save {
            self.export(ui.ctx())
        }
    }
}
