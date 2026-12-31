use super::*;
use crate::run::Strategy;
use nerdss_rs::{ModelProject, experiment::Change};
use serde_json::{Value, json};

pub(super) struct Source {
    model: ModelProject,
    choices: Vec<Change>,
}

impl Source {
    fn new(model: ModelProject) -> Result<Self> {
        let choices = Plan::scan_fields(&model)?;
        if choices.is_empty() {
            return Err("No unambiguous supported scalar found. Select an input with an existing reaction parameter or template mass.".into());
        }
        if model.count_columns().is_empty() {
            return Err("No copy number columns available for this model.".into());
        }
        Ok(Self { model, choices })
    }
}

pub(super) struct Form {
    pub source: Option<Box<Source>>,
    optimized: bool,
    parameter: usize,
    values: String,
    names: String,
    column: usize,
    seed_policy: Strategy,
    seed: String,
    replicas: String,
    jobs: String,
    until: String,
}
impl Default for Form {
    fn default() -> Self {
        Self {
            source: None,
            optimized: false,
            parameter: 0,
            values: String::new(),
            names: String::new(),
            column: 0,
            seed_policy: Strategy::Automatic,
            seed: String::new(),
            replicas: "3".into(),
            jobs: "1".into(),
            until: String::new(),
        }
    }
}

fn list(s: &str) -> impl Iterator<Item = &str> {
    s.split(',').map(str::trim)
}
fn natural(s: &str, name: &str) -> Result<u64> {
    s.trim()
        .parse()
        .map_err(|_| format!("{name} must be a whole number."))
}
fn label(p: &Change) -> String {
    format!(
        "{}   /   {}    {}    (line {})",
        p.field,
        p.file,
        p.unit.unwrap_or("unit unknown"),
        p.line
    )
}

impl Form {
    pub fn use_source(&mut self, source: Box<Source>) {
        self.values = source.choices[0].before.clone();
        self.until = source.model.last_iteration().to_string();
        self.parameter = 0;
        self.column = 0;
        self.names.clear();
        self.source = Some(source)
    }

    fn settings(&self) -> Result<String> {
        let source = self.source.as_ref().ok_or("Read a saved model first.")?;
        let field = &source.choices[self.parameter];
        let values = list(&self.values)
            .map(|x| {
                serde_json::from_str::<Value>(x)
                    .ok()
                    .filter(|v| v.is_number())
                    .ok_or_else(|| format!("Use comma-separated numbers. Check {x:?}."))
            })
            .collect::<Result<Vec<_>>>()?;
        let mut scan = json!({"file":field.file,"field":field.field,"values":values});
        if let Some(eq) = field.reaction.as_ref() {
            scan["reaction"] = json!(eq)
        } else {
            scan["section"] = json!(field.section)
        }
        if !self.names.trim().is_empty() {
            scan["names"] = json!(list(&self.names).collect::<Vec<_>>());
        }
        let mut settings = json!({"scan":scan,"column":source.model.count_columns()[self.column],
            "replicas":natural(&self.replicas,"Replicas")?,"jobs":natural(&self.jobs,"Job limit")?,
            "until":natural(&self.until,"Final step")?});
        match self.seed_policy {
            Strategy::Automatic => (),
            Strategy::First => settings["seed"] = json!(natural(&self.seed, "First seed")?),
            Strategy::List => {
                settings["seeds"] = json!(
                    list(&self.seed)
                        .map(|s| natural(s, "Seed"))
                        .collect::<Result<Vec<_>>>()?
                )
            }
            Strategy::Index => return Err("Choose independent experiment streams.".into()),
        }
        Ok(settings.to_string())
    }

    fn controls(&mut self, ui: &mut Ui) {
        let Some(s) = self.source.as_ref() else {
            return;
        };
        let old = self.parameter;
        ui.horizontal_wrapped(|ui| {
            ui.label("Parameter");
            egui::ComboBox::from_id_salt("scan_parameter")
                .width(345.)
                .selected_text(label(&s.choices[old]))
                .show_ui(ui, |ui| {
                    for (i, c) in s.choices.iter().enumerate() {
                        ui.selectable_value(&mut self.parameter, i, label(c))
                            .on_hover_text(c.reaction.as_ref().unwrap_or(&c.section));
                    }
                });
            if old != self.parameter {
                self.values = s.choices[self.parameter].before.clone();
                self.names.clear();
            }
            let c = &s.choices[self.parameter];
            ui.label(
                RichText::new(format!("Baseline   {}", c.before))
                    .strong()
                    .color(accent(ui)),
            );
        });
        let c = &s.choices[self.parameter];
        faint(ui, c.reaction.as_ref().unwrap_or(&c.section));
        edit(
            ui,
            "Values",
            &mut self.values,
            "Comma-separated values, including the baseline",
            Key::V,
            325.,
        );
        edit(
            ui,
            "Names",
            &mut self.names,
            "Optional, one per value, separated by commas",
            Key::N,
            325.,
        );
        ui.horizontal_wrapped(|ui| {
            ui.label("Copy number");
            egui::ComboBox::from_id_salt("study_column")
                .width(165.)
                .selected_text(&s.model.count_columns()[self.column])
                .show_ui(ui, |ui| {
                    for (i, c) in s.model.count_columns().iter().enumerate() {
                        ui.selectable_value(&mut self.column, i, c);
                    }
                });
            ui.label("Final step");
            ui.add(
                TextEdit::singleline(&mut self.until)
                    .desired_width(80.)
                    .margin(5),
            );
            faint(ui, format!("through {}", s.model.last_iteration()));
        });
        ui.add_space(5.);
        kicker(ui, "Independent replicas");
        ui.horizontal_wrapped(|ui| {
            edit(ui, "Per condition", &mut self.replicas, "3", Key::R, 52.);
            edit(ui, "Max jobs", &mut self.jobs, "1", Key::J, 52.);
            for (which, key) in [
                (Strategy::Automatic, Key::A),
                (Strategy::First, Key::S),
                (Strategy::List, Key::B),
            ] {
                if ui
                    .selectable_label(which == self.seed_policy, which.title())
                    .on_hover_text(format!("Alt+{key:?}"))
                    .clicked()
                    || hot(ui, key)
                {
                    self.seed_policy = which;
                }
            }
        });
        if self.seed_policy == Strategy::Automatic {
            faint(
                ui,
                "Preview assigns and freezes distinct seeds. Save that plan to reuse them.",
            );
        } else {
            let (prompt, key) = if self.seed_policy == Strategy::List {
                ("One seed per task, in condition order", Key::B)
            } else {
                ("First seed for the entire plan", Key::S)
            };
            edit(ui, "Seeds", &mut self.seed, prompt, key, 320.);
        }
    }
}

pub(super) fn edit(ui: &mut Ui, title: &str, value: &mut String, hint: &str, key: Key, width: f32) {
    ui.horizontal(|ui| {
        ui.label(title);
        let r = ui.add(
            TextEdit::singleline(value)
                .margin(5)
                .desired_width(width)
                .hint_text(hint),
        );
        if hot(ui, key) {
            r.request_focus()
        }
        r.on_hover_text(format!("Alt+{key:?}"));
    });
}

impl Workspace {
    pub(super) fn defaults(&mut self, root: &Path, config: &run::Config) {
        self.paths.input = config.input.clone();
        self.paths.coords = config.coords.clone();
        self.paths.solver = config.exe.clone();
        self.form.optimized = config.optimized;
        self.paths.folder = display(&default_output(root, "experiment"));
        self.paths.save = display(&root.join("plan.json"));
        self.paths.export = display(&default_output(root, "comparison"));
    }
    pub(super) fn design(&mut self, ui: &mut Ui, ctx: &Context) {
        ui.add_space(5.);
        ui.horizontal(|ui| {
            kicker(ui, "Open a design, plan or existing run");
            right(ui, |ui| {
                if ui.button("Open   Alt+O").clicked() || hot(ui, Key::O) {
                    self.open(ctx);
                }
            });
        });
        self.path(
            ui,
            Location::Open,
            "Plan or folder",
            "Design JSON, frozen plan JSON or experiment directory",
            Key::P,
        );
        ui.add_space(6.);
        ui.separator();
        ui.horizontal(|ui|{
            kicker(ui,"New scan from a saved model");
            right(ui,|ui|{
                if ui.button("Read model   Alt+L").clicked()||hot(ui,Key::L){
                    let path=PathBuf::from(&self.paths.input);
                    let coordinates=(!self.paths.coords.is_empty()).then(||PathBuf::from(&self.paths.coords));
                    let profile=self.form.optimized;
                    self.start(Task::start(ctx,"Reading model",move |_| {
                        let model=if is(&path,"json"){
                            if coordinates.is_some() || profile{return Err("A model snapshot includes its profile and coordinates. Clear these options first.".into());}
                            ModelProject::open(&path)?
                        }else{ModelProject::capture(&path,coordinates.as_deref(),profile)?};
                        Ok(Event::Fields(Box::new(Source::new(model)?)))
                    }));
                }
                if ui.checkbox(&mut self.form.optimized,"Optimized profile").changed(){self.form.source=None}
            })
        });
        let change = self.path(
            ui,
            Location::Input,
            "Model",
            "Saved .inp or model snapshot",
            Key::I,
        );
        if self.path(
            ui,
            Location::Coordinates,
            "Coordinates",
            "Optional saved initial coordinates",
            Key::C,
        ) || change
        {
            self.form.source = None
        }
        if self.form.source.is_some() {
            ui.add_space(5.);
            inset(ui).show(ui, |ui| {
                ui.set_width(ui.available_width());
                self.form.controls(ui);
            });
            ui.add_space(8.);
            ui.horizontal_wrapped(|ui|{
                if (ui.add(primary("Preview   F8")).clicked()||pressed(ui,Key::F8))&&!self.busy(){
                    match self.form.settings(){
                        Ok(settings)=>{
                            let model=self.form.source.as_ref().unwrap().model.clone();
                            self.start(Task::start(ctx,"Checking conditions", move |_|{
                                Ok(Event::Plan(Arc::new(Plan::from_model(model,&settings)?)))
                            }));
                        }
                        Err(e)=>self.error=e,
                    }
                }
                faint(ui,"The original value identifies the baseline. Use a design JSON for multi-field edits.");
            });
        } else {
            ui.add_space(16.);
            inset(ui).show(ui,|ui|{
                heading(ui,"Compare conditions","Read a model to see available parameters and count columns.");
                ui.label("1    Include the original parameter value exactly once.");
                ui.label("2    Choose independent replicas and review each seed before starting.");
                ui.label("3    Reopen the experiment folder to recover work or compare groups.");
                ui.add_space(8.);
                faint(ui,"Each condition starts from the same saved snapshot. A preview runs no simulations.");
            });
        }
    }

    pub(super) fn preview(&mut self, ui: &mut Ui, ctx: &Context, allow_start: bool) {
        let plan = self.plan.clone().unwrap();
        let groups = plan.conditions();
        let base = &groups[plan.baseline()];
        ui.horizontal_wrapped(|ui| {
            heading(
                ui,
                &format!(
                    "{} conditions   /   {} tasks",
                    groups.len(),
                    groups.len() * base.seeds.len()
                ),
                "",
            );
            ui.separator();
            ui.strong(format!(
                "{}   ·   step {}   ·   up to {} serial jobs",
                plan.column(),
                plan.until(),
                plan.jobs()
            ));
        });
        faint(
            ui,
            format!(
                "{}    /    Coordinates: {}    /    {}    /    Each condition uses the frozen source",
                base.model.input(),
                base.model.coordinates().unwrap_or("automatic placement"),
                if base.model.optimized() {
                    "Optimized"
                } else {
                    "Original profile"
                }
            ),
        );
        ui.add_space(5.);
        inset(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ScrollArea::both()
                .id_salt("condition-preview")
                .max_height(215.)
                .show(ui, |ui| {
                    egui::Grid::new("study-map")
                        .striped(true)
                        .spacing(vec2(28., 16.))
                        .min_col_width(95.)
                        .show(ui, |ui| {
                            for s in ["Condition", "Changes from baseline", "Task  /  seed"] {
                                kicker(ui, s);
                            }
                            ui.end_row();
                            for (i, g) in groups.iter().enumerate() {
                                ui.label(RichText::new(&g.name).strong().color(
                                    if i == plan.baseline() {
                                        accent(ui)
                                    } else {
                                        ink(ui)
                                    },
                                ));
                                let edits = if i == plan.baseline() {
                                    "Baseline   ·   original input".to_string()
                                } else {
                                    g.changes
                                        .iter()
                                        .map(|c| {
                                            format!(
                                                "{}   {} to {} {}",
                                                c.field,
                                                c.before,
                                                c.value,
                                                c.unit.unwrap_or("(unit unknown)")
                                            )
                                        })
                                        .collect::<Vec<_>>()
                                        .join("\n")
                                };
                                let scope = g
                                    .changes
                                    .iter()
                                    .map(|c| {
                                        format!(
                                            "{}:{}    {}",
                                            c.file,
                                            c.line,
                                            c.reaction.as_ref().unwrap_or(&c.section)
                                        )
                                    })
                                    .collect::<Vec<_>>()
                                    .join("\n");
                                let response = ui.add(egui::Label::new(edits).extend());
                                if !scope.is_empty() {
                                    response.on_hover_text(scope);
                                }
                                let mut pairs = String::new();
                                let mut paths = vec![];
                                for (j, seed) in g.seeds.iter().enumerate() {
                                    if j > 0 {
                                        pairs.push_str(if j.is_multiple_of(3) {
                                            "\n"
                                        } else {
                                            "     "
                                        });
                                    }
                                    let id = Plan::task_id(i, j);
                                    let actual = if *seed == 0 { " (effective 4357)" } else { "" };
                                    pairs.push_str(&format!("{id} / {seed}{actual}"));
                                    paths.push(format!("tasks/{id}/attempt-1/{}", j + 1));
                                }
                                ui.add(egui::Label::new(RichText::new(pairs).monospace()).extend())
                                    .on_hover_text(paths.join("\n"));
                                ui.end_row();
                            }
                        });
                });
        });
        ui.add_space(5.);
        self.path(ui, Location::Save, "Plan copy", "Fresh file name", Key::P);
        ui.horizontal_wrapped(|ui| {
            if ui.button("Save plan   Ctrl+S").clicked() || shortcut(ui, Key::S) {
                let path = PathBuf::from(&self.paths.save);
                let copy = plan.clone();
                self.start(Task::start(ctx, "Saving plan", move |_| {
                    copy.save(&path)?;
                    Ok(Event::Saved(display(&path)))
                }));
            }
            faint(
                ui,
                "Run also writes plan.json inside the new experiment folder.",
            );
        });
        if self.root.is_some() {
            faint(
                ui,
                "This plan is already running or saved. Open Tasks to resume, retry or replay without changing the sample.",
            );
            return;
        }
        ui.separator();
        self.path(
            ui,
            Location::Destination,
            "New folder",
            "Choose a new experiment root",
            Key::U,
        );
        self.path(
            ui,
            Location::Solver,
            "Serial program",
            "Installed groove executable",
            Key::X,
        );
        ui.horizontal_wrapped(|ui| {
            let ready = allow_start && !self.busy();
            if ready && (ui.add(primary("Run   F9")).clicked() || pressed(ui, Key::F9)) {
                self.execute(ctx, Action::Run)
            }
            edit(
                ui,
                "Optional first stop",
                &mut self.initial,
                "End step",
                Key::H,
                95.,
            );
            faint(
                ui,
                "Set an earlier absolute step only to create partial runs.",
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn change_list_and_seeds_round_trip() {
        let model = nerdss_rs::workflow::example_project().unwrap();
        let mut form = Form::default();
        form.use_source(Box::new(Source::new(model).unwrap()));
        let src = form.source.as_ref().unwrap();
        form.parameter = src
            .choices
            .iter()
            .position(|f| f.field == "offRatekb")
            .unwrap();
        form.values = "500000000, 1000000000, 1500000000".into();
        form.names = "low,baseline,high".into();
        form.seed_policy = Strategy::List;
        form.seed = "123,124,125,126,127,128,129,130,131".into();
        let plan = Plan::from_model(src.model.clone(), &form.settings().unwrap()).unwrap();
        assert_eq!(plan.conditions()[2].seeds, [129, 130, 131]);
        assert_eq!(plan.baseline(), 1);
        form.values = "not a number".into();
        assert!(form.settings().is_err());
    }
}
