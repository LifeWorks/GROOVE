//! Regenerate the actual 3D viewport at figure resolution. CSV contains
//! stored coordinates, never sampled display points or projected pixels.
use super::{
    raster,
    scene::Scene,
    study::{Moment, Observation},
};
use crate::{
    canvas::{Align, Canvas, INK},
    project::display,
    task::{Result, io},
};
use eframe::egui::Color32;
use serde_json::json;
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
    sync::atomic::AtomicBool,
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Rows {
    #[default]
    Visible,
    Picked,
    Group,
    All,
}
impl Rows {
    pub fn label(self) -> &'static str {
        match self {
            Rows::Visible => "Visible",
            Rows::Picked => "Selected",
            Rows::Group => "Complex",
            Rows::All => "All",
        }
    }
}

#[derive(Clone)]
pub struct Export {
    pub rows: Rows,
    pub width: usize,
    pub aspect: f32,
    pub us: Option<f64>,
    pub part: usize,
}
impl Export {
    pub fn new(rows: Rows, width: usize, aspect: f32, stamp: &Moment) -> Self {
        Self {
            rows,
            width,
            aspect,
            us: stamp.us,
            part: stamp.part + 1,
        }
    }
    fn include(&self, scene: &Scene, obs: &Observation, i: usize) -> bool {
        match self.rows {
            Rows::All => true,
            Rows::Visible => scene.visible(obs, i),
            Rows::Picked => scene.selected == Some(i),
            Rows::Group => scene.selected.is_some_and(|s| {
                obs.details.groups[s].is_some() && obs.details.groups[s] == obs.details.groups[i]
            }),
        }
    }
    pub fn write(
        &self,
        folder: &Path,
        obs: &Observation,
        scene: &Scene,
        stop: &AtomicBool,
    ) -> Result<String> {
        if folder.as_os_str().is_empty() || folder.exists() {
            return Err("Choose a new frame folder. Existing files are preserved.".into());
        }
        let frame = &obs.frame;
        let d = &obs.details;
        let step = frame.step;
        let w = self.width;
        let h = (w as f32 / self.aspect).round() as usize;
        let mut ids = (0..frame.molecules.len())
            .filter(|&i| self.include(scene, obs, i))
            .peekable();
        if ids.peek().is_none() && self.rows != Rows::All {
            return Err("No matching molecules. Select a molecule or change the CSV scope.".into());
        }
        let picture = raster::render(obs, scene, [w, h], stop)?;
        let time = self
            .us
            .map(|v| format!("   /   {} µs", super::time_string(v)))
            .unwrap_or_default();
        let title = format!("Step {step}{time}");
        let full = 1000. * h as f32 / w as f32;
        let mut page = Canvas::new(&title, w as u32, full + 114., false, true)?;
        page.rows((w as f32 * 0.062).round() as u32, w as u32, &picture.rgba)?;
        page.text(&title, (23., 39.), 24., Align::Start, 530.);
        page.text(
            &format!(
                "Visible molecules  {}   ·   {}",
                picture.count,
                d.bond_label(scene.bonds, picture.links)
            ),
            (977., 38.),
            17.,
            Align::End,
            407.,
        );
        let bottom = full + 95.;
        let (scale, frac) = scene.camera.bar();
        let length = 1000. * w.min(h) as f32 / w as f32 * frac as f32;
        let y = bottom - 5.;
        page.path(
            &[
                (23., y - 4.),
                (23., y + 4.),
                (23., y),
                (23. + length, y),
                (23. + length, y - 4.),
                (23. + length, y + 4.),
            ],
            INK,
            1.8,
            false,
            255,
        );
        page.text(
            &format!("{} nm", super::time_string(scale)),
            (32. + length, bottom),
            16.,
            Align::Start,
            110.,
        );
        let visible: Vec<_> = scene.styles.iter().filter(|(_, s)| s.visible).collect();
        for (n, (name, s)) in visible.iter().take(5).enumerate() {
            let start = 335. + 121. * n as f32;
            let [r, g, b] = s.rgb;
            page.path(
                &[(start, y), (start + 13., y)],
                Color32::from_rgb(r, g, b),
                7.,
                false,
                255,
            );
            page.text(name, (start + 20., bottom), 16., Align::Start, 94.);
        }
        if visible.len() > 5 {
            page.text(
                &format!("+{}", visible.len() - 5),
                (987., bottom),
                14.,
                Align::End,
                48.,
            )
        }
        fs::create_dir(folder).map_err(io)?;
        page.save(&folder.join("frame"))?;
        let mut rows =
            BufWriter::new(File::create_new(folder.join("coordinates.csv")).map_err(io)?);
        writeln!(
            rows,
            "step,time_us,row,particle_id,type,group,site,x_nm,y_nm,z_nm,state"
        )
        .map_err(io)?;
        let mut selected = vec![];
        for i in ids {
            selected.push(i + 1);
            let m = &frame.molecules[i];
            let style = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
            let mut emit = |site: &str, [x, y, z]: [f64; 3]| {
                let states = if site == "COM" {
                    d.states[i].join("|")
                } else {
                    d.states[i]
                        .iter()
                        .find(|k| k.split_once('~').is_some_and(|(n, _)| n == site))
                        .cloned()
                        .unwrap_or_default()
                };
                writeln!(
                    rows,
                    "{step},{},{},{},{},{},{},{x},{y},{z},{}",
                    self.us.map(|t| t.to_string()).unwrap_or_default(),
                    i + 1,
                    d.ids[i].map(|v| v.to_string()).unwrap_or_default(),
                    style(&m.name),
                    d.groups[i].map(|v| (v + 1).to_string()).unwrap_or_default(),
                    style(site),
                    style(&states)
                )
                .map_err(io)
            };
            emit("COM", m.center)?;
            for (name, pos) in &m.sites {
                emit(name, *pos)?
            }
        }
        rows.flush().map_err(io)?;
        let cam = &scene.camera;
        let styles = scene
            .styles
            .iter()
            .map(|(k, v)| json!({"type":k,"visible":v.visible,"rgb":v.rgb,"symbol_scale":v.scale}))
            .collect::<Vec<_>>();
        let links = d
            .links
            .iter()
            .map(|edge| {
                let end =
                    |[i, s]: [usize; 2]| json!({"row":i+1,"site":frame.molecules[i].sites[s].0});
                json!({"a":end(edge.a),"b":end(edge.b),"label":edge.label})
            })
            .collect::<Vec<_>>();
        let info = json!({
            "format":1,"groove_version":env!("CARGO_PKG_VERSION"),"step":step,
            "time_us":self.us,"segment":self.part,"frame_source":obs.file,"model":obs.deck,
            "coordinate_convention":"nm from cell center","cell_nm":frame.cell.lengths,
            "sphere_nm":frame.cell.sphere_nm,"compartment_nm":frame.cell.compartment_nm,
            "data_scope":self.rows.label(),"csv_rows":selected,"row_numbers":"one-based, local to this frame",
            "selected_row":scene.selected.map(|i|i+1),"state_filter":scene.filter.label(),
            "bond_data_recorded":d.bond_data_recorded,"full_frame_bonds":links,"evidence":d.evidence,"warning":d.warning,
            "scene_pixels":[w,h],"visible":picture.count,"links_drawn":picture.links,
            "view":{"projection":"orthographic","focus_nm":cam.focus,"span_nm":cam.span,
            "pan_fraction":cam.pan,"azimuth_rad":cam.az,"elevation_rad":cam.el,
            "scale_bar_nm":scale,"light":scene.light,"species":styles,"box":scene.cell,
            "sites":scene.sites,"bonds":scene.bonds,"highlight_group":scene.highlight,
            "symbols":"display sizes only"}
        });
        let mut file = File::create_new(folder.join("view.json")).map_err(io)?;
        writeln!(file, "{info:#}").map_err(io)?;
        Ok(format!(
            "Step {step}   ·   {} molecules exported to {}",
            selected.len(),
            display(folder)
        ))
    }
}
