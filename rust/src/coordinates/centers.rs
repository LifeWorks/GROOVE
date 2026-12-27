//! A coordinate input has one center per molecule. A trajectory XYZ also
//! contains interface rows and cannot be used directly as a center file.
use crate::{
    input::{finite, Vec3},
    Model, Result,
};
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Format {
    Pdb,
    Xyz,
    Csv,
}

fn count(s: &str) -> Option<usize> {
    let s = s.trim();
    s.bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| s.parse().ok())
        .flatten()
}

fn detect(path: &Path, source: &str) -> Result<Format> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();
    for (name, fmt) in [
        ("pdb", Format::Pdb),
        ("xyz", Format::Xyz),
        ("csv", Format::Csv),
    ] {
        if ext.eq_ignore_ascii_case(name) {
            return Ok(fmt);
        }
    }
    let mut first = "";
    for line in source.lines().map(str::trim) {
        if line.starts_with("ATOM") || line.starts_with("HETATM") {
            return Ok(Format::Pdb);
        }
        if first.is_empty() {
            first = line;
        }
    }
    if count(first).is_some() {
        Ok(Format::Xyz)
    } else if first.contains(',') {
        Ok(Format::Csv)
    } else {
        Err(format!(
            "{}: cannot identify coordinate format (PDB, XYZ or CSV)",
            path.display()
        ))
    }
}

fn row<'a>(mut fields: impl Iterator<Item = &'a str>) -> Result<(&'a str, Vec3)> {
    let name = fields
        .next()
        .filter(|s| !s.is_empty())
        .ok_or("empty molecule name")?;
    let shape = "expected 4 fields (name x y z)";
    let mut center = [0.; 3];
    for (v, axis) in center.iter_mut().zip(["x", "y", "z"]) {
        let token = fields.next().ok_or(shape)?;
        *v = finite(token).map_err(|_| format!("invalid {axis} coordinate {token:?}"))?;
    }
    if fields.next().is_some() {
        return Err(shape.into());
    }
    Ok((name, center))
}

fn atom(line: &str) -> Result<Option<(&str, Vec3)>> {
    let bad = "invalid ATOM columns";
    if !line.starts_with("ATOM") || line.get(12..16).ok_or(bad)?.trim() != "COM" {
        return Ok(None);
    }
    let name = line.get(17..21).ok_or(bad)?.trim();
    let mut center = [0.; 3];
    for (axis, x) in center.iter_mut().enumerate() {
        let col = 30 + 8 * axis;
        *x = finite(line.get(col..col + 8).ok_or(bad)?).map_err(|_| bad)?;
    }
    Ok(Some((name, center)))
}

pub(super) fn parse(model: &Model, path: &Path, source: &str) -> Result<Vec<Vec<Vec3>>> {
    let fmt = detect(path, source)?;
    let file = path.display();
    let mut lines = source.lines().enumerate();
    let mut positions = vec![Vec::new(); model.templates.len()];
    let mut rows = 0;
    let mut first_csv = true;
    let expected = if fmt == Format::Xyz {
        let n = lines
            .next()
            .and_then(|(_, line)| count(line))
            .ok_or_else(|| format!("{file}:1: expected XYZ row count"))?;
        if lines.next().is_none() && n > 0 {
            return Err(format!("{file}:2: missing XYZ comment line"));
        }
        Some(n)
    } else {
        None
    };
    for (i, line) in lines {
        if line.trim().is_empty() {
            continue;
        }
        let at = |msg: String| format!("{file}:{}: {msg}", i + 1);
        let (name, center) = match fmt {
            Format::Pdb => match atom(line).map_err(at)? {
                Some(data) => data,
                None => continue,
            },
            Format::Xyz => {
                if expected == Some(rows) {
                    eprintln!("warning: {file}: ignoring rows after {rows} declared XYZ centers");
                    break;
                }
                row(line.split_whitespace()).map_err(at)?
            }
            Format::Csv => {
                let fields = line.split(',').map(str::trim);
                if first_csv {
                    first_csv = false;
                    // Upstream identifies an optional header by columns two and three.
                    let mut xy = fields.clone().skip(1);
                    if !(0..2).all(|_| xy.next().is_some_and(|s| s.parse::<f64>().is_ok())) {
                        continue;
                    }
                }
                row(fields).map_err(at)?
            }
        };
        let kind = model
            .templates
            .iter()
            .position(|t| t.name == name)
            .ok_or_else(|| at(format!("unknown COM type {name}")))?;
        if model.templates[kind].implicit {
            return Err(at("implicit surfaces do not accept coordinates".into()));
        }
        if positions[kind].len() >= model.templates[kind].copies {
            return Err(at(format!("excess COM records for {name}")));
        }
        positions[kind].push(center);
        rows += 1;
    }
    if let Some(n) = expected {
        if rows != n {
            return Err(format!("{file}: expected {n} XYZ centers, read {rows}"));
        }
    }
    if rows == 0 {
        return Err(format!("{file}: no COM records"));
    }
    Ok(positions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_precedes_content_then_pdb_wins() {
        let text = "A,1,2,3\n HETATM";
        assert_eq!(detect(Path::new("input.CsV"), text).unwrap(), Format::Csv);
        assert_eq!(detect(Path::new("input.txt"), text).unwrap(), Format::Pdb);
        assert_eq!(detect(Path::new("input"), "2\n\n").unwrap(), Format::Xyz);
        assert_eq!(
            detect(Path::new("input"), "\nA,1,2,3").unwrap(),
            Format::Csv
        );
        assert!(detect(Path::new("input"), "A 1 2 3").is_err());
    }

    #[test]
    fn centered_rows_and_diagnostics() {
        let model = Model::load("tests/fixtures/pair/short.inp").unwrap();
        let read = |file: &str, text: &str| parse(&model, Path::new(file), text);
        let centers = vec![vec![[-1., 0., 0.]], vec![[1., 0., 0.]]];
        for (file, input) in [
            ("init.xyz", "2\n\nR 1 0 0\n\nA -1e0 0 0\nextra"),
            ("init", "name,x,y,z\r\n R , 1 , 0 , 0\r\nA,-1,0,0"),
            ("init.CSV", "A,-1,0,0\nR,1,0,0"),
            (
                "init",
                include_str!("../../tests/fixtures/pair/contact.txt"),
            ),
        ] {
            assert_eq!(read(file, input).unwrap(), centers);
        }
        for (file, input, reason) in [
            ("init.xyz", "+1\nfoo\nA 1 2 3", "row count"),
            ("init.xyz", "1\n", "comment"),
            ("init.xyz", "2\nname\nA 1 2 3", "read 1"),
            ("init.xyz", "1\nname\nA 1 2", "4 fields"),
            ("init.csv", "A,1,2,3,", "4 fields"),
            ("init.csv", "A,1,2,3abc", "invalid z"),
            ("init.csv", "A,1,2,NaN", "invalid z"),
            ("init.csv", "name,x,y,z\n,1,2,3", "empty molecule"),
            ("init.csv", "R,1,2,3\nR,1,2,3", "excess COM"),
            ("init.csv", "X,1,2,3", "unknown COM"),
            ("init.csv", "x,y,z,a", "no COM"),
        ] {
            let err = read(file, input).unwrap_err();
            assert!(err.contains(reason), "{err}");
        }
    }
}
