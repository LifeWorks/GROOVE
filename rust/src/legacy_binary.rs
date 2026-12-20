//! Shared serial records for reversible binary reactions.
use super::{finite, Model, Result, Rows, Vec3};
use std::fmt::Write;
pub(super) struct Rate {
    pub values: [f64; 2],
    // Relative site index and required occupancy, in declaration order.
    pub auxiliary: [Vec<(usize, bool)>; 2],
}

pub(super) struct Rule<'a> {
    pub converts: bool,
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

impl Model {
    // Population reactions follow all binary records. Their absolute
    // reaction IDs continue the sequence, but their local IDs start at 0.
    pub(crate) fn append_population_records(&self, out: &mut String, first: usize) {
        let offsets = self.serial_state_offsets();
        for (id, row) in self.rules.population_rows.iter().enumerate() {
            let kind = row.kind;
            let template = &self.templates[kind];
            let source = row.source_radius.is_some();
            let class = if source { 3 } else { 4 };
            let radius = row.source_radius.unwrap_or(1.);
            writeln!(
                out,
                "{} {id}\n{class} 0\n0 \n{radius:.20e}\n0\n0",
                first + id
            )
            .unwrap();
            for product in [false, true] {
                if product == source {
                    writeln!(out, "1\n{kind} {} {}", template.name, template.sites.len()).unwrap();
                    for (i, site) in template.sites.iter().enumerate() {
                        writeln!(out, "{kind}\n{} {} {i}\n\0 0", site.name, offsets[kind] + i)
                            .unwrap();
                    }
                } else {
                    out.push_str("0\n");
                }
            }
            writeln!(out, "1\n{:.20e}", row.rate).unwrap();
            // Each reactant has one empty auxiliary-interface list.
            out.push_str(if source { "0\n" } else { "1\n0\n" });
        }
    }
}

impl Rule<'_> {
    pub(super) fn text(&self, model: &Model) -> String {
        Self::records(model, std::slice::from_ref(self))
    }

    pub(super) fn records(model: &Model, rules: &[Self]) -> String {
        let n = rules.len();
        let first = model.serial_species_count();
        let bound = rules.iter().filter(|r| !r.converts).count();
        let edits = model.rules.population_rows.len();
        let transfers = 2 * usize::from(model.compartment.is_some());
        let mut out = format!(
            "{} {n} {bound} {edits} {transfers} {}\n",
            transfers + n + bound + edits,
            first + bound
        );
        // Absolute IDs alternate, although all forward records precede
        // the reverse records in the file.
        for back in [false, true] {
            let mut product = first;
            for (i, rule) in rules.iter().enumerate() {
                if back && rule.converts {
                    continue;
                }
                rule.write_record(model, &mut out, product, i, back);
                product += usize::from(!rule.converts);
            }
        }
        model.append_population_records(&mut out, if model.two_sources() { 0 } else { n + bound });
        if let Some(c) = &model.compartment {
            // The legacy writer stores all sites, not the selected one.
            // The TX1 extension or legacy paired input supplies omitted fields.
            for (from, k) in c.rates.into_iter().enumerate() {
                writeln!(out, "{from} 0\n7 0\n0\n0\n0\n1").unwrap();
                for kind in [from, from ^ 1] {
                    let t = &model.templates[kind];
                    writeln!(out, "{kind} {} {}", t.name, t.sites.len()).unwrap();
                    for (rel, s) in t.sites.iter().enumerate() {
                        writeln!(
                            out,
                            "{kind}\n{} {} {rel}\n\0 0",
                            s.name,
                            model.assembly_offset(kind) + rel
                        )
                        .unwrap();
                    }
                    out.push_str("1\n");
                }
                writeln!(out, "{k:.20e}\n1\n0").unwrap();
            }
        }
        out
    }

    fn write_record(&self, model: &Model, out: &mut String, product: usize, i: usize, back: bool) {
        let offset = 2 * usize::from(model.compartment.is_some() || model.two_sources());
        let rev = product - model.serial_species_count();
        let absolute = offset + i + rev;
        let converts = self.converts;
        let symmetric = u8::from(self.endpoints[0] == self.endpoints[1]);
        let observed = u8::from(self.observable.is_some());
        let name = self.observable.unwrap_or("");
        if back {
            writeln!(
                out,
                "{} {rev}\n1 {symmetric} 0 0\n{observed} {name}\n{i}\n0",
                absolute + 1
            )
            .unwrap();
        } else {
            writeln!(out, "{absolute} {i} nonspecified").unwrap();
            if converts {
                writeln!(
                    out,
                    "2 0 0 1\n{observed} {name} twoStates\n0 -1 0 {:.20e} {:.20e}",
                    self.range, self.cooperation
                )
                .unwrap();
            } else {
                writeln!(
                    out,
                    "1 {symmetric} 0 0\n{observed} {name} {}\n1 {rev} 0 {:.20e} {:.20e}",
                    self.label, self.range, self.cooperation
                )
                .unwrap();
            }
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
            if bound && converts {
                writeln!(out, "2 {} {}", self.endpoints[0].2, self.endpoints[1].2 + 1).unwrap();
            } else if bound {
                writeln!(out, "1 {product}").unwrap();
            } else {
                writeln!(out, "2 {} {}", self.endpoints[0].2, self.endpoints[1].2).unwrap();
            }
        }
        for bound in [back, !back] {
            out.push_str("2\n");
            for (kind, rel, absolute) in self.endpoints {
                let name = &model.templates[kind].sites[rel].name;
                let state = usize::from(converts && bound && kind == 0);
                let label = model.templates[kind].sites[rel]
                    .states
                    .get(state)
                    .map_or("\0", String::as_str);
                let abs = if bound && !converts {
                    product
                } else {
                    absolute + state
                };
                writeln!(
                    out,
                    "{kind}\n{name} {abs} {rel}\n{label} {}",
                    u8::from(bound && !converts)
                )
                .unwrap();
            }
        }
        writeln!(out, "{}", self.rates.len()).unwrap();
        for rate in &self.rates {
            writeln!(out, "{:.20e}\n2", rate.values[usize::from(back)]).unwrap();
            for ((kind, _, _), conditions) in self.endpoints.into_iter().zip(&rate.auxiliary) {
                writeln!(out, "{}", conditions.len()).unwrap();
                for &(other, occupied) in conditions {
                    // Auxiliary sites always use their free species ID.
                    let name = &model.templates[kind].sites[other].name;
                    writeln!(
                        out,
                        "{kind} {name} {} {other} \0 {}",
                        model.assembly_offset(kind) + other,
                        u8::from(occupied)
                    )
                    .unwrap();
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
