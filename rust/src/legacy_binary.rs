//! Shared serial records for reversible binary reactions.
use super::{finite, Model, Result, Rows, Vec3};
use std::fmt::Write;
pub(super) struct Rate {
    pub values: [f64; 2],
    // Relative site index and required occupancy, in declaration order.
    pub auxiliary: crate::site_rules::SerialConditions,
}

pub(super) struct Rule<'a> {
    pub contact_change: Option<crate::site_rules::ContactChange>,
    pub cpp_plane_order: bool,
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
    // Population records follow the binary records and have their own local IDs.
    fn append_population_records(&self, out: &mut String) {
        let offsets = self.serial_state_offsets();
        for (id, row) in self.rules.population_rows.iter().enumerate() {
            let absolute = self.serial_assembly_absolute(row.line);
            self.append_population_record(out, &offsets, (absolute, id), row);
        }
    }

    pub(super) fn append_population_record(
        &self,
        out: &mut String,
        offsets: &[usize],
        (absolute, id): (usize, usize),
        row: &crate::reaction::PopulationRow,
    ) {
        let kind = row.kind;
        let template = &self.templates[kind];
        let source = row.source_radius.is_some();
        let class = if source { 3 } else { 4 };
        let radius = row.source_radius.unwrap_or(1.);
        writeln!(
            out,
            "{} {id}\n{class} 0\n{} {}\n{radius:.20e}\n0\n0",
            absolute,
            u8::from(row.observable.is_some()),
            row.observable.as_deref().unwrap_or("")
        )
        .unwrap();
        for product in [false, true] {
            if product == source {
                writeln!(out, "1\n{kind} {} {}", template.name, template.sites.len()).unwrap();
                for (i, site) in template.sites.iter().enumerate() {
                    // The population record stores the first species of the
                    // site and the required label in separate fields.
                    let state = if template.sites.len() == 1 {
                        row.state
                    } else if source {
                        self.rules.body_births.get(&kind).map(|states| states[i])
                    } else {
                        self.rules
                            .body_sinks
                            .get(&kind)
                            .and_then(|states| states[i])
                    };
                    let label = state
                        .and_then(|s| site.states.get(s))
                        .map_or("\0", String::as_str);
                    let base = template.serial_site_base(offsets[kind], i);
                    writeln!(out, "{kind}\n{} {base} {i}\n{label} 0", site.name).unwrap();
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

impl Rule<'_> {
    pub(super) fn text(&self, model: &Model) -> String {
        Self::records(model, std::slice::from_ref(self))
    }

    pub(super) fn records(model: &Model, rules: &[Self]) -> String {
        let n = rules
            .iter()
            .filter(|r| !r.contact_change.is_some_and(|c| c.reverse))
            .count();
        let changes = &model.rules.changes;
        let switches = (0..changes.len())
            .filter(|&i| model.serial_reverse_change(i))
            .count();
        let forward = n + changes.len() - switches;
        let first = model.serial_species_count();
        let bound = rules.iter().filter(|r| r.contact_change.is_none()).count();
        let conjugates = rules
            .iter()
            .filter(|r| r.contact_change.is_some_and(|c| c.reversible && !c.reverse))
            .count();
        let back = bound + switches + conjugates;
        let edits = model.rules.population_rows.len();
        let transfers = model
            .compartment
            .as_ref()
            .map_or(0, |c| 2 * c.transfers.len());
        let mut out = format!(
            "{} {forward} {back} {edits} {transfers} {}\n",
            transfers + forward + back + edits,
            first + bound
        );
        // Store forward records in declaration order. Reverse records
        // and bound species keep their own dense product numbering.
        let mut entries = vec![String::new(); forward];
        let mut reverse = vec![String::new(); back];
        let mut product = first;
        for (i, rule) in rules.iter().enumerate() {
            if rule.contact_change.is_some_and(|c| c.reverse) {
                continue;
            }
            let rel = model.serial_forward_product(i);
            // Product positions survive a rate replacement even when the
            // new input file starts its own line numbering (#226).
            let extra = model.assembly.as_ref().map_or(0, |a| {
                model.serial_population_and_transfer_count(a.products[i].line)
            });
            let rev = model
                .assembly
                .as_ref()
                .map_or(product - first, |_| model.serial_back_product(i));
            let abs = rel + rev + extra;
            rule.write_record(model, &mut entries[rel], product, (i, rel), false, abs);
            if rule.contact_change.is_none_or(|c| c.reversible) {
                rule.write_record(model, &mut reverse[rev], product, (i, rel), true, abs);
            }
            if rule.contact_change.is_none() {
                product += 1;
            }
        }
        for (j, change) in changes.iter().enumerate() {
            let label = model
                .assembly
                .iter()
                .flat_map(|a| &a.products)
                .find_map(|p| {
                    let c = p.switch_on_release.as_ref()?;
                    let i = c.side;
                    (p.kinds[i] == change.from.kind
                        && p.sites[i] == change.from.site
                        && p.states[i] == change.from.state)
                        .then_some(c.label.as_str())
                })
                .unwrap_or("nonspecified");
            let (abs, rel) = model.serial_forward_change(j);
            let mut records = Vec::new();
            model
                .cpp_state_change(
                    &mut records,
                    (abs, rel, label),
                    model.assembly_offset(change.from.kind),
                    change.from,
                    change.to,
                    change.rates[0].rate,
                )
                .expect("write state records");
            let record = String::from_utf8(records).expect("text records");
            if model.serial_reverse_change(j) {
                reverse[model.serial_change_back(j).expect("conjugate")] = record;
            } else {
                entries[rel] = record;
            }
        }
        for entry in entries {
            out.push_str(&entry);
        }
        for entry in reverse {
            out.push_str(&entry);
        }
        model.append_population_records(&mut out);
        for transfer in model.compartment.iter().flat_map(|c| &c.transfers) {
            let base = model.serial_assembly_absolute(transfer.line);
            // The legacy writer stores all sites, not the selected one.
            // The TX1 extension or legacy paired input supplies omitted fields.
            for (from, k) in transfer.rates.into_iter().enumerate() {
                writeln!(out, "{} 0\n7 0\n0\n0\n0\n1", base + from).unwrap();
                for side in [from, from ^ 1] {
                    let kind = transfer.kinds[side];
                    let t = &model.templates[kind];
                    writeln!(out, "{kind} {} {}", t.name, t.sites.len()).unwrap();
                    for (rel, s) in t.sites.iter().enumerate() {
                        // TransmissionMol stores the base species of each site
                        // and the required label separately in both directions.
                        let label = transfer.states[side]
                            .filter(|_| rel == transfer.sites[side])
                            .map_or("\0", |state| s.states[state].as_str());
                        writeln!(
                            out,
                            "{kind}\n{} {} {rel}\n{label} 0",
                            s.name,
                            t.serial_site_base(model.assembly_offset(kind), rel)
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

    fn write_record(
        &self,
        model: &Model,
        out: &mut String,
        product: usize,
        (index, i): (usize, usize),
        back: bool,
        absolute: usize,
    ) {
        let rev = model.assembly.as_ref().map_or_else(
            || product - model.serial_species_count(),
            |_| model.serial_back_product(index),
        );
        let converts = self.contact_change.is_some();
        let symmetric = u8::from(self.endpoints[0] == self.endpoints[1]);
        let coupling = model
            .assembly
            .as_ref()
            .and_then(|a| {
                let p = &a.products[index];
                let c = p.switch_on_release.as_ref()?;
                let s = c.side;
                let switch = model.rules.changes.iter().position(|change| {
                    (change.from.kind, change.from.site, change.from.state)
                        == (p.kinds[s], p.sites[s], p.states[s])
                })?;
                let (abs, rel) = model.serial_forward_change(switch);
                Some(format!("1 {abs} {rel} 0 {} {:.20e}", c.label, c.chance))
            })
            .unwrap_or_else(|| "0".into());
        let observed = u8::from(self.observable.is_some());
        let name = self.observable.unwrap_or("");
        if back {
            let class = if converts {
                "2 0 0 1".to_owned()
            } else {
                format!("1 {symmetric} 0 0")
            };
            writeln!(
                out,
                "{} {rev}\n{class}\n{observed} {name}\n{i}\n{coupling}",
                absolute + 1
            )
            .unwrap();
        } else {
            writeln!(out, "{absolute} {i} nonspecified").unwrap();
            if let Some(change) = self.contact_change {
                let conjugate = if change.reversible {
                    format!("1 {rev}")
                } else {
                    "0 -1".to_owned()
                };
                writeln!(
                    out,
                    "2 0 0 1\n{observed} {name} twoStates\n{conjugate} 0 {:.20e} {:.20e}",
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
            writeln!(out, "\n{}\n{coupling}", u8::from(self.exclude_bound)).unwrap();
        }
        // The original input reader reorders a plane-first conversion's
        // reactants and both species lists to put the catalyst first.
        // The detailed products keep their declared order (#358).
        let mut reactants = self.endpoints;
        let swapped = self.cpp_plane_order && self.contact_change.is_some_and(|c| c.side == 0);
        if swapped {
            reactants.swap(0, 1);
        }
        for bound in [back, !back] {
            if let Some(change) = self.contact_change.filter(|_| bound) {
                let mut species = reactants.map(|(_, _, abs)| abs);
                let (kind, site, _) = self.endpoints[change.side];
                species[change.side ^ usize::from(swapped)] = model.templates[kind]
                    .serial_site_base(model.assembly_offset(kind), site)
                    + change.target;
                let [a, b] = species;
                writeln!(out, "2 {a} {b}").unwrap();
            } else if bound {
                writeln!(out, "1 {product}").unwrap();
            } else {
                writeln!(out, "2 {} {}", reactants[0].2, reactants[1].2).unwrap();
            }
        }
        for bound in [back, !back] {
            out.push_str("2\n");
            let details = if bound { self.endpoints } else { reactants };
            for (side, (kind, rel, absolute)) in details.into_iter().enumerate() {
                let name = &model.templates[kind].sites[rel].name;
                let template = &model.templates[kind];
                let start = template.serial_site_base(model.assembly_offset(kind), rel);
                let state = self
                    .contact_change
                    .filter(|c| bound && c.side == side)
                    .map_or(absolute - start, |c| c.target);
                let unnamed = bound
                    && template.implicit
                    && model
                        .assembly
                        .as_ref()
                        .is_some_and(|a| a.products[index].unnamed_carrier);
                let label = if unnamed {
                    "\0"
                } else {
                    template.sites[rel]
                        .states
                        .get(state)
                        .map_or("\0", String::as_str)
                };
                let abs = if bound && !converts {
                    product
                } else {
                    start + state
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
                for &(other, occupied, state) in conditions {
                    // Auxiliary sites always use their free species ID.
                    let t = &model.templates[kind];
                    let name = &t.sites[other].name;
                    let label = state.map_or("\0", |s| t.sites[other].states[s].as_str());
                    writeln!(
                        out,
                        "{kind} {name} {} {other} {label} {}",
                        t.serial_site_base(model.assembly_offset(kind), other) + state.unwrap_or(0),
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
