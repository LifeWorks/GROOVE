//! A shared CPU reference renderer for the window, offscreen export and
//! picking. Evaluate sphere surfaces at pixel centers and depth-test each
//! fragment. An opaque pixel has the same owner that produced its color.
use super::{
    scene::{Projector, Rgb, Scene},
    study::Observation,
};
use crate::task::{Result, check};
use nerdss_rs::analysis::motion::{Cell, Point};
use std::{f64::consts::TAU, sync::atomic::AtomicBool};

const NONE: u32 = u32::MAX;
pub struct Picture {
    pub size: [usize; 2],
    pub rgba: Vec<u8>,
    pub owners: Vec<u32>,
    pub count: usize,
    pub links: usize,
}

impl Picture {
    pub fn pick(&self, x: usize, y: usize) -> Option<usize> {
        let [w, h] = self.size;
        if x >= w || y >= h {
            return None;
        }
        let i = self.owners[y * w + x];
        (i != NONE).then_some(i as usize)
    }
}
struct Raster {
    img: Picture,
    depth: Vec<f32>,
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}
impl Raster {
    fn new([w, h]: [usize; 2], light: bool) -> Self {
        let color = if light {
            [247, 250, 252, 255]
        } else {
            [16, 31, 48, 255]
        };
        Self {
            img: Picture {
                size: [w, h],
                rgba: color.repeat(w * h),
                owners: vec![NONE; w * h],
                count: 0,
                links: 0,
            },
            depth: vec![f32::NEG_INFINITY; w * h],
        }
    }
    fn pixel(&mut self, i: usize, z: f32, c: Rgb, owner: u32, coverage: f32) {
        if z <= self.depth[i] || coverage <= 0. {
            return;
        }
        let p = &mut self.img.rgba[i * 4..i * 4 + 3];
        if coverage >= 1. {
            p.copy_from_slice(&c);
        } else {
            let old = [p[0], p[1], p[2]];
            p.copy_from_slice(&mix(old, c, coverage));
        }
        if coverage >= 0.5 {
            self.depth[i] = z;
            self.img.owners[i] = owner;
        }
    }
    fn sphere(&mut self, p: Point, r: f32, rgb: Rgb, owner: usize, mark: Option<Rgb>) {
        let [w, h] = self.img.size;
        let [x, y, z] = p.map(|q| q as f32);
        let extra = if mark.is_some() {
            (r * 0.22).max(2.)
        } else {
            0.
        };
        let extent = r + extra + 1.;
        let xs = (x - extent).floor() as usize..w.min((x + extent).ceil() as usize);
        for j in (y - extent).floor() as usize..h.min((y + extent).ceil() as usize) {
            let dy = j as f32 + 0.5 - y;
            for i in xs.clone() {
                let dx = i as f32 + 0.5 - x;
                let d = dx.hypot(dy);
                if d >= r + 0.5 {
                    if let Some(color) = mark {
                        let ring = (r + extra - d + 0.5).min(d - r - extra * 0.32 + 0.5);
                        self.pixel(j * w + i, z, color, owner as u32, ring)
                    }
                    continue;
                }
                let dz = (r * r - d * d).max(0.).sqrt();
                let diffuse = ((-0.42 * dx - 0.50 * dy + 0.76 * dz) / r).max(0.);
                let spec = ((-0.22 * dx - 0.27 * dy + 0.937 * dz) / r).max(0.).powi(32);
                let light = 0.46 + 0.62 * diffuse;
                let color = rgb.map(|v| (v as f32 * light + 112. * spec) as u8);
                self.pixel(j * w + i, z + dz, color, owner as u32, r + 0.5 - d);
            }
        }
    }

    // Scan the long axis and cover the short interval on each scanline.
    // Work remains proportional to the visible length even for a large zoom.
    fn line(&mut self, mut a: Point, mut b: Point, r: f64, rgb: Rgb, owner: u32) {
        let [w, h] = self.img.size;
        let mut size = [w, h];
        let vertical = (b[1] - a[1]).abs() > (b[0] - a[0]).abs();
        if vertical {
            a.swap(0, 1);
            b.swap(0, 1);
            size.swap(0, 1);
        }
        if b[0] < a[0] {
            std::mem::swap(&mut a, &mut b);
        }
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let length2 = dx * dx + dy * dy;
        let border = (r + 0.5) * 1.5;
        for i in (a[0] - border).floor() as usize..size[0].min((b[0] + border).ceil() as usize) {
            let x = i as f64 + 0.5 - a[0];
            let mid = a[1] + dy * (x / dx.max(1e-12)).clamp(0., 1.);
            for j in (mid - border).floor() as usize..size[1].min((mid + border).ceil() as usize) {
                let y = j as f64 + 0.5 - a[1];
                let t = if length2 < 1e-15 {
                    if b[2] > a[2] { 1. } else { 0. }
                } else {
                    ((x * dx + y * dy) / length2).clamp(0., 1.)
                };
                let d = (x - dx * t).hypot(y - dy * t);
                let z = a[2] + (b[2] - a[2]) * t + (r * r - d * d).max(0.).sqrt();
                let idx = if vertical { i * w + j } else { j * w + i };
                self.pixel(idx, z as f32, rgb, owner, (r + 0.5 - d) as f32);
            }
        }
    }
    fn cell(&mut self, view: &Projector, cell: Cell, light: bool, s: f64) {
        let front = if light {
            [125, 150, 172]
        } else {
            [101, 135, 157]
        };
        let back = if light {
            [201, 214, 225]
        } else {
            [50, 78, 101]
        };
        let mut circle = |r: f64, color: Rgb| {
            for axis in 0..3 {
                let point = |i: usize| {
                    let (sin, cos) = (i as f64 * TAU / 128.).sin_cos();
                    let mut p = [0.; 3];
                    p[(axis + 1) % 3] = cos * r;
                    p[(axis + 2) % 3] = sin * r;
                    view.at(p)
                };
                for i in 0..128 {
                    let a = point(i);
                    if a[2] > 0. || i % 4 < 2 {
                        self.line(
                            a,
                            point(i + 1),
                            0.7 * s,
                            if a[2] > 0. { color } else { back },
                            NONE,
                        )
                    }
                }
            }
        };
        if let Some(r) = cell.compartment_nm {
            circle(
                r,
                if light {
                    [135, 88, 173]
                } else {
                    [208, 152, 245]
                },
            )
        }
        if let Some(r) = cell.sphere_nm {
            circle(r, front);
            return;
        }
        let corner = |n: usize| {
            view.at(std::array::from_fn(|k| {
                if n & (1 << k) == 0 {
                    -0.5 * cell.lengths[k]
                } else {
                    0.5 * cell.lengths[k]
                }
            }))
        };
        for n in 0..8 {
            for k in [1, 2, 4] {
                if n & k == 0 {
                    let a = corner(n);
                    let b = corner(n | k);
                    self.line(
                        a,
                        b,
                        0.68 * s,
                        if a[2] + b[2] > 0. { front } else { back },
                        NONE,
                    );
                }
            }
        }
    }
}

pub fn render(
    obs: &Observation,
    scene: &Scene,
    size: [usize; 2],
    stop: &AtomicBool,
) -> Result<Picture> {
    check(stop)?;
    let [w, h] = size;
    if w == 0 || h == 0 || w > 8192 || h > 8192 || w * h > 18_000_000 {
        return Err("Choose an image size up to 18 megapixels.".into());
    }
    let mut output = Raster::new(size, scene.light);
    let view = scene.camera.project(w, h);
    let mol = &obs.frame.molecules;
    let short = w.min(h) as f64;
    let s = (short / 440.).max(0.66);
    if scene.cell {
        output.cell(&view, obs.frame.cell, scene.light, s)
    }
    let visibility: Vec<_> = (0..mol.len()).map(|i| scene.visible(obs, i)).collect();
    if scene.bonds {
        for e in &obs.details.links {
            let [i, si] = e.a;
            let [j, sj] = e.b;
            if !visibility[i] || !visibility[j] {
                continue;
            }
            let p = if scene.sites {
                mol[i].sites[si].1
            } else {
                mol[i].center
            };
            let q = if scene.sites {
                mol[j].sites[sj].1
            } else {
                mol[j].center
            };
            output.line(
                view.at(p),
                view.at(q),
                2.15 * s,
                if scene.light {
                    [189, 84, 8]
                } else {
                    [255, 189, 67]
                },
                NONE,
            );
            output.img.links += 1;
        }
    }
    let symbol = (short * 0.018)
        .min(short * 0.25 / (mol.len().max(1) as f64).sqrt())
        .max(1.4 * s);
    for (i, m) in mol.iter().enumerate() {
        if i.is_multiple_of(256) {
            check(stop)?;
        }
        if !visibility[i] {
            continue;
        }
        let style = &scene.styles[&m.name];
        let p = view.at(m.center);
        let color = style.rgb;
        let r = (symbol * style.scale as f64) as f32;
        if scene.sites {
            for (_, position) in &m.sites {
                let q = view.at(*position);
                output.line(
                    p,
                    q,
                    1.15 * s,
                    mix(color, if scene.light { [0; 3] } else { [255; 3] }, 0.18),
                    i as u32,
                );
                output.sphere(
                    q,
                    (r * 0.53).max(1.2 * s as f32),
                    mix(color, [255; 3], 0.36),
                    i,
                    None,
                )
            }
        }
        let marker = if scene.selected == Some(i) {
            Some(if scene.light {
                [40, 39, 123]
            } else {
                [249, 253, 255]
            })
        } else if scene.marked(obs, i) {
            Some([252, 163, 33])
        } else {
            None
        };
        output.sphere(p, r, color, i, marker);
        output.img.count += 1;
    }
    Ok(output.img)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outer_sphere_and_internal_compartment_use_model_radii() {
        let camera = super::super::scene::Camera::default();
        let view = camera.project(200, 200);
        let cell = Cell {
            lengths: [0.8; 3],
            sphere_nm: Some(0.4),
            compartment_nm: None,
        };
        let mut surface = Raster::new([200, 200], false);
        surface.cell(&view, cell, false, 1.);
        let mut both = Raster::new([200, 200], false);
        both.cell(
            &view,
            Cell {
                compartment_nm: Some(0.15),
                ..cell
            },
            false,
            1.,
        );
        let radius = |i: usize| (i as f64 % 200. - 99.5).hypot((i / 200) as f64 - 99.5);
        let mut outer = 0f64;
        let mut inner = 0f64;
        for (i, (&a, &b)) in surface.depth.iter().zip(&both.depth).enumerate() {
            if a.is_finite() {
                outer = outer.max(radius(i))
            }
            if b > a {
                inner = inner.max(radius(i))
            }
        }
        assert!((outer - 80.).abs() < 2., "surface {outer}");
        assert!((inner - 30.).abs() < 2., "compartment {inner}");
    }
    #[test]
    fn picking_uses_visible_surfaces_independent_of_order() {
        for reverse in [false, true] {
            let mut r = Raster::new([80, 60], false);
            for i in if reverse { [0, 1] } else { [1, 0] } {
                r.sphere([25.5, 20.5, i as f64 * 16.], 7., [22, 178, 169], i, None);
            }
            assert_eq!(r.img.pick(25, 20), Some(1));
            assert_eq!(r.img.pick(11, 2), None);
            assert_eq!(r.img.pick(80, 16), None);
            r.line([20., 20., -9.], [60., 20., -9.], 1., [255, 0, 0], NONE);
            assert_eq!(r.img.pick(25, 20), Some(1));
        }
    }
    #[test]
    fn camera_rotation_preserves_norm_and_zoom_preserves_cursor_location() {
        let mut camera = super::super::scene::Camera::default();
        let point = [0.1, 0.05, -0.2];
        for angle in [0., 0.6, 2.4, 5.] {
            camera.az = angle;
            let p = camera.project(400, 300).at(point);
            let d = [p[0] - 200., p[1] - 150., p[2]];
            let sq = d.iter().map(|x| x * x).sum::<f64>();
            assert!((sq - 0.0525 * 300. * 300.).abs() < 1e-9);
        }
        let p = camera.project(400, 300).at(point);
        camera.zoom(1.6, [(p[0] - 200.) / 300., (p[1] - 150.) / 300.]);
        let q = camera.project(400, 300).at(point);
        assert!((p[0] - q[0]).abs() < 1e-10 && (p[1] - q[1]).abs() < 1e-10);
    }
}
