//! Orthographic projection in physical units. Symbol sizes are visual
//! controls, separate from coordinates and the solver's interaction radii.
use super::study::Observation;
use nerdss_rs::analysis::motion::{Cell, Frame, Point};
use std::collections::BTreeMap;
pub type Rgb = [u8; 3];

#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    pub visible: bool,
    pub rgb: Rgb,
    pub scale: f32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub enum Filter {
    #[default]
    All,
    Cluster,
    Single,
    Unknown,
    State(String),
}
impl Filter {
    pub fn label(&self) -> &str {
        match self {
            Filter::All => "All molecules",
            Filter::Cluster => "In a complex",
            Filter::Single => "Monomers",
            Filter::Unknown => "Unknown group",
            Filter::State(s) => s,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub camera: Camera,
    pub styles: BTreeMap<String, Style>,
    pub cell: bool,
    pub sites: bool,
    pub bonds: bool,
    pub light: bool,
    pub selected: Option<usize>,
    pub highlight: bool,
    pub filter: Filter,
}
impl Default for Scene {
    fn default() -> Self {
        Self {
            camera: Camera::default(),
            styles: BTreeMap::new(),
            cell: true,
            sites: true,
            bonds: true,
            light: false,
            selected: None,
            highlight: true,
            filter: Filter::All,
        }
    }
}
pub const COLORS: [Rgb; 9] = [
    [24, 185, 179],
    [242, 126, 57],
    [133, 133, 239],
    [205, 82, 137],
    [53, 145, 221],
    [168, 184, 52],
    [201, 122, 221],
    [224, 168, 52],
    [91, 194, 126],
];
impl Scene {
    pub fn include(&mut self, frame: &Frame) {
        for m in &frame.molecules {
            if !self.styles.contains_key(&m.name) {
                let rgb = COLORS[self.styles.len() % COLORS.len()];
                self.styles.insert(
                    m.name.clone(),
                    Style {
                        visible: true,
                        rgb,
                        scale: 1.,
                    },
                );
            }
        }
    }
    pub fn visible(&self, obs: &Observation, i: usize) -> bool {
        let m = &obs.frame.molecules[i];
        self.styles.get(&m.name).is_some_and(|s| s.visible)
            && match &self.filter {
                Filter::All => true,
                Filter::Cluster => obs.details.sizes[i] > 1,
                Filter::Single => obs.details.sizes[i] == 1,
                Filter::Unknown => obs.details.sizes[i] == 0,
                Filter::State(v) => obs.details.states[i].contains(v),
            }
    }
    pub fn marked(&self, obs: &Observation, i: usize) -> bool {
        self.selected.is_some_and(|s| {
            s == i
                || self.highlight
                    && obs.details.groups[s].is_some()
                    && obs.details.groups[s] == obs.details.groups[i]
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    pub az: f64,
    pub el: f64,
    pub focus: Point,
    /// Physical length of the shorter viewport side, in nm.
    pub span: f64,
    pub pan: [f64; 2],
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            az: 0.53,
            el: 0.38,
            focus: [0.; 3],
            span: 1.,
            pan: [0.; 2],
        }
    }
}
fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub struct Projector {
    pub basis: [Point; 3],
    pub scale: f64,
    origin: Point,
    focus: Point,
}
impl Projector {
    pub fn at(&self, p: Point) -> Point {
        let v = std::array::from_fn(|j| p[j] - self.focus[j]);
        std::array::from_fn(|j| self.origin[j] + dot(v, self.basis[j]) * self.scale)
    }
}
impl Camera {
    pub fn fit_cell(&mut self, cell: Cell) {
        self.pan = [0.; 2];
        self.focus = [0.; 3];
        self.span = cell
            .sphere_nm
            .map_or_else(
                || dot(cell.lengths, cell.lengths).sqrt() * 1.07,
                |r| 2.4 * r,
            )
            .max(1e-9);
    }
    pub fn fit(&mut self, f: &Frame) {
        self.fit_where(f, |_| true);
    }
    pub fn fit_where(&mut self, f: &Frame, visible: impl Fn(usize) -> bool) {
        self.fit_cell(f.cell);
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for (row, m) in f.molecules.iter().enumerate() {
            if !visible(row) {
                continue;
            }
            for p in std::iter::once(m.center).chain(m.sites.iter().map(|s| s.1)) {
                for i in 0..3 {
                    lo[i] = lo[i].min(p[i]);
                    hi[i] = hi[i].max(p[i]);
                }
            }
        }
        let d = std::array::from_fn(|i| hi[i] - lo[i]);
        let span = dot(d, d).sqrt();
        if span == 0. {
            self.focus = lo;
            self.span *= 0.2;
        }
        if span > 0. && span * 1.35 < self.span {
            self.focus = std::array::from_fn(|i| (lo[i] + hi[i]) / 2.);
            self.span = span * 1.35;
        }
    }
    pub fn project(&self, w: usize, h: usize) -> Projector {
        let (s, c) = self.az.sin_cos();
        let (a, b) = self.el.sin_cos();
        let dim = w.min(h) as f64;
        Projector {
            basis: [[c, s, 0.], [s * a, -c * a, -b], [s * b, -c * b, a]],
            scale: dim / self.span,
            focus: self.focus,
            origin: [
                w as f64 / 2. + dim * self.pan[0],
                h as f64 / 2. + dim * self.pan[1],
                0.,
            ],
        }
    }
    pub fn zoom(&mut self, factor: f64, at: [f64; 2]) {
        let old = self.span;
        self.span = (old / factor).clamp(1e-9, 1e12);
        for (p, x) in self.pan.iter_mut().zip(at) {
            *p = x + (*p - x) * old / self.span
        }
    }
    pub fn bar(&self) -> (f64, f64) {
        let unit = 10_f64.powf((self.span * 0.18).log10().floor());
        let len = [5., 2., 1.]
            .into_iter()
            .map(|x| x * unit)
            .find(|l| *l <= self.span * 0.18)
            .unwrap_or(unit);
        (len, len / self.span)
    }
}
