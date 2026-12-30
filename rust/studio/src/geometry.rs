//! Inspect a local template in the editor. Never infer a simulated pose or a reaction.
use crate::{
    task::{Result, Task},
    theme::*,
    trajectory::Camera,
};
use eframe::egui::{
    self, Align2, Color32, FontId, Key, RichText, ScrollArea, Sense, Stroke, Ui, vec2,
};
use nerdss_rs::{ModelProject, editor::Geometry};
use std::path::PathBuf;

pub enum Action {
    Edit(String),
    Template(String),
}

#[derive(Default)]
pub struct Inspector {
    reading: Option<Task<Vec<Geometry>>>,
    loaded: Option<Result<Vec<Geometry>>>,
    kind: usize,
    selected: usize,
    camera: Camera,
}

fn length(p: [f64; 3]) -> f64 {
    p[0].hypot(p[1]).hypot(p[2])
}
fn fit(template: &Geometry) -> Camera {
    let mut low = [0.0_f64; 3];
    let mut high = low;
    for site in &template.sites {
        for i in 0..3 {
            low[i] = low[i].min(site.offset[i]);
            high[i] = high[i].max(site.offset[i]);
        }
    }
    let span = length(std::array::from_fn(|i| high[i] - low[i]));
    Camera {
        focus: std::array::from_fn(|i| (high[i] + low[i]) / 2.),
        span: if span > 0. { span * 1.45 } else { 1. },
        ..Default::default()
    }
}

impl Inspector {
    pub fn load(
        ctx: &egui::Context,
        path: PathBuf,
        text: String,
        optimized: bool,
        mol: bool,
    ) -> Self {
        let task = Task::start(ctx, "Reading template geometry", move |_| {
            if mol {
                return Geometry::from_mol(&text).map(|t| vec![t]);
            }
            let project = ModelProject::from_draft(&path, text, None, optimized)?;
            Ok(project.geometry().to_vec())
        });
        Self {
            reading: Some(task),
            ..Default::default()
        }
    }
    /// A display probe must wait for the inspector's actual data.
    pub fn frame(&self) -> Option<Result<String>> {
        Some(match self.loaded.as_ref()? {
            Ok(data) if !data.is_empty() => Ok(format!(
                "{} • {} templates • {} sites",
                self.label(),
                data.len(),
                data.iter().map(|g| g.sites.len()).sum::<usize>()
            )),
            Ok(_) => Err("Input has no templates".into()),
            Err(err) => Err(err.clone()),
        })
    }
    pub fn label(&self) -> String {
        match &self.loaded {
            Some(Ok(data)) => data
                .get(self.kind)
                .and_then(|t| t.sites.get(self.selected))
                .map(|s| format!("Geometry | Site {}", s.name))
                .unwrap_or_else(|| "Geometry".into()),
            Some(Err(_)) => "Geometry | Input error".into(),
            None => "Reading geometry".into(),
        }
    }
    pub fn show(&mut self, ui: &mut Ui) -> Option<Action> {
        if let Some(result) = self.reading.as_ref().and_then(Task::poll) {
            if let Ok(data) = &result
                && let Some(template) = data.first()
            {
                self.camera = fit(template);
            }
            self.reading = None;
            self.loaded = Some(result);
            ui.ctx().request_repaint();
        }
        let Some(result) = &self.loaded else {
            ui.spinner();
            return None;
        };
        let data = match result {
            Err(e) => {
                ui.colored_label(warn(ui), e);
                faint(
                    ui,
                    "Review the source or check the input, then reopen Geometry.",
                );
                return None;
            }
            Ok(data) if data.is_empty() => {
                ui.label("No templates in this model.");
                return None;
            }
            Ok(data) => data,
        };
        ui.add_space(8.);
        ui.horizontal_wrapped(|ui| {
            kicker(ui, "Local geometry");
            egui::ComboBox::from_id_salt("template-kind")
                .selected_text(&data[self.kind].name)
                .show_ui(ui, |ui| {
                    for (i, t) in data.iter().enumerate() {
                        if ui.selectable_value(&mut self.kind, i, &t.name).changed() {
                            self.selected = 0;
                            self.camera = fit(t);
                        }
                    }
                });
            let t = &data[self.kind];
            if t.file.is_some() {
                ui.label(format!("{} copies", t.copies));
            }
            ui.label(format!(
                "{} sites   ·   {} template bonds",
                t.sites.len(),
                t.bonds.len()
            ));
            right(ui, |ui| {
                if ui.button("Fit view").clicked() || hot(ui, Key::F) {
                    self.camera = fit(t);
                }
                if ui
                    .button("XY")
                    .on_hover_text("Look along the Z axis")
                    .clicked()
                {
                    self.camera.az = 0.;
                    self.camera.el = 0.;
                }
            });
        });
        ui.add_space(6.);
        let template = &data[self.kind];
        let height = ui.available_height().max(190.);
        let side = (ui.available_width() * 0.31).clamp(196., 285.);
        let width = (ui.available_width() - side - ui.spacing().item_spacing.x).max(145.);
        let mut action = None;
        ui.horizontal_top(|ui|{
            ui.allocate_ui_with_layout(vec2(width,height),egui::Layout::top_down(egui::Align::Min),|ui|{
                ui.set_max_width(width);
                diagram(ui,template,&mut self.selected,&mut self.camera,vec2(width,(height-53.).max(125.)));
                faint(ui,"Drag to rotate   ·   Right drag to pan   ·   Scroll to zoom   ·   Double-click to fit");
                faint(ui,"COM-relative offsets in nm. Dashed guides show offsets. Solid lines show template bonds.");
            });
            ui.allocate_ui_with_layout(vec2(side,height),egui::Layout::top_down(egui::Align::Min),|ui|{
                ui.set_max_width(side);
                ScrollArea::vertical().id_salt("geometry-fields").max_height(height).show(ui,|ui|{
                    kicker(ui,"Template sites");
                    let s=&template.sites[self.selected];
                    ui.label(RichText::new(&s.name).strong().size(20.).color(ink(ui)));
                    faint(ui,format!("Distance to COM   {:.6} nm",length(s.offset)));
                    inset(ui).show(ui,|ui|{
                        ui.set_width(ui.available_width());
                        for (axis,x) in ["X","Y","Z"].iter().zip(s.offset) {
                            ui.monospace(format!("{axis}   {x:>12.6} nm")).on_hover_text(x.to_string());
                        }
                    });
                    if s.states.is_empty(){faint(ui,"No state labels");}else{ui.label(format!("States   {}",s.states.join("  /  ")));}
                    if let Some(file)=&template.file{
                        if ui.add(primary("Open template")).clicked() || hot(ui,Key::E) {
                            action=Some(Action::Template(file.clone()));
                        }
                        ellipsis(ui,file);
                    }else if ui.add(primary("Edit selected offset")).clicked() || hot(ui,Key::E) {
                        action=Some(Action::Edit(s.name.clone()));
                    }
                    ui.add_space(8.);
                    ui.separator();
                    kicker(ui,"Select a site");
                    for (i,site) in template.sites.iter().enumerate(){
                        if ui.selectable_value(&mut self.selected,i,format!("{:>2}    {}",i+1,site.name)).changed(){
                            ui.ctx().request_repaint();
                        }
                    }
                });
            });
        });
        action
    }
}

fn diagram(ui: &mut Ui, t: &Geometry, selected: &mut usize, cam: &mut Camera, size: egui::Vec2) {
    let (rect, r) = ui.allocate_exact_size(size, Sense::click_and_drag());
    cam.gestures(ui, &r);
    if r.double_clicked() {
        *cam = fit(t);
    }
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 6., Color32::from_rgb(17, 35, 51));
    let proj = cam.project(size.x.round() as usize, size.y.round() as usize);
    let points = std::iter::once([0.; 3])
        .chain(t.sites.iter().map(|s| s.offset))
        .map(|xyz| {
            let [x, y, z] = proj.at(xyz);
            (rect.min + vec2(x as f32, y as f32), z)
        })
        .collect::<Vec<_>>();
    let mut order = (0..points.len()).collect::<Vec<_>>();
    order.sort_by(|&a, &b| points[a].1.total_cmp(&points[b].1));
    let com = points[0].0;
    for &[a, b] in &t.bonds {
        p.line_segment(
            [points[a].0, points[b].0],
            Stroke::new(3., Color32::from_gray(206)),
        );
    }
    let hit = r.hover_pos().and_then(|cursor| {
        order
            .iter()
            .rev()
            .copied()
            .find(|&i| i > 0 && points[i].0.distance(cursor) < 16.)
    });
    if let Some(i) = hit {
        if r.clicked() {
            *selected = i - 1;
        }
        r.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    let light = Color32::from_rgb(198, 219, 228);
    let amber = Color32::from_rgb(255, 193, 95);
    for (i, point) in points.iter().enumerate().skip(1) {
        if !t.bonds.contains(&[0, i]) && !t.bonds.contains(&[i, 0]) {
            let delta = point.0 - com;
            let steps = (delta.length() / 9.).min(220.) as u32;
            for j in 0..steps {
                let pos = com + delta * (j as f32 / steps as f32);
                p.line_segment(
                    [pos, pos + delta * (0.45 / steps as f32)],
                    Stroke::new(
                        1.5,
                        if i == *selected + 1 {
                            amber
                        } else {
                            Color32::from_rgb(89, 127, 147)
                        },
                    ),
                );
            }
        }
    }
    for i in order {
        let (center, _) = points[i];
        let (color, rad, label) = if i == 0 {
            (light, 12., "COM")
        } else {
            (
                if i == *selected + 1 { amber } else { MINT },
                9.,
                t.sites[i - 1].name.as_str(),
            )
        };
        if hit == Some(i) || i == *selected + 1 {
            p.circle_stroke(center, rad + 5., Stroke::new(1.5, color));
        }
        p.circle_filled(center, rad, color);
        p.circle_filled(
            center + vec2(-2.4, -3.),
            rad * 0.34,
            Color32::from_white_alpha(105),
        );
        let offset = if i == 0 {
            vec2(0., 22.)
        } else {
            vec2(0., -26.)
        };
        p.text(
            center + offset,
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(15.),
            color,
        );
    }
    let origin = rect.left_top() + vec2(46., 46.);
    for (k, (axis, color)) in [
        ("X", amber),
        ("Y", MINT),
        ("Z", Color32::from_rgb(134, 177, 255)),
    ]
    .into_iter()
    .enumerate()
    {
        let dir = vec2(proj.basis[0][k] as f32, proj.basis[1][k] as f32);
        p.line_segment([origin, origin + dir * 25.], Stroke::new(1.5, color));
        p.text(
            origin + dir * 35.,
            Align2::CENTER_CENTER,
            axis,
            FontId::monospace(11.),
            color,
        );
    }
    let (nm, fraction) = cam.bar();
    let start = rect.left_bottom() + vec2(20., -20.);
    let end = start + vec2(size.min_elem() * fraction as f32, 0.);
    p.line_segment([start, end], Stroke::new(2., light));
    p.text(
        end + vec2(8., 0.),
        Align2::LEFT_CENTER,
        format!("{nm:.4} nm"),
        FontId::monospace(12.),
        light,
    );
}
