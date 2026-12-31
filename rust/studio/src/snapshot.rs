//! Explicit snapshot operations. Loading JSON only reads. Extracting needs a new directory.
use crate::{
    Loaded, Studio,
    project::{Project, Target, display, filename},
    task::Task,
    theme::*,
};
use eframe::egui::{self, Context, Key, ScrollArea, TextEdit, Ui, vec2};
use nerdss_rs::ModelProject;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

enum Direction {
    Save {
        input: String,
        optimized: bool,
    },
    Restore {
        model: Arc<ModelProject>,
        example: bool,
    },
}
pub struct Dialog {
    source: PathBuf,
    direction: Direction,
    pub destination: String,
    pub centers: String,
    writing: Option<Task<Finished>>,
    error: String,
}
enum Finished {
    Saved(PathBuf),
    Open(Box<Project>),
}
enum Choice {
    Dismiss,
    Pick(Target, PathBuf),
    Submit,
}

impl Dialog {
    pub fn saving(source: PathBuf, input: String, optimized: bool, centers: String) -> Self {
        Self {
            destination: display(&source.with_extension("groove.json")),
            source,
            centers,
            direction: Direction::Save { input, optimized },
            writing: None,
            error: String::new(),
        }
    }
    pub fn restoring(source: PathBuf, project: ModelProject) -> Self {
        let stem = source.file_stem().unwrap_or_default().to_string_lossy();
        let target =
            source.with_file_name(format!("{}-restored", stem.trim_end_matches(".groove")));
        Self {
            destination: display(&target),
            source,
            centers: String::new(),
            direction: Direction::Restore {
                model: Arc::new(project),
                example: false,
            },
            writing: None,
            error: String::new(),
        }
    }
    pub fn example() -> Result<Self, String> {
        let model = nerdss_rs::workflow::example_project()?;
        let home = std::env::home_dir().ok_or("Choose a home directory for the example.")?;
        let target = crate::project::default_output(&home, "groove-example");
        Ok(Self {
            source: home.join(model.input()),
            destination: display(&target),
            centers: String::new(),
            direction: Direction::Restore {
                model: Arc::new(model),
                example: true,
            },
            writing: None,
            error: String::new(),
        })
    }
    pub fn label(&self) -> &str {
        if let Some(job) = &self.writing {
            job.label
        } else if !self.error.is_empty() {
            "Snapshot | Check destination or input"
        } else if matches!(self.direction, Direction::Save { .. }) {
            "Save snapshot"
        } else if matches!(self.direction, Direction::Restore { example: true, .. }) {
            "Create example"
        } else {
            "Restore snapshot"
        }
    }
    fn submit(&mut self, ctx: &Context) {
        let path = PathBuf::from(&self.destination);
        if path.as_os_str().is_empty() {
            self.error = "Choose an unused destination.".into();
            return;
        }
        self.error.clear();
        self.writing = Some(match &self.direction {
            Direction::Save { input, optimized } => {
                let from = self.source.clone();
                let text = input.clone();
                let opt = *optimized;
                let coords = (!self.centers.is_empty()).then(|| PathBuf::from(&self.centers));
                Task::start(ctx, "Saving snapshot", move |_| {
                    let project = ModelProject::from_draft(&from, text, coords.as_deref(), opt)?;
                    project.save(&path)?;
                    Ok(Finished::Saved(path))
                })
            }
            Direction::Restore { model: project, .. } => {
                let project = project.clone();
                Task::start(ctx, "Restoring model", move |stop| {
                    if project
                        .files()
                        .keys()
                        .any(|f| f.eq_ignore_ascii_case(".groove-studio.json"))
                    {
                        return Err("A model member conflicts with Studio settings. Use groove model unpack in a new directory.".into());
                    }
                    let input = project.export(&path)?;
                    let mut restored = Project::open(&input, stop)?;
                    restored.coords = project.coordinates().map(|file| restored.root.join(file));
                    restored.optimized = project.optimized();
                    restored.remember(
                        restored.focus.as_deref(),
                        restored.coords.as_deref(),
                        restored.optimized,
                    )?;
                    Ok(Finished::Open(Box::new(restored)))
                })
            }
        });
    }

    fn show(&mut self, ctx: &Context) -> Option<Choice> {
        let mut action = None;
        let modal=egui::Modal::new(egui::Id::unique("model-transfer")).show(ctx,|ui|{
            ui.set_width((ctx.content_rect().width()-70.).min(575.));
            let save=matches!(self.direction,Direction::Save{..});
            let sample=matches!(self.direction,Direction::Restore{example:true,..});
            let title=if sample{"Create a working copy"}else if save{"Save model snapshot"}else{"Restore model snapshot"};
            heading(ui,title,&filename(&self.source));
            ui.add_enabled_ui(self.writing.is_none(),|ui|{
                match &self.direction{
                    Direction::Save{optimized,..}=>{
                        ui.label("Save the editor text and its referenced templates in one JSON file. Changes in this draft stay unsaved in the original input.");
                        faint(ui,if *optimized{"Input profile   ·   NERDSS 1.4"}else{"Input profile   ·   Original"});
                        ui.add_space(9.);
                        kicker(ui,"Initial coordinates   ·   optional");
                        if let Some(cmd)=choose(ui,&mut self.centers,Key::C,Target::SnapshotCenters,&self.source){
                            action=Some(cmd)
                        }
                    }
                    Direction::Restore{model,..}=>{
                        ui.horizontal_wrapped(|ui|{
                            ui.strong(model.input());
                            ui.label(if model.optimized(){"NERDSS 1.4"}else{"Original profile"});
                            ui.label(format!("Types  {}   ·   Reactions  {}   ·   Through step {}",model.geometry().len(),model.reaction_count(),model.last_iteration()));
                        });
                        inset(ui).show(ui,|ui|{
                            ui.set_width(ui.available_width());
                            ScrollArea::vertical().max_height(118.).show(ui,|ui|{
                                for name in model.files().keys(){
                                    ui.horizontal(|ui|{
                                        let kind=if name==model.input(){"Input"}else if model.coordinates()==Some(name.as_str()){"Coordinates"}else{"Template"};
                                        ui.allocate_ui(vec2(105.,21.),|ui|kicker(ui,kind));
                                        ellipsis(ui,name);
                                    });
                                }
                            });
                        });
                        if sample{
                            faint(ui,"Includes starting coordinates. Choose a new folder you can write to. After opening, press F4 to check the model.");
                        }else{
                            faint(ui,"Restore the original text files and remember the model, profile and coordinates in local Studio settings. This starts a new project.");
                        }
                    }
                }
                ui.add_space(9.);
                kicker(ui,if save{"New JSON file"}else{"New project folder"});
                if let Some(cmd)=choose(ui,&mut self.destination,Key::L,Target::SnapshotOut,&self.source){
                    action=Some(cmd);
                }
                if !self.destination.is_empty() {
                    ui.horizontal(|ui|{
                        kicker(ui,if save{"File"}else{"Folder"});
                        ellipsis(ui,filename(Path::new(&self.destination)));
                    });
                }
                faint(ui,"Existing files and folders are preserved. Use Restart to continue a saved run.");
                if !self.error.is_empty(){ui.colored_label(warn(ui),&self.error);}
                ui.add_space(8.);
                ui.horizontal(|ui|{
                    if ui.add(primary(if sample{"Create and open"}else if save{"Save snapshot"}else{"Restore and open"})).clicked()
                        ||ui.is_enabled() && ui.input(|i| i.key_pressed(Key::Enter)){
                        action=Some(Choice::Submit);
                    }
                    if ui.button("Cancel").clicked(){action=Some(Choice::Dismiss);}
                    if self.writing.is_some(){ui.spinner();ui.label(self.label());}
                });
            });
        });
        if self.writing.is_some() {
            None
        } else if modal.should_close() {
            Some(Choice::Dismiss)
        } else {
            action
        }
    }
}

fn choose(
    ui: &mut Ui,
    text: &mut String,
    key: Key,
    target: Target,
    source: &Path,
) -> Option<Choice> {
    ui.horizontal(|ui| {
        let field = ui
            .add(
                TextEdit::singleline(text)
                    .desired_width(ui.available_width() - 104.)
                    .margin(7),
            )
            .on_hover_text(text.as_str());
        if hot(ui, key) {
            field.request_focus();
        }
        if ui.button("Browse…").clicked() {
            let path = if text.is_empty() {
                source.parent().unwrap_or(Path::new(".")).to_owned()
            } else {
                PathBuf::from(text.as_str())
            };
            Some(Choice::Pick(target, path))
        } else {
            None
        }
    })
    .inner
}

impl Studio {
    pub fn snapshot_dialog(&mut self, ctx: &Context) {
        let Some(dialog) = self.transfer.as_mut() else {
            return;
        };
        if let Some(result) = dialog.writing.as_ref().and_then(Task::poll) {
            dialog.writing = None;
            match result {
                Ok(Finished::Saved(p)) => {
                    self.transfer = None;
                    self.note(format!(
                        "Saved snapshot {}   ·   Open the JSON to restore a copy.",
                        display(&p)
                    ));
                    ctx.request_repaint();
                    return;
                }
                Ok(Finished::Open(project)) => {
                    self.transfer = None;
                    self.after_load(ctx, Ok(Loaded::Workspace(*project)));
                    return;
                }
                Err(e) => dialog.error = e,
            }
        }
        match dialog.show(ctx) {
            Some(Choice::Pick(kind, path)) => self.choose(ctx, kind, path),
            Some(Choice::Dismiss) => self.transfer = None,
            Some(Choice::Submit) => dialog.submit(ctx),
            None => {}
        }
    }
}
