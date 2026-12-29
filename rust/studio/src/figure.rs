//! Publication exports always use the immutable full-resolution table.
use crate::{
    canvas::{Align, Canvas, INK, esc},
    plot::{Chart, Point, Trace},
    project::display,
    table::{Kind, Sheet, format_value},
    task::{Result, io},
};
use eframe::egui::Color32;
use serde_json::json;
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
};

#[derive(Clone)]
pub struct Export {
    pub csv: bool,
    pub svg: bool,
    pub png: bool,
    pub all: bool,
    pub selected_range: bool,
    pub width: u32,
}
impl Default for Export {
    fn default() -> Self {
        Self {
            csv: true,
            svg: true,
            png: true,
            all: false,
            selected_range: true,
            width: 1800,
        }
    }
}
impl Export {
    pub fn write(&self, directory: &Path, s: &Sheet, opt: &Chart) -> Result<String> {
        if !self.csv && !self.svg && !self.png {
            return Err("Choose CSV, SVG or PNG before exporting.".into());
        }
        if directory.as_os_str().is_empty() || directory.exists() {
            return Err("Choose a new export folder. Existing outputs are preserved.".into());
        }
        let mut chart = opt.clone();
        if !self.selected_range {
            chart.range = None;
        }
        let mut cols = if self.all {
            (0..s.fields.len()).collect::<Vec<_>>()
        } else {
            chart.indices()
        };
        if s.kind == Kind::Ensemble && cols.contains(&0) {
            for c in 1..4 {
                if !cols.contains(&c) {
                    cols.push(c)
                }
            }
            cols.sort_unstable();
        }
        if cols.is_empty() {
            return Err("Choose one or more columns.".into());
        }
        let rows = s.x.iter().filter(|&&x| chart.accepts(x)).count();
        if rows == 0 {
            return Err("The chosen range has no observations.".into());
        }
        let image = if self.svg || self.png {
            Some(draw(s, &chart, self)?)
        } else {
            None
        };
        fs::create_dir(directory)
            .map_err(|e| format!("Choose a new folder under an existing directory. {e}"))?;
        let base = directory.join(s.kind.stem());
        if self.csv {
            let writer = BufWriter::new(File::create_new(base.with_extension("csv")).map_err(io)?);
            s.csv(
                writer,
                &cols,
                (0..s.x.len()).filter(|&r| chart.accepts(s.x[r])),
            )?;
        }
        if let Some(canvas) = image {
            canvas.save(&base)?
        }
        let provenance = json!({
            "format":1,"groove_version":env!("CARGO_PKG_VERSION"),"source":s.source,
            "inputs":s.inputs,"method":s.method,"analysis":s.kind.title(),"rows":rows,
            "data_axis":s.axis,"inclusive_data_range":chart.range,
            "csv_columns":if self.csv {cols.iter().map(|&i|&s.fields[i]).collect::<Vec<_>>()}else{vec![]},
            "svg":self.svg,"png":self.png,"width_px":self.width,
            "title":chart.heading(s),"horizontal":chart.horizontal,"horizontal_scale":chart.scale,
            "vertical":chart.vertical,"log10_vertical":chart.log,
            "curves":chart.curves.iter().map(|c|json!({"name":s.fields[c.index],"color":c.color.to_array(),"dashed":c.dashed,
                "plus_minus":chart.error_index(s,c).map(|i|&s.fields[i])})).collect::<Vec<_>>()
        });
        let mut file = File::create_new(directory.join("provenance.json")).map_err(io)?;
        writeln!(file, "{provenance:#}").map_err(io)?;
        Ok(format!("Exported {rows} rows   •   {}", display(directory)))
    }
}

const X: f32 = 130.;
const RIGHT: f32 = 951.;
const Y: f32 = 72.;
const BOTTOM: f32 = 501.;
struct Bounds {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
}
impl Bounds {
    fn new(s: &Sheet, opt: &Chart) -> Result<Self> {
        let mut x = Self {
            a: f64::INFINITY,
            b: f64::NEG_INFINITY,
            c: f64::INFINITY,
            d: f64::NEG_INFINITY,
        };
        for trace in &opt.curves {
            let mut n = 0usize;
            for i in 0..s.x.len() {
                if let Some(p) = opt.project(s, trace, i)? {
                    x.a = x.a.min(p.xy.x);
                    x.b = x.b.max(p.xy.x);
                    x.c = x.c.min(p.low);
                    x.d = x.d.max(p.high);
                    n += 1;
                }
            }
            if n == 0 {
                return Err(format!(
                    "{} has no numerical points. Select another curve or export CSV alone.",
                    s.fields[trace.index]
                ));
            }
        }
        if s.kind == Kind::Frequency {
            if opt.log {
                return Err("Use a linear axis to show frequencies from zero.".into());
            }
            x.a -= 0.5;
            x.b += 0.5;
        }
        if !opt.log && s.kind != Kind::Csv {
            x.c = x.c.min(0.);
            x.d = x.d.max(0.)
        }
        if x.a == x.b {
            let pad = 0.5 * x.a.abs().max(1.);
            x.a -= pad;
            x.b += pad;
        }
        if x.c == x.d {
            let pad = 0.5 * x.c.abs().max(1.);
            x.c -= pad;
            x.d += pad;
        } else {
            let pad = (x.d - x.c) * 0.06;
            if x.c != 0. {
                x.c -= pad;
            }
            if x.d != 0. {
                x.d += pad;
            }
        }
        if !(x.b - x.a).is_finite() || !(x.d - x.c).is_finite() {
            return Err(
                "This numeric range cannot be displayed. Export CSV or narrow the range.".into(),
            );
        }
        Ok(x)
    }
    fn x(&self, v: f64) -> f32 {
        X + (RIGHT - X) * ((v - self.a) / (self.b - self.a)) as f32
    }
    fn y(&self, v: f64) -> f32 {
        BOTTOM - (BOTTOM - Y) * ((v - self.c) / (self.d - self.c)) as f32
    }
}
fn draw(s: &Sheet, opt: &Chart, style: &Export) -> Result<Canvas> {
    let bounds = Bounds::new(s, opt)?;
    let title = opt.heading(s);
    let height = 600. + opt.curves.len().div_ceil(2) as f32 * 27.;
    if height > 3000. {
        return Err("Split this long legend across figures, or use CSV alone.".into());
    }
    let mut canvas = Canvas::new(&title, style.width, height, style.svg, style.png)?;
    canvas.text(&title, (500., 39.), 29., Align::Middle, 940.);
    canvas.text(
        &opt.horizontal,
        ((X + RIGHT) / 2., 560.),
        21.,
        Align::Middle,
        800.,
    );
    canvas.text(
        &opt.vertical,
        (29., (Y + BOTTOM) / 2.),
        21.,
        Align::Vertical,
        390.,
    );
    let grid = Color32::from_rgb(217, 225, 231);
    for k in 0..=5 {
        let f = k as f64 / 5.;
        let v = bounds.a + f * (bounds.b - bounds.a);
        let u = bounds.c + f * (bounds.d - bounds.c);
        let x = bounds.x(v);
        let y = bounds.y(u);
        canvas.path(&[(x, Y), (x, BOTTOM)], grid, 1., false, 255);
        canvas.path(&[(X, y), (RIGHT, y)], grid, 1., false, 255);
        canvas.text(
            &format_value(v, 5),
            (x, BOTTOM + 22.),
            17.,
            Align::Middle,
            96.,
        );
        canvas.text(
            &format_value(opt.unscale(u), 5),
            (X - 11., y + 5.),
            17.,
            Align::End,
            83.,
        );
    }
    canvas.path(
        &[(X, Y), (X, BOTTOM), (RIGHT, BOTTOM)],
        INK,
        1.6,
        false,
        255,
    );
    canvas.markup(&format!(r#"<g id="data" data-x-low="{}" data-x-high="{}" data-y-low="{}" data-y-high="{}" data-scale="{}" data-log10="{}" data-left="{X}" data-top="{Y}" data-right="{RIGHT}" data-bottom="{BOTTOM}">"#,bounds.a,bounds.b,bounds.c,bounds.d,opt.scale,opt.log));
    for (rank, trace) in opt.curves.iter().enumerate() {
        let label = &s.fields[trace.index];
        canvas.markup(&format!("<g data-series=\"{}\">", esc(label)));
        let mut section = Vec::new();
        for i in 0..s.x.len() {
            if let Some(p) = opt.project(s, trace, i)? {
                section.push(p)
            } else if !section.is_empty() {
                draw_section(&mut canvas, &bounds, s, opt, trace, &section);
                section.clear();
            }
        }
        if !section.is_empty() {
            draw_section(&mut canvas, &bounds, s, opt, trace, &section)
        }
        let (x, y) = (
            65. + (rank % 2) as f32 * 455.,
            589. + (rank / 2) as f32 * 27.,
        );
        canvas.path(&[(x, y), (x + 37., y)], trace.color, 3., trace.dashed, 255);
        let text = if opt.error_index(s, trace).is_some() {
            format!("{label} ± {}", opt.band.label())
        } else {
            label.clone()
        };
        canvas.text(&text, (x + 48., y + 5.), 18., Align::Start, 385.);
        canvas.markup("</g>");
    }
    canvas.markup("</g>");
    Ok(canvas)
}
fn draw_section(
    canvas: &mut Canvas,
    b: &Bounds,
    s: &Sheet,
    opt: &Chart,
    trace: &Trace,
    group: &[Point],
) {
    let color = trace.color;
    if s.kind == Kind::Frequency {
        for p in group {
            let x1 = b.x(p.xy.x - 0.38);
            let x2 = b.x(p.xy.x + 0.38);
            let top = b.y(p.xy.y);
            let base = b.y(0.);
            canvas.markup(&format!("<g data-x=\"{}\" data-y=\"{}\">", p.xy.x, p.xy.y));
            canvas.path(
                &[(x1, top), (x2, top), (x2, base), (x1, base)],
                color,
                0.,
                false,
                255,
            );
            canvas.markup("</g>");
        }
        return;
    }
    let vertices: Vec<_> = group.iter().map(|p| (b.x(p.xy.x), b.y(p.xy.y))).collect();
    if let Some(error) = opt.error_index(s, trace) {
        let mut poly = Vec::with_capacity(group.len() * 2);
        poly.extend(group.iter().map(|p| (b.x(p.xy.x), b.y(p.low))));
        poly.extend(group.iter().rev().map(|p| (b.x(p.xy.x), b.y(p.high))));
        canvas.markup(&format!("<g data-band=\"{}\">", esc(&s.fields[error])));
        canvas.path(&poly, color, 0., false, 54);
        canvas.markup("</g>");
    }
    if group.len() > 1 && s.kind != Kind::Lifetimes {
        canvas.path(&vertices, color, 2.5, trace.dashed, 255);
    }
    if group.len() <= 160 || s.kind == Kind::Lifetimes {
        for (&v, p) in vertices.iter().zip(group) {
            canvas.dot(
                v,
                color,
                &format!(
                    "data-x=\"{}\" data-y=\"{}\"",
                    esc(&s.x_text(p.i)),
                    esc(&s.columns[trace.index].cell(p.i))
                ),
            );
        }
    }
}

pub fn next_folder(current: &Path) -> PathBuf {
    let name = current.file_name().unwrap_or_default().to_string_lossy();
    let base = name
        .rsplit_once('-')
        .filter(|(_, n)| n.len() >= 3 && n.parse::<u32>().is_ok())
        .map_or(name.as_ref(), |(s, _)| s);
    crate::project::default_output(current.parent().unwrap_or(Path::new(".")), base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table::Values;
    use std::sync::atomic::AtomicBool;

    fn data() -> Sheet {
        Sheet {
            kind: Kind::Counts,
            source: "sample".into(),
            inputs: vec![],
            method: "measured".into(),
            axis: "Time (s)".into(),
            measure: "Copies".into(),
            x: vec![0., 3e-7, 6e-7, 9e-7],
            original: None,
            fields: vec!["A&B".into()],
            columns: vec![Values::Integer(vec![0, 1, 2, 4])],
            frames: 0,
        }
    }
    #[test]
    fn vector_projection_and_raster_match_selection() {
        let s = data();
        let mut opt = Chart::new(&s);
        assert_eq!(opt.scale, 1e6);
        assert_eq!(opt.horizontal, "Time (µs)");
        opt.log = true;
        assert!(Bounds::new(&s, &opt).is_err());
        opt.range = Some((3e-7, 6e-7));
        let dest = std::env::temp_dir().join(format!("groove-fig-{}", std::process::id()));
        let spec = Export {
            width: 1000,
            ..Default::default()
        };
        spec.write(&dest, &s, &opt).unwrap();
        assert!(spec.write(&dest, &s, &opt).is_err());
        let vector = fs::read_to_string(dest.join("counts.svg")).unwrap();
        assert!(vector.contains("<title>Copy numbers   /   A&amp;B</title>"));
        assert!(vector.contains("Time (µs)"));
        assert_eq!(vector.matches("<circle ").count(), 2);
        assert!(vector.contains("data-log10=\"true\""));
        assert!(vector.contains("cx=\"130.0000\""));
        assert!(vector.contains("cx=\"951.0000\""));
        assert_eq!(
            fs::read_to_string(dest.join("counts.csv")).unwrap(),
            "Time (s),A&B\n0.0000003,1\n0.0000006,2\n"
        );
        let raster = fs::read(dest.join("counts.png")).unwrap();
        assert_eq!(&raster[..8], b"\x89PNG\r\n\x1a\n");
        let mut reader = png::Decoder::new(std::io::Cursor::new(&raster))
            .read_info()
            .unwrap();
        let mut buf = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut buf).unwrap();
        assert_eq!((info.width, info.height), (1000, 627));
        let color = opt.curves[0].color.to_array();
        assert_eq!(
            buf[(501 * 1000 + 130) * 4..(501 * 1000 + 130) * 4 + 4],
            color
        );
    }
    #[test]
    fn display_selection_is_independent_of_full_resolution_data() {
        let mut s = data();
        s.x = (0..50000).map(f64::from).collect();
        let mut values = vec![1; 50000];
        values[23004] = 400;
        s.columns = vec![Values::Integer(values)];
        let opt = Chart::new(&s);
        let preview = crate::plot::Preview::build(&s, &opt, &AtomicBool::new(false)).unwrap();
        assert_eq!(preview.samples, 50000);
        assert!(preview.displayed < preview.samples);
        let mut csv = vec![];
        s.csv(&mut csv, &[0], 0..s.x.len()).unwrap();
        let text = String::from_utf8(csv).unwrap();
        assert_eq!(text.lines().count(), 50001);
        assert!(text.contains("23004,400\n"));
        let b = Bounds::new(&s, &opt).unwrap();
        assert!(b.d >= 400.);
    }
}
