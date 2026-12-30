//! A shared layout for SVG primitives and a headless PNG projection. All
//! dimensions use the same 1000-unit coordinate system, independent of the
//! screen, the window size and the preview camera.
use crate::task::{Result, io};
use ab_glyph::{Font, FontRef, ScaleFont, point};
use eframe::egui::Color32;
use std::{
    fmt::Write as _,
    fs::File,
    io::{BufWriter, Write as _},
    path::Path,
};
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Stroke, StrokeDash, Transform};
pub type Pair = (f32, f32);
pub fn esc(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t' | '\r'))
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
fn hex(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}
pub const INK: Color32 = Color32::from_rgb(24, 42, 60);
pub struct Canvas {
    svg: Option<String>,
    pixels: Option<Pixmap>,
    scale: f32,
    font: FontRef<'static>,
}
#[derive(Clone, Copy)]
pub enum Align {
    Start,
    Middle,
    End,
    Vertical,
}
impl Canvas {
    pub fn new(title: &str, width: u32, h: f32, vector: bool, png: bool) -> Result<Self> {
        let scale = width as f32 / 1000.;
        let height = (h * scale).round() as u32;
        let pixels = if png {
            let mut pix = Pixmap::new(width, height).ok_or("Invalid figure dimensions")?;
            pix.fill(tiny_skia::Color::WHITE);
            Some(pix)
        } else {
            None
        };
        let svg=vector.then(||format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 1000 {h}">
<title>{}</title>
<rect width="1000" height="{h}" fill="white"/>
"#,esc(title)));
        let font = FontRef::try_from_slice(epaint_default_fonts::UBUNTU_LIGHT)
            .map_err(|e| e.to_string())?;
        Ok(Self {
            svg,
            pixels,
            scale,
            font,
        })
    }
    pub fn markup(&mut self, line: &str) {
        if let Some(svg) = &mut self.svg {
            svg.push_str(line);
            svg.push('\n')
        }
    }
    pub fn path(
        &mut self,
        vertices: &[Pair],
        color: Color32,
        width: f32,
        dashed: bool,
        opacity: u8,
    ) {
        let Some(&(x, y)) = vertices.first() else {
            return;
        };
        let fill = width == 0.;
        if let Some(out) = &mut self.svg {
            let tag = if fill { "polygon" } else { "polyline" };
            write!(out, "<{tag} points=\"").unwrap();
            for (x, y) in vertices {
                write!(out, "{x:.4},{y:.4} ").unwrap();
            }
            if fill {
                writeln!(
                    out,
                    "\" fill=\"{}\" fill-opacity=\"{}\"/>",
                    hex(color),
                    opacity as f32 / 255.
                )
                .unwrap();
            } else {
                let dash = if dashed {
                    " stroke-dasharray=\"9 6\""
                } else {
                    ""
                };
                writeln!(out,"\" fill=\"none\" stroke=\"{}\" stroke-width=\"{width}\" stroke-linejoin=\"round\"{dash}/>",hex(color)).unwrap();
            }
        }
        if let Some(pix) = &mut self.pixels {
            let mut builder = PathBuilder::new();
            builder.move_to(x, y);
            for &(x, y) in &vertices[1..] {
                builder.line_to(x, y)
            }
            if fill {
                builder.close()
            }
            let Some(path) = builder.finish() else { return };
            let mut paint = Paint::default();
            paint.set_color_rgba8(color.r(), color.g(), color.b(), opacity);
            let tr = Transform::from_scale(self.scale, self.scale);
            if fill {
                pix.fill_path(&path, &paint, FillRule::Winding, tr, None)
            } else {
                let stroke = Stroke {
                    width,
                    line_join: tiny_skia::LineJoin::Round,
                    dash: if dashed {
                        StrokeDash::new(vec![9., 6.], 0.)
                    } else {
                        None
                    },
                    ..Default::default()
                };
                pix.stroke_path(&path, &paint, &stroke, tr, None);
            }
        }
    }

    pub fn dot(&mut self, (x, y): Pair, color: Color32, metadata: &str) {
        if let Some(out) = &mut self.svg {
            writeln!(
                out,
                "<circle cx=\"{x:.4}\" cy=\"{y:.4}\" r=\"3.3\" fill=\"{}\" {metadata}/>",
                hex(color)
            )
            .unwrap();
        }
        if let Some(pix) = &mut self.pixels
            && let Some(path) = PathBuilder::from_circle(x, y, 3.3)
        {
            let mut paint = Paint::default();
            paint.set_color_rgba8(color.r(), color.g(), color.b(), 255);
            pix.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::from_scale(self.scale, self.scale),
                None,
            );
        }
    }

    pub fn text(&mut self, s: &str, (x, y): Pair, size: f32, align: Align, limit: f32) {
        let font = self.font.as_scaled(size);
        let advance: f32 = s.chars().map(|c| font.h_advance(font.glyph_id(c))).sum();
        let size = if advance > limit {
            size * limit / advance
        } else {
            size
        };
        if let Some(out) = &mut self.svg {
            let (anchor, rotation) = match align {
                Align::Start => ("start", "".to_owned()),
                Align::End => ("end", "".into()),
                Align::Middle => ("middle", "".into()),
                Align::Vertical => ("middle", format!(" transform=\"rotate(-90 {x} {y})\"")),
            };
            writeln!(out,"<text x=\"{x}\" y=\"{y}\" text-anchor=\"{anchor}\"{rotation} font-family=\"Ubuntu,DejaVu Sans,sans-serif\" font-size=\"{}\" fill=\"{}\">{}</text>",size*0.83,hex(INK),esc(s)).unwrap();
        }
        let Some(pix) = &mut self.pixels else { return };
        let font = self.font.as_scaled(size * self.scale);
        let length: f32 = s.chars().map(|c| font.h_advance(font.glyph_id(c))).sum();
        let mut caret = match align {
            Align::Start => 0.,
            Align::Middle | Align::Vertical => -length / 2.,
            Align::End => -length,
        };
        let (x, y) = (
            (self.scale * x).round() as i32,
            (self.scale * y).round() as i32,
        );
        let (w, h) = (pix.width() as i32, pix.height() as i32);
        let data = pix.data_mut();
        for c in s.chars() {
            let mut g = font.scaled_glyph(c);
            g.position = point(caret, 0.);
            caret += font.h_advance(g.id);
            if let Some(glyph) = font.outline_glyph(g) {
                let corner = glyph.px_bounds().min;
                glyph.draw(|dx, dy, coverage| {
                    let (dx, dy) = (corner.x as i32 + dx as i32, corner.y as i32 + dy as i32);
                    let (a, b) = if matches!(align, Align::Vertical) {
                        (x + dy, y - dx)
                    } else {
                        (x + dx, y + dy)
                    };
                    if (0..w).contains(&a) && (0..h).contains(&b) {
                        let start = ((b * w + a) * 4) as usize;
                        for (i, value) in [INK.r(), INK.g(), INK.b()].into_iter().enumerate() {
                            let channel = &mut data[start + i];
                            *channel = (f32::from(*channel) * (1. - coverage)
                                + f32::from(value) * coverage)
                                .round() as u8;
                        }
                    }
                });
            }
        }
    }
    /// Place an opaque RGB-alpha scene between the title and scale legend.
    pub fn rows(&mut self, top: u32, width: u32, rgba: &[u8]) -> Result<()> {
        let pix = self.pixels.as_mut().ok_or("A PNG canvas is required.")?;
        if pix.width() != width || !rgba.len().is_multiple_of(width as usize * 4) {
            return Err("Scene and canvas widths differ.".into());
        }
        let start = top as usize * width as usize * 4;
        pix.data_mut()
            .get_mut(start..start + rgba.len())
            .ok_or("Scene does not fit the export canvas.")?
            .copy_from_slice(rgba);
        Ok(())
    }
    pub fn save(self, base: &Path) -> Result<()> {
        if let Some(pix) = self.pixels {
            let file = File::create_new(base.with_extension("png")).map_err(io)?;
            let mut f = BufWriter::new(file);
            let mut encoder = png::Encoder::new(&mut f, pix.width(), pix.height());
            encoder.set_depth(png::BitDepth::Eight);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_pixel_dims(Some(png::PixelDimensions {
                xppu: 11811,
                yppu: 11811,
                unit: png::Unit::Meter,
            }));
            let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
            writer
                .write_image_data(pix.data())
                .map_err(|e| e.to_string())?;
            writer.finish().map_err(|e| e.to_string())?;
            f.flush().map_err(io)?;
        }
        if let Some(mut svg) = self.svg {
            svg.push_str("</svg>\n");
            File::create_new(base.with_extension("svg"))
                .and_then(|mut f| f.write_all(svg.as_bytes()))
                .map_err(io)?;
        }
        Ok(())
    }
}
