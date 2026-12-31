//! Dependency-free SVG for numerical CSV tables. Render only finite samples.
//! Explicit gaps and the unmodified numerical coordinates survive export.
use crate::Result;
use std::{
    fmt::Write,
    fs::OpenOptions,
    io::{self, BufRead, Write as _},
    path::Path,
};

const HELP: &str = "groove plot FILE --y COLUMN [--y COLUMN ...] [--x COLUMN] --out FIGURE.svg
    [--title TEXT] [--x-label TEXT] [--y-label TEXT] [--xlim LOW HIGH] [--ylim LOW HIGH]
Use - for stdin or stdout. The first column is the default x axis.
Empty fields and NaN interrupt a curve. Axis limits clip the drawing.
Example
  groove plot counts.csv --y A --title 'Copy numbers' --out counts.svg";

pub(crate) fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub fn csv(line: &str) -> Result<Vec<String>> {
    let mut result = Vec::new();
    let mut text = String::new();
    let mut chars = line.chars().peekable();
    let mut quote = false;
    let mut ended = false;
    while let Some(c) = chars.next() {
        match c {
            '"' if quote && chars.peek() == Some(&'"') => {
                text.push(c);
                chars.next();
            }
            '"' if quote => {
                quote = false;
                ended = true;
            }
            '"' if text.is_empty() && !ended => quote = true,
            ',' if !quote => {
                result.push(std::mem::take(&mut text));
                ended = false;
            }
            _ if ended || (!quote && c == '"') => {
                return Err("unexpected character in quoted CSV field".into())
            }
            _ => text.push(c),
        }
    }
    if quote {
        return Err("unterminated CSV field".into());
    }
    result.push(text);
    Ok(result)
}

fn column(names: &[String], key: &str) -> Result<usize> {
    let mut found = names.iter().enumerate().filter(|(_, name)| *name == key);
    let (i, _) = found
        .next()
        .ok_or_else(|| format!("unknown column {key}, choose from {}", names.join(", ")))?;
    if found.next().is_some() {
        return Err(format!("column {key} is ambiguous"));
    }
    Ok(i)
}

#[derive(Default)]
struct Options {
    title: Option<String>,
    x: Option<String>,
    y: Vec<String>,
    xlabel: Option<String>,
    ylabel: Option<String>,
    xlim: Option<(f64, f64)>,
    ylim: Option<(f64, f64)>,
    out: Option<String>,
}
fn parse(args: &[String]) -> Result<Options> {
    let mut opt = Options::default();
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let mut take = || {
            it.next()
                .filter(|arg| !arg.is_empty())
                .cloned()
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag.as_str() {
            "--title" if opt.title.is_none() => opt.title = Some(take()?),
            "--x" if opt.x.is_none() => opt.x = Some(take()?),
            "--y" => {
                let key = take()?;
                if opt.y.contains(&key) {
                    return Err(format!("repeated --y {key}"));
                }
                opt.y.push(key);
            }
            "--x-label" if opt.xlabel.is_none() => opt.xlabel = Some(take()?),
            "--y-label" if opt.ylabel.is_none() => opt.ylabel = Some(take()?),
            "--out" if opt.out.is_none() => opt.out = Some(take()?),
            "--xlim" | "--ylim" => {
                let slot = if flag == "--xlim" {
                    &mut opt.xlim
                } else {
                    &mut opt.ylim
                };
                let lo = take()?.parse::<f64>().map_err(|e| e.to_string())?;
                let hi = take()?.parse::<f64>().map_err(|e| e.to_string())?;
                if slot.is_some()
                    || !lo.is_finite()
                    || !hi.is_finite()
                    || lo >= hi
                    || !(hi - lo).is_finite()
                {
                    return Err(format!(
                        "expected increasing finite bounds for {flag}, given once"
                    ));
                }
                *slot = Some((lo, hi));
            }
            _ => return Err(format!("unexpected or repeated option {flag}\n{HELP}")),
        }
    }
    if opt.y.is_empty() {
        return Err("choose at least one --y COLUMN".into());
    }
    Ok(opt)
}

type Series = Vec<Option<(f64, f64)>>;

fn limits(points: &[Series], x: bool) -> Result<(f64, f64)> {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for &(a, b) in points.iter().flatten().flatten() {
        let value = if x { a } else { b };
        lo = lo.min(value);
        hi = hi.max(value);
    }
    if lo == f64::INFINITY {
        return Err("no finite data points to plot".into());
    }
    if lo == hi {
        let pad = 0.05 * lo.abs().max(1.);
        lo -= pad;
        hi += pad;
    }
    if !(hi - lo).is_finite() {
        return Err("axis range is too wide".into());
    }
    Ok((lo, hi))
}

fn value(text: &str, row: usize, field: &str) -> Result<f64> {
    if text.trim().is_empty() {
        return Ok(f64::NAN);
    }
    text.trim()
        .parse()
        .map_err(|_| format!("line {row}: expected a number in {field}, got {text:?}"))
}

fn render(file: impl BufRead, opts: &Options) -> Result<String> {
    let mut lines = file.lines();
    let header = lines
        .next()
        .ok_or("missing CSV header")?
        .map_err(|e| e.to_string())?;
    let names = csv(&header)?;
    let x = match &opts.x {
        Some(key) => column(&names, key)?,
        None => 0,
    };
    let y = opts
        .y
        .iter()
        .map(|key| column(&names, key))
        .collect::<Result<Vec<_>>>()?;
    let mut points = vec![Vec::new(); y.len()];
    for (i, row) in lines.enumerate() {
        let raw = row.map_err(|e| e.to_string())?;
        let row = csv(&raw)?;
        if row.len() != names.len() {
            return Err(format!("line {}: expected {} columns", i + 2, names.len()));
        }
        let a = value(&row[x], i + 2, &names[x])?;
        for (series, &j) in points.iter_mut().zip(&y) {
            let b = value(&row[j], i + 2, &names[j])?;
            series.push((a.is_finite() && b.is_finite()).then_some((a, b)));
        }
    }
    svg(&points, opts, &names[x])
}

pub(crate) fn tick(x: f64) -> String {
    if x == 0. {
        return "0".into();
    }
    if x.abs() < 0.001 || x.abs() >= 10000. {
        format!("{x:.3e}")
    } else {
        format!("{x:.5}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}

fn svg(points: &[Series], opt: &Options, field: &str) -> Result<String> {
    let (xmin, xmax) = opt.xlim.unwrap_or(limits(points, true)?);
    let (ymin, ymax) = opt.ylim.unwrap_or(limits(points, false)?);
    let xlabel = escape(opt.xlabel.as_deref().unwrap_or(field));
    let ylabel =
        escape(
            opt.ylabel
                .as_deref()
                .unwrap_or(if opt.y.len() == 1 { &opt.y[0] } else { "Value" }),
        );
    let title = escape(opt.title.as_deref().unwrap_or("Simulation results"));
    let palette = [
        "#006e80", "#d7502b", "#665bb4", "#c37a06", "#118450", "#ab407d",
    ];
    let height = (160 + opt.y.len() * 26).max(520);
    let mut out = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" role="img" viewBox="0 0 960 {height}" width="960" height="{height}" data-xmin="{xmin}" data-xmax="{xmax}" data-ymin="{ymin}" data-ymax="{ymax}">
<title>{title}</title>
<desc>{ylabel} by {xlabel}. Gaps mark non-finite or absent observations.</desc>
<rect width="960" height="{height}" fill="white"/>
<defs><clipPath id="chart"><rect x="109" y="73" width="644" height="354"/></clipPath></defs>
<g font-family="DejaVu Sans, sans-serif" fill="#193246" font-size="14">
<text x="110" y="42" font-size="23" font-weight="bold">{title}</text>
<text x="430" y="490" font-size="16" text-anchor="middle">{xlabel}</text>
<text transform="translate(24,250) rotate(-90)" font-size="16" text-anchor="middle">{ylabel}</text>
"##
    );
    for i in 0..=5 {
        let f = i as f64 / 5.;
        let x = 110. + 640. * f;
        let y = 425. - 350. * f;
        let xt = tick(xmin + f * (xmax - xmin));
        let yt = tick(ymin + f * (ymax - ymin));
        writeln!(
            out,
            r##"<path d="M{x} 75V425M110 {y}H750" stroke="#dce6eb" fill="none"/>
<text x="{x}" y="451" text-anchor="middle">{xt}</text>
<text x="99" y="{y}" text-anchor="end" dominant-baseline="middle">{yt}</text>"##
        )
        .unwrap();
    }
    for (i, series) in points.iter().enumerate() {
        let color = palette[i % palette.len()];
        let key = escape(&opt.y[i]);
        let y = 90 + i * 26;
        writeln!(
            out,
            r#"<g data-series="{key}"><path stroke="{color}" stroke-width="3" d="M775 {y}h22"/>
<text x="804" y="{y}" dominant-baseline="middle">{key}</text><g clip-path="url(#chart)">"#
        )
        .unwrap();
        let mut path = String::new();
        let mut samples = String::new();
        let mut op = 'M';
        for point in series {
            if let Some((a, b)) = *point {
                let cx = 110. + 640. * ((a - xmin) / (xmax - xmin));
                let cy = 425. - 350. * ((b - ymin) / (ymax - ymin));
                if !cx.is_finite() || !cy.is_finite() {
                    return Err("unrepresentable plotted coordinate".into());
                }
                write!(path, "{op}{cx:.4} {cy:.4}").unwrap();
                writeln!(
                    samples,
                    r#"<circle cx="{cx:.4}" cy="{cy:.4}" r="2.4" data-x="{a}" data-y="{b}"/>"#
                )
                .unwrap();
                op = 'L';
            } else {
                op = 'M';
            }
        }
        if !path.is_empty() {
            writeln!(out,r#"<path stroke="{color}" stroke-width="2" fill="none" stroke-linejoin="round" d="{path}"/><g fill="{color}">{samples}</g>"#).unwrap();
        }
        out.push_str("</g></g>\n");
    }
    out.push_str("</g></svg>\n");
    if out.chars().any(
        |c| matches!(c,'\u{0}'..='\u{8}'|'\u{b}'|'\u{c}'|'\u{e}'..='\u{1f}'|'\u{fffe}'|'\u{ffff}'),
    ) {
        return Err("invalid XML character in a plot label".into());
    }
    Ok(out)
}

pub(super) fn run(args: &[String]) -> Result<()> {
    if args.is_empty() || matches!(args,[s] if s=="--help"||s=="-h") {
        println!("{HELP}");
        return Ok(());
    }
    let options = parse(&args[1..])?;
    let dest = options
        .out
        .as_deref()
        .ok_or("specify --out FILE.svg or --out -")?;
    let text = if args[0] == "-" {
        render(io::stdin().lock(), &options)?
    } else {
        let f = std::fs::File::open(&args[0]).map_err(|e| format!("{}: {e}", args[0]))?;
        render(io::BufReader::new(f), &options)?
    };
    if dest == "-" {
        io::stdout()
            .lock()
            .write_all(text.as_bytes())
            .map_err(|e| e.to_string())
    } else {
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(Path::new(dest))
            .map_err(|e| format!("{dest}: {e}"))?;
        file.write_all(text.as_bytes()).map_err(|e| e.to_string())
    }
}
