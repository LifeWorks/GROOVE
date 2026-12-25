//! Serial point state conversions. One declared reverse record may
//! correspond to a second active channel or to a zero-rate direction.
use super::{pairs::compatible_survival, Model, Particle, Result};
use crate::{
    reaction::{PairRule, PairRules, Pattern},
    Encounter,
};
use std::fmt::Write;

struct Contact<'a> {
    rule: &'a PairRule,
    forward: usize,
    absolute: usize,
    reverse: Option<usize>,
    back_rate: f64,
}

impl Contact<'_> {
    fn endpoints(&self, product: bool) -> [Pattern; 2] {
        let to = self.rule.state_product.expect("point conversion");
        self.rule
            .reactants
            .map(|p| if product && p.kind == to.kind { to } else { p })
    }

    fn write(&self, out: &mut String, model: &Model, offsets: &[usize], back: bool) {
        let r = self.rule;
        let rel = self.forward;
        let obs = r
            .observable
            .as_ref()
            .map_or_else(|| "0".to_string(), |name| format!("1 {name}"));
        if back {
            let Some(rev) = self.reverse else {
                return;
            };
            writeln!(out, "{} {rev}\n2 0 0 1\n{obs}\n{rel}\n0", self.absolute + 1).unwrap();
        } else {
            let reverse = self
                .reverse
                .map_or_else(|| "0 -1".to_string(), |i| format!("1 {i}"));
            let name = r.label.as_deref().unwrap_or("nonspecified");
            writeln!(
                out,
                "{} {rel} {name}\n2 0 0 1\n{obs} twoStates",
                self.absolute
            )
            .unwrap();
            writeln!(out, "{reverse} 0 {:.20e} 1.0", r.same_complex_radius).unwrap();
            writeln!(out, "{:.20e}\n{:.20e}", r.surface_length, r.capture_area).unwrap();
            writeln!(
                out,
                "{:.20e} nan nan nan nan nan\n0.0 0.0 1.0\n0.0 0.0 1.0\n0\n0",
                r.kernel.radius()
            )
            .unwrap();
        }
        let absolute = |p: Pattern| offsets[p.kind] + p.state.unwrap_or(0);
        for product in [back, !back] {
            let [a, b] = self.endpoints(product).map(absolute);
            writeln!(out, "2 {a} {b}").unwrap();
        }
        for product in [back, !back] {
            out.push_str("2\n");
            for p in self.endpoints(product) {
                let site = &model.templates[p.kind].sites[0];
                let label = site
                    .states
                    .get(p.state.unwrap_or(0))
                    .map_or("\0", String::as_str);
                writeln!(
                    out,
                    "{}\n{} {} 0\n{label} 0",
                    p.kind,
                    site.name,
                    absolute(p)
                )
                .unwrap();
            }
        }
        let rate = if back {
            self.back_rate
        } else {
            r.serial_rates[0]
        };
        writeln!(out, "1\n{rate:.20e}\n2\n0\n0").unwrap();
    }
}

impl PairRules {
    pub(crate) fn serial_products(&self) -> usize {
        self.entries
            .iter()
            .filter(|r| r.state_product.is_none())
            .count()
    }

    fn declarations(&self) -> impl Iterator<Item = Contact<'_>> {
        let mut reverse = 0;
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, r)| !r.reverse_switch)
            .enumerate()
            .map(move |(forward, (i, rule))| {
                let absolute = forward + reverse;
                let back = rule.reversible_switch.then(|| {
                    let relative = reverse;
                    reverse += 1;
                    relative
                });
                let back_rate = self
                    .entries
                    .get(i + 1)
                    .filter(|r| r.reverse_switch)
                    .map_or(0., |r| r.serial_rates[0]);
                Contact {
                    rule,
                    absolute,
                    forward,
                    reverse: back,
                    back_rate,
                }
            })
    }

    pub(crate) fn contact_records(&self, model: &Model) -> String {
        let offsets = model.serial_state_offsets();
        let n = self.declarations().count();
        let back = self.declarations().filter(|r| r.reverse.is_some()).count();
        let mut out = format!(
            "{} {n} {back} 0 0 {}\n",
            n + back,
            model.serial_species_count()
        );
        for direction in [false, true] {
            for rule in self.declarations() {
                rule.write(&mut out, model, &offsets, direction);
            }
        }
        out
    }

    // The unchanged catalyst has one entry for a reversible pair.
    // Its partner is the state on the left side of the declaration.
    pub(super) fn contact_site(
        &self,
        kind: usize,
        state: usize,
        offsets: &[usize],
    ) -> (Vec<usize>, Vec<usize>, String) {
        let mut partners = Vec::new();
        let mut indices = Vec::new();
        let mut changes = String::new();
        for d in self.declarations() {
            let Some(i) = d.rule.reactants.iter().position(|p| p.kind == kind) else {
                continue;
            };
            let from = d.rule.reactants[i];
            if from.state.unwrap_or(0) != state
                && (d.reverse.is_none() || d.endpoints(true)[i].state != Some(state))
            {
                continue;
            }
            let other = d.rule.reactants[1 - i];
            partners.push(offsets[other.kind] + other.state.unwrap_or(0));
            indices.push(d.forward);
            let back = d.reverse.map_or(-1, |i| i as i64);
            write!(changes, " {} {back}", d.forward).unwrap();
        }
        partners.sort_unstable();
        let changes = format!("{}{changes}", indices.len());
        (partners, indices, changes)
    }

    // The original writer keeps the encounter from the input state
    // for one step. Determine its channel from the stored survival.
    pub(super) fn contact_history(
        &self,
        a: &Particle,
        b: &Particle,
        distance: f64,
        weight: f64,
        survival: f64,
        source: Option<usize>,
    ) -> Result<Option<Encounter>> {
        if let Some(channel) = source {
            let rule = self
                .entries
                .get(channel)
                .ok_or("unknown PC1 contact source")?;
            let event = rule.kernel.weighted(distance, weight)?;
            if 1. - event.probability() != survival || self.history_source(a, b, event) != source {
                return Err("inconsistent PC1 contact source".into());
            }
            return Ok(Some(event));
        }
        let current = self.index(a, b);
        let mut found = None;
        for (i, r) in self.entries.iter().enumerate() {
            if Some(i) != current {
                let Some(to) = r.state_product else {
                    continue;
                };
                let (changed, partner) = if a.kind == to.kind { (a, b) } else { (b, a) };
                if !changed.matches(to)
                    || !r
                        .reactants
                        .iter()
                        .any(|p| p.kind != to.kind && partner.matches(*p))
                {
                    continue;
                }
            }
            let Ok(event) = r.kernel.weighted(distance, weight) else {
                continue;
            };
            if !compatible_survival(false, event.probability(), survival) {
                continue;
            }
            let retained = current
                .filter(|&j| {
                    self.entries[j].kernel.radius() == r.kernel.radius() && event.probability() < 1.
                })
                .map(|_| event);
            if found.is_some_and(|other| other != retained) {
                return Err("ambiguous C++ contact history source".into());
            }
            found = Some(retained);
        }
        found.ok_or_else(|| "invalid C++ contact survival".into())
    }
}

// PC1 is on the ignored tail of the serial cutoff row. All encounters
// in a step share one rate version, but each has its own input channel.
#[derive(Default)]
pub(super) struct Origin {
    writer: Option<u64>,
    history: Option<u64>,
    pub channels: Option<Vec<usize>>,
}

impl Origin {
    pub(super) fn read(row: &str, requested: Option<u64>, contact: bool) -> Result<Self> {
        let Some((_, tail)) = row.split_once(" PC1 ") else {
            return Ok(Self {
                writer: requested,
                ..Self::default()
            });
        };
        if !contact {
            return Err("unexpected PC1 contact version".into());
        }
        let bad = "invalid PC1 contact version";
        let mut tokens = tail.split_whitespace();
        let mut number = || tokens.next().and_then(|v| v.parse::<u64>().ok()).ok_or(bad);
        let writer = number()?;
        let history = number()?;
        let count = number()?;
        let channels = tokens.map(super::index).collect::<Result<Vec<_>>>()?;
        if count != channels.len() as u64 {
            return Err(bad.into());
        }
        if requested.is_some_and(|id| id != writer) {
            return Err("--cpp-stage disagrees with PC1 writer".into());
        }
        Ok(Self {
            writer: Some(writer),
            history: Some(history),
            channels: Some(channels),
        })
    }

    pub(super) fn tables<'a>(
        &self,
        model: &'a Model,
        records: &super::Rows<'_>,
    ) -> Result<(u64, &'a PairRules, &'a PairRules)> {
        let current = model.rules.pair.as_ref().expect("point model");
        let versions = || {
            std::iter::once((model.fingerprint, current, false)).chain(
                model
                    .before_rates
                    .iter()
                    .flat_map(|p| p.iter())
                    .map(|p| (p.fingerprint, &p.rules, p.history_only)),
            )
        };
        let mut matches = versions().filter(|&(id, r, history_only)| {
            !history_only
                && self.writer.is_none_or(|target| target == id)
                && super::binary::check(super::Rows(records.0.clone()), &r.contact_records(model))
                    .is_ok()
        });
        let (writer, table, _) = matches
            .next()
            .ok_or("C++ contact writer or reaction mismatch")?;
        if matches.next().is_some() {
            return Err("ambiguous contact rate history, supply --cpp-stage N".into());
        }
        let history = if let Some(source) = self.history {
            versions()
                .skip_while(|(id, _, _)| *id != writer)
                .find(|(id, _, _)| *id == source)
                .map(|(_, rules, _)| rules)
                .ok_or("unknown PC1 contact history table")?
        } else {
            table
        };
        Ok((writer, table, history))
    }
}

impl crate::Simulation<'_> {
    pub(crate) fn write_contact_source(
        &self,
        out: &mut impl std::io::Write,
        rules: &PairRules,
    ) -> std::io::Result<()> {
        let id = self.model.fingerprint;
        let (source, table) = if self.history_matches(rules) {
            (id, rules)
        } else {
            self.model
                .before_rates
                .iter()
                .flat_map(|p| p.iter())
                .find(|p| self.history_matches(&p.rules))
                .map(|p| (p.fingerprint, &p.rules))
                .ok_or_else(|| std::io::Error::other("unknown contact history table"))?
        };
        write!(out, " PC1 {id} {source} {}", self.history.len())?;
        for (&(a, b), &event) in &self.history {
            let channel = table
                .history_source(
                    &self.particles[self.slot(a)],
                    &self.particles[self.slot(b)],
                    event,
                )
                .ok_or_else(|| std::io::Error::other("missing contact source channel"))?;
            write!(out, " {channel}")?;
        }
        Ok(())
    }
}
