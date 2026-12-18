//! Shared serial records for reversible binary reactions.
use super::{finite, Model, Result, Rows, Vec3};
use std::fmt::Write;
pub(super) struct Rate {
    pub values: [f64; 2],
    // None means unspecified. Some(false) requires a free auxiliary site.
    pub auxiliary: [Option<bool>; 2],
}

pub(super) struct Rule<'a> {
    // Template, relative site, absolute species.
    pub endpoints: [(usize, usize, usize); 2],
    pub label: &'a str,
    pub observable: Option<&'a str>,
    pub radius: f64,
    pub length: f64,
    pub rates: Vec<Rate>,
    pub angles: [Option<f64>; 5],
    pub normals: [Vec3; 2],
    pub range: f64,
    pub exclude_bound: bool,
    pub cooperation: f64,
}

impl Rule<'_> {
    pub(super) fn text(&self, model: &Model) -> String {
        Self::records(model, std::slice::from_ref(self))
    }

    pub(super) fn records(model: &Model, rules: &[Self]) -> String {
        let n = rules.len();
        let first = model.serial_species_count();
        let mut out = format!("{} {n} {n} 0 0 {}\n", 2 * n, first + n);
        // Absolute IDs alternate, although all forward records precede
        // the reverse records in the file.
        for back in [false, true] {
            for (i, rule) in rules.iter().enumerate() {
                rule.write_record(model, &mut out, first + i, i, back);
            }
        }
        out
    }

    fn write_record(&self, model: &Model, out: &mut String, product: usize, i: usize, back: bool) {
        let symmetric = u8::from(self.endpoints[0] == self.endpoints[1]);
        let observed = u8::from(self.observable.is_some());
        let name = self.observable.unwrap_or("");
        if back {
            writeln!(
                out,
                "{} {i}\n1 {symmetric} 0 0\n{observed} {name}\n{i}\n0",
                2 * i + 1
            )
            .unwrap();
        } else {
            writeln!(
                out,
                "{} {i} nonspecified\n1 {symmetric} 0 0\n{observed} {name} {}\n1 {i} 0 {:.20e} {:.20e}",
                2 * i,
                self.label,
                self.range,
                self.cooperation
            )
            .unwrap();
            writeln!(
                out,
                "{:.20e}\n{:.20e}",
                self.length,
                4. * std::f64::consts::PI * self.radius * self.radius
            )
            .unwrap();
            write!(out, "{:.20e}", self.radius).unwrap();
            for theta in self.angles {
                match theta {
                    Some(v) => write!(out, " {v:.20e}").unwrap(),
                    None => out.push_str(" nan"),
                }
            }
            for [x, y, z] in self.normals {
                write!(out, "\n{x:.20e} {y:.20e} {z:.20e}").unwrap();
            }
            writeln!(out, "\n{}\n0", u8::from(self.exclude_bound)).unwrap();
        }
        for bound in [back, !back] {
            if bound {
                writeln!(out, "1 {product}").unwrap();
            } else {
                writeln!(out, "2 {} {}", self.endpoints[0].2, self.endpoints[1].2).unwrap();
            }
        }
        for bound in [back, !back] {
            out.push_str("2\n");
            for (kind, rel, absolute) in self.endpoints {
                let name = &model.templates[kind].sites[rel].name;
                let abs = if bound { product } else { absolute };
                writeln!(out, "{kind}\n{name} {abs} {rel}\n\0 {}", u8::from(bound)).unwrap();
            }
        }
        writeln!(out, "{}", self.rates.len()).unwrap();
        for rate in &self.rates {
            writeln!(out, "{:.20e}\n2", rate.values[usize::from(back)]).unwrap();
            for ((kind, rel, _), condition) in self.endpoints.into_iter().zip(rate.auxiliary) {
                if let Some(occupied) = condition {
                    // The auxiliary site keeps its free species ID even in the
                    // reverse record and even when it must be occupied.
                    let other = rel ^ 1;
                    let name = &model.templates[kind].sites[other].name;
                    writeln!(
                        out,
                        "1\n{kind} {name} {} {other} \0 {}",
                        2 * kind + other,
                        u8::from(occupied)
                    )
                    .unwrap();
                } else {
                    out.push_str("0\n");
                }
            }
        }
    }
}

pub(super) fn close(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() <= 1e-10 * b.abs().max(1e-10)
}

pub(super) fn check(mut rows: Rows<'_>, text: &str) -> Result<()> {
    for (i, expected) in text.lines().enumerate() {
        let actual = rows.row()?;
        let mut fields = actual.split_whitespace();
        for token in expected.split_whitespace() {
            let value = fields.next().ok_or("short binary rule record")?;
            // IDs, flags, names, and the nan sentinels are structural.
            if value == token
                || (token.contains('.')
                    && !token.contains('(')
                    && close(finite(value)?, finite(token)?))
            {
                continue;
            }
            return Err(format!("binary reaction mismatch at record {}", i + 1));
        }
        if fields.next().is_some() {
            return Err("extra binary reaction fields".into());
        }
    }
    rows.finish()
}
