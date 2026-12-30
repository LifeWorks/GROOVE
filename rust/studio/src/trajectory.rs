//! Native inspection of recorded simulation frames. All I/O, rendering
//! and figure writing run off the egui event loop.
mod controls;
mod export;
mod links;
mod pane;
mod raster;
mod scene;
pub(crate) use scene::Camera;
mod study;
#[cfg(test)]
mod tests;

use crate::{
    Page, Studio,
    project::{Target, default_output, display, filename},
    task::{Result, Task},
    theme::*,
};
use eframe::egui::{self, Color32, Context, Key, RichText, Ui, vec2};
use export::{Export, Rows};
use nerdss_rs::analysis::motion::Format;
use scene::{Filter, Scene};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};
pub(crate) use study::Request;
use study::{Observation, Study};

pub const HELP: &str =
    "Open saved PDB or XYZ frames. Select a recorded run or choose a trajectory file.";
type Opened = (Study, Observation);
#[derive(Default)]
pub struct Viewer {
    request: Request,
    loading: Option<Task<Opened>>,
    session: Option<Session>,
    writing: Option<Task<Saved>>,
    pub folder: String,
    pub error: String,
    saved: Option<Saved>,
}

struct Saved {
    draw: Draw,
    rows: Rows,
    pixels: usize,
    message: String,
}

#[derive(Clone, PartialEq)]
struct Draw {
    at: usize,
    scene: Scene,
    size: [usize; 2],
}
struct Presented {
    request: Draw,
    image: raster::Picture,
    texture: egui::TextureHandle,
}
struct Session {
    study: Arc<Study>,
    obs: Arc<Observation>,
    at: usize,
    cache: VecDeque<(usize, Arc<Observation>)>,
    pending: Option<(usize, Task<Observation>)>,
    drawing: Option<(Draw, Task<raster::Picture>)>,
    screen: Option<Presented>,
    scene: Scene,
    fps: f32,
    playing: bool,
    repeat: bool,
    deadline: Instant,
    column: usize,
    series: Vec<egui_plot::PlotPoint>,
    scope: Rows,
    pixels: usize,
    tab: Tab,
    scrub: Option<usize>,
}
#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Display,
    Inspect,
    Save,
}

fn name(f: Format) -> &'static str {
    match f {
        Format::Pdb => "PDB",
        Format::Xyz => "XYZ",
    }
}
impl Viewer {
    pub fn busy(&self) -> bool {
        self.writing.is_some()
    }
    pub fn cancel(&mut self) -> bool {
        if self.loading.take().is_some() {
            self.error = "Trajectory loading cancelled. Reopen a run or refresh.".into();
            return true;
        }
        if let Some(s) = self.session.as_mut() {
            if s.pending.take().is_some() || s.playing {
                s.playing = false;
                s.scrub = None;
                return true;
            }
            if s.scene.selected.take().is_some() {
                return true;
            }
        }
        false
    }
    pub fn label(&self) -> String {
        if self.loading.is_some() {
            return "3D | Opening".into();
        }
        if self.writing.is_some() {
            return "3D | Exporting".into();
        }
        if !self.error.is_empty() {
            return "3D | Check input".into();
        }
        if let Some(s) = &self.session {
            let state = if s.playing {
                "Playing"
            } else if s.ready() {
                "Ready"
            } else {
                "Loading"
            };
            let extra = if let Some(i) = s.scene.selected {
                format!(" | Row {}", i + 1)
            } else {
                String::new()
            };
            let exported = if s.ready()
                && self.saved.as_ref().is_some_and(|v| {
                    s.scope == v.rows
                        && s.pixels == v.pixels
                        && s.screen.as_ref().is_some_and(|p| p.request == v.draw)
                }) {
                " | Exported"
            } else {
                ""
            };
            return format!(
                "3D | {} | Step {} | {state}{extra}{exported}",
                name(s.study.format),
                s.obs.frame.step
            );
        }
        "3D | Choose a trajectory".into()
    }
    pub fn open(&mut self, ctx: &Context, req: Request) {
        if self.busy() {
            return;
        }
        self.request = req.clone();
        self.session = None;
        self.error.clear();
        self.saved = None;
        self.loading = Some(Task::start(ctx, "Indexing saved trajectory", move |stop| {
            let study = Study::open(&req, stop)?;
            let first = study.read(study.initial, stop)?;
            Ok((study, first))
        }));
    }
    pub fn reload(&mut self, ctx: &Context) {
        if !self.request.path.as_os_str().is_empty() {
            self.open(ctx, self.request.clone())
        }
    }
    pub fn poll(&mut self, ctx: &Context, visible: bool) -> Option<Result<String>> {
        if let Some(result) = self.writing.as_ref().and_then(Task::poll) {
            self.writing = None;
            return Some(match result {
                Ok(saved) => {
                    let msg = saved.message.clone();
                    self.saved = Some(saved);
                    self.folder = display(&crate::figure::next_folder(Path::new(&self.folder)));
                    Ok(msg)
                }
                Err(e) => {
                    self.error = e.clone();
                    Err(e)
                }
            });
        }
        if let Some(result) = self.loading.as_ref().and_then(Task::poll) {
            self.loading = None;
            match result {
                Ok((study, obs)) => {
                    if self.folder.is_empty() {
                        self.folder = display(&default_output(&study.root, "frame"))
                    }
                    let info = format!(
                        "{}   ·   {} {} frame{}   ·   {} segment{}",
                        filename(&study.root),
                        study.items.len(),
                        name(study.format),
                        plural(study.items.len()),
                        study.parts(),
                        plural(study.parts())
                    );
                    self.session = Some(Session::new(study, obs));
                    return Some(Ok(info));
                }
                Err(e) => {
                    self.error = e.clone();
                    return Some(Err(e));
                }
            }
        }
        if let Some(s) = &mut self.session {
            if !visible {
                s.playing = false
            }
            if let Err(e) = s.poll(ctx) {
                self.error = e.clone();
                s.playing = false;
                return Some(Err(e));
            }
        }
        None
    }
    pub fn save(&mut self, ctx: &Context) {
        if self.busy() {
            return;
        }
        let Some(s) = &mut self.session else { return };
        s.playing = false;
        if !s.ready() {
            self.error = "Wait for the selected frame to finish drawing.".into();
            return;
        }
        let [w, h] = s.screen.as_ref().unwrap().image.size;
        let package = Export::new(s.scope, s.pixels, w as f32 / h as f32, &s.study.items[s.at]);
        let obs = s.obs.clone();
        let draw = s.screen.as_ref().unwrap().request.clone();
        let folder = PathBuf::from(&self.folder);
        self.error.clear();
        self.writing = Some(Task::start(ctx, "Exporting frame", move |stop| {
            let message = package.write(&folder, &obs, &draw.scene, stop)?;
            Ok(Saved {
                draw,
                rows: package.rows,
                pixels: package.width,
                message,
            })
        }));
    }
}

impl Session {
    fn new(study: Study, obs: Observation) -> Self {
        let mut scene = Scene::default();
        scene.include(&obs.frame);
        scene.camera.fit(&obs.frame);
        let mut session = Self {
            at: study.initial,
            study: Arc::new(study),
            obs: Arc::new(obs),
            cache: VecDeque::new(),
            pending: None,
            drawing: None,
            screen: None,
            scene,
            fps: 5.,
            playing: false,
            repeat: false,
            deadline: Instant::now(),
            column: 0,
            series: Vec::new(),
            scope: Rows::Visible,
            pixels: 2400,
            tab: Tab::Display,
            scrub: None,
        };
        session.trace();
        session
    }
    fn ready(&self) -> bool {
        self.pending.is_none()
            && self.drawing.is_none()
            && self
                .screen
                .as_ref()
                .is_some_and(|p| p.request.at == self.at && p.request.scene == self.scene)
    }
    fn trace(&mut self) {
        let t = &self.study.counts;
        self.series.clear();
        if let Some(values) = t.columns.get(self.column) {
            // Keep both extremes in each display bin, in observation order.
            // Row selection always uses the unmodified table.
            let stride = t.times.len().div_ceil(1800).max(1);
            for (bin, ys) in values.chunks(stride).enumerate() {
                let first = bin * stride;
                let mut lo = 0;
                let mut hi = 0;
                for (i, y) in ys.iter().enumerate() {
                    if *y < ys[lo] {
                        lo = i
                    }
                    if *y > ys[hi] {
                        hi = i
                    }
                }
                let mut order = [0, lo, hi, ys.len() - 1];
                order.sort_unstable();
                let mut last = None;
                for k in order {
                    if last != Some(k) {
                        self.series.push(egui_plot::PlotPoint::new(
                            t.times[first + k] * 1e6,
                            ys[k] as f64,
                        ))
                    }
                    last = Some(k);
                }
            }
        }
    }
    fn present(&mut self, index: usize, row: Arc<Observation>) {
        self.scene.selected = None;
        self.scene.include(&row.frame);
        self.cache
            .push_front((self.at, std::mem::replace(&mut self.obs, row)));
        self.cache.truncate(2);
        self.at = index;
        self.screen = None;
        self.drawing = None;
        self.scrub = None;
    }
    fn seek(&mut self, ctx: &Context, target: usize) {
        if self.pending.as_ref().is_some_and(|(n, _)| *n == target) {
            return;
        }
        self.pending = None;
        if target == self.at {
            self.scrub = None;
            return;
        }
        if let Some(place) = self.cache.iter().position(|(i, _)| *i == target) {
            let (_, entry) = self.cache.remove(place).unwrap();
            self.present(target, entry);
        } else {
            let study = self.study.clone();
            self.pending = Some((
                target,
                Task::start(ctx, "Reading saved frame", move |stop| {
                    study.read(target, stop)
                }),
            ));
        }
        ctx.request_repaint();
    }
    fn play(&mut self, ctx: &Context) {
        self.playing = !self.playing;
        if self.playing {
            if self.at + 1 >= self.study.items.len() {
                self.seek(ctx, 0)
            }
            self.deadline = Instant::now() + Duration::from_secs_f32(1. / self.fps);
            ctx.request_repaint();
        }
    }
    fn poll(&mut self, ctx: &Context) -> Result<()> {
        if let Some((index, t)) = &self.pending
            && let Some(result) = t.poll()
        {
            let index = *index;
            self.pending = None;
            self.scrub = None;
            self.present(index, Arc::new(result?));
        }
        if let Some((req, t)) = &self.drawing
            && let Some(result) = t.poll()
        {
            let request = req.clone();
            self.drawing = None;
            let mut image = result?;
            let data = egui::ColorImage::from_rgba_unmultiplied(image.size, &image.rgba);
            image.rgba = Vec::new();
            let texture = ctx.load_texture("Trajectory frame", data, egui::TextureOptions::LINEAR);
            self.screen = Some(Presented {
                request,
                image,
                texture,
            });
        }
        if self.playing && self.ready() {
            let now = Instant::now();
            if now >= self.deadline {
                if self.at + 1 < self.study.items.len() {
                    self.seek(ctx, self.at + 1)
                } else if self.repeat {
                    self.seek(ctx, 0)
                } else {
                    self.playing = false;
                }
                self.deadline = now + Duration::from_secs_f32(1. / self.fps);
            }
            if self.playing {
                ctx.request_repaint_after(self.deadline.saturating_duration_since(now));
            }
        }
        Ok(())
    }
    fn draw(&mut self, ctx: &Context, size: [usize; 2]) {
        let request = Draw {
            at: self.at,
            scene: self.scene.clone(),
            size,
        };
        if self.drawing.is_some() || self.screen.as_ref().is_some_and(|p| p.request == request) {
            return;
        }
        let obs = self.obs.clone();
        let scene = request.scene.clone();
        self.drawing = Some((
            request,
            Task::start(ctx, "Drawing 3D frame", move |stop| {
                raster::render(&obs, &scene, size, stop)
            }),
        ));
    }
}

impl Studio {
    pub fn open_trajectory(&mut self, ctx: &Context) {
        self.page = Page::Trajectory;
        if let Some(r) = self
            .project
            .as_ref()
            .and_then(|p| p.records.get(self.selected))
        {
            if self.viewer.request.path != r.run.path {
                self.viewer.configure(ctx, r.run.path.clone())
            }
        } else if self.viewer.request.path.as_os_str().is_empty()
            && let Some(p) = &self.project
            && (p.root.join("trajectory.xyz").is_file() || p.root.join("PDB").is_dir())
        {
            self.viewer.configure(ctx, p.root.clone())
        }
    }
    pub fn trajectory_page(&mut self, ui: &mut Ui) {
        if let Some(kind) = self.viewer.show(ui) {
            let req = &self.viewer.request;
            let path = match kind {
                Target::FrameOut => PathBuf::from(&self.viewer.folder),
                Target::FrameModel => req
                    .model
                    .clone()
                    .or_else(|| self.editor.as_ref().map(|e| e.path.clone()))
                    .unwrap_or_else(|| self.root()),
                _ if !req.path.as_os_str().is_empty() => req.path.clone(),
                _ => self.root(),
            };
            self.choose(ui.ctx(), kind, path)
        }
    }
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// Human-readable label only. Exports retain the original f64 values.
fn time_string(v: f64) -> String {
    if v != 0. && !(0.0001..1e6).contains(&v.abs()) {
        format!("{v:.5e}")
    } else {
        format!("{v:.9}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}
