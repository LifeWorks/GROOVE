//! Serial point state conversions. One declared reverse record may
//! correspond to a second active channel or to a zero-rate direction.
use super::{pairs::compatible_survival, Model, Particle, PointForward, Result};
use crate::{
    reaction::{Coupling, PairRule, PairRules, Pattern, ReleaseAction},
    Encounter,
};
use std::{collections::BTreeMap, fmt::Write};

// The file has independent forward, reverse and product spaces. A
// conversion can have a reverse record without a second active channel.
// Only a binding contributes a species to the bond pools.
enum Record<'a> {
    Pair(Declaration<'a>),
    Free {
        change: &'a Coupling,
        absolute: usize,
        forward: usize,
    },
}

struct Declaration<'a> {
    rule: &'a PairRule,
    channel: usize,
    forward: usize,
    absolute: usize,
    reverse: Option<usize>,
    product: Option<usize>,
    back_rate: f64,
}

impl Declaration<'_> {
    fn endpoints(&self, product: bool) -> [Pattern; 2] {
        let mut endpoints = self.rule.reactants;
        if let (true, Some(to)) = (product, self.rule.state_product) {
            for p in &mut endpoints {
                if p.kind == to.kind {
                    *p = to;
                }
            }
        }
        endpoints
    }

    fn write(
        &self,
        out: &mut String,
        model: &Model,
        offsets: &[usize],
        changes: &BTreeMap<usize, (usize, usize, usize)>,
        back: bool,
    ) {
        let r = self.rule;
        let rel = self.forward;
        let obs = r
            .observable
            .as_ref()
            .map_or_else(|| "0".to_string(), |name| format!("1 {name}"));
        let abs_product = self.product.map(|i| model.serial_species_count() + i);
        let class = if self.product.is_some() {
            let symmetric = usize::from(r.reactants[0] == r.reactants[1]);
            format!("1 {symmetric} 0 0")
        } else {
            "2 0 0 1".to_string()
        };
        if back {
            let Some(rev) = self.reverse else {
                return;
            };
            writeln!(out, "{} {rev}\n{class}\n{obs}\n{rel}", self.absolute + 1).unwrap();
        } else {
            let reverse = self
                .reverse
                .map_or_else(|| "0 -1".to_string(), |i| format!("1 {i}"));
            let name = r.label.as_deref().unwrap_or("nonspecified");
            let label = if self.product.is_some() {
                r.product.as_str()
            } else {
                "twoStates"
            };
            writeln!(
                out,
                "{} {rel} {name}\n{class}\n{obs} {label}",
                self.absolute
            )
            .unwrap();
            writeln!(out, "{reverse} 0 {:.20e} 1.0", r.same_complex_radius).unwrap();
            writeln!(out, "{:.20e}\n{:.20e}", r.surface_length, r.capture_area).unwrap();
            writeln!(
                out,
                "{:.20e} nan nan nan nan nan\n0.0 0.0 1.0\n0.0 0.0 1.0\n0",
                r.kernel.radius()
            )
            .unwrap();
        }
        if let Some(c) = &r.coupling {
            let (abs, relative, class) = changes[&c.line];
            writeln!(
                out,
                "1 {abs} {relative} {class} {} {:.20e}",
                c.label, c.chance
            )
            .unwrap();
        } else {
            out.push_str("0\n");
        }
        let absolute = |p: Pattern| offsets[p.kind] + p.state.unwrap_or(0);
        for product in [back, !back] {
            if let (true, Some(id)) = (product, abs_product) {
                writeln!(out, "1 {id}").unwrap();
            } else {
                let [a, b] = self.endpoints(product).map(absolute);
                writeln!(out, "2 {a} {b}").unwrap();
            }
        }
        for product in [back, !back] {
            out.push_str("2\n");
            let bound = abs_product.filter(|_| product);
            for p in self.endpoints(product) {
                let site = &model.templates[p.kind].sites[0];
                let label = site
                    .states
                    .get(p.state.unwrap_or(0))
                    .map_or("\0", String::as_str);
                writeln!(
                    out,
                    "{}\n{} {} 0\n{label} {}",
                    p.kind,
                    site.name,
                    bound.unwrap_or_else(|| absolute(p)),
                    usize::from(bound.is_some())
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

    fn declarations(&self) -> impl Iterator<Item = Record<'_>> {
        let mut reverse = 0;
        let mut products = 0;
        self.serial_forwards()
            .into_iter()
            .enumerate()
            .map(move |(forward, record)| {
                let line = match record {
                    PointForward::Change(c) => c.line,
                    PointForward::Pair(i) => self.entries[i].line,
                };
                let absolute =
                    forward + reverse + self.population.serial.partition_point(|r| r.line < line);
                let i = match record {
                    PointForward::Change(change) => {
                        return Record::Free {
                            change,
                            absolute,
                            forward,
                        }
                    }
                    PointForward::Pair(i) => i,
                };
                let rule = &self.entries[i];
                let product = rule.state_product.is_none().then(|| {
                    let index = products;
                    products += 1;
                    index
                });
                let back = rule.reversible.then(|| {
                    let relative = reverse;
                    reverse += 1;
                    relative
                });
                let back_rate = if product.is_some() {
                    rule.serial_rates[1]
                } else {
                    self.entries
                        .get(i + 1)
                        .filter(|r| r.reverse_switch)
                        .map_or(0., |r| r.serial_rates[0])
                };
                Record::Pair(Declaration {
                    rule,
                    channel: i,
                    product,
                    absolute,
                    forward,
                    reverse: back,
                    back_rate,
                })
            })
    }

    // Indexed by product ID relative to the first bound species.
    pub(crate) fn serial_bindings(&self) -> impl Iterator<Item = (usize, Option<usize>)> + '_ {
        self.declarations().filter_map(|record| {
            let Record::Pair(d) = record else { return None };
            d.product.map(|_| (d.channel, d.reverse))
        })
    }

    pub(crate) fn contact_records(&self, model: &Model) -> String {
        let offsets = model.serial_state_offsets();
        let mut front = String::new();
        let mut rear = String::new();
        let (mut n, mut back) = (0, 0);
        // A binding can target a later free change. Count serialized
        // declarations, including inactive reverse records, exactly once.
        let records: Vec<_> = self.declarations().collect();
        let changes = records
            .iter()
            .filter_map(|record| match record {
                Record::Free {
                    change,
                    absolute,
                    forward,
                } => Some((change.line, (*absolute, *forward, 0))),
                Record::Pair(_) => None,
            })
            .chain(
                self.population
                    .serial
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.child.is_none())
                    .map(|(i, r)| (r.line, (self.serial_edit_absolute(i), i, 4))),
            )
            .collect();
        for record in records {
            n += 1;
            match record {
                Record::Pair(rule) => {
                    back += usize::from(rule.reverse.is_some());
                    rule.write(&mut front, model, &offsets, &changes, false);
                    rule.write(&mut rear, model, &offsets, &changes, true);
                }
                Record::Free {
                    change,
                    absolute,
                    forward,
                } => {
                    let ReleaseAction::Change(to) = change.action else {
                        unreachable!("removals are population edits")
                    };
                    let mut data = Vec::new();
                    model
                        .cpp_state_change(
                            &mut data,
                            (absolute, forward, &change.label),
                            offsets[change.source.kind],
                            change.source,
                            to,
                            change.free_rate,
                        )
                        .expect("write a compiled free point record");
                    front.push_str(std::str::from_utf8(&data).expect("text reaction"));
                }
            }
        }
        let edits = self.population.serial.len();
        format!(
            "{} {n} {back} {edits} 0 {}\n{front}{rear}{}",
            n + back + edits,
            model.serial_species_count() + self.serial_products(),
            model.pair_edits(self)
        )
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
        let mut count = 0;
        let matches = |p: Pattern| p.kind == kind && p.state.unwrap_or(0) == state;
        for record in self.declarations() {
            let d = match record {
                Record::Pair(d) => d,
                Record::Free {
                    change, forward, ..
                } => {
                    if matches(change.source) {
                        count += 1;
                        write!(changes, " {forward} -1").unwrap();
                    }
                    continue;
                }
            };
            let from = d.rule.reactants.into_iter().position(matches);
            let Some(i) = from.or_else(|| {
                d.reverse?;
                d.endpoints(true).into_iter().position(matches)
            }) else {
                continue;
            };
            let other = d.rule.reactants[1 - i];
            partners.push(offsets[other.kind] + other.state.unwrap_or(0));
            indices.push(d.forward);
            if d.product.is_none() {
                count += 1;
                // The product site lists the backward reaction first.
                // The unchanged catalyst is always a forward reactant.
                if from.is_some() {
                    let back = d.reverse.map_or(-1, |i| i as i64);
                    write!(changes, " {} {back}", d.forward).unwrap();
                } else {
                    write!(changes, " {} {}", d.reverse.unwrap(), d.forward).unwrap();
                }
            }
        }
        partners.sort_unstable();
        let changes = format!("{count}{changes}");
        (partners, indices, changes)
    }

    // The original writer keeps the encounter from the input state
    // for one step. Determine its channel from the stored survival.
    pub(super) fn contact_history(
        &self,
        a: &Particle,
        b: &Particle,
        [distance, weight, survival]: [f64; 3],
        source: Option<usize>,
        isolated: bool,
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
                // With two isolated membrane points, a conversion at
                // this encounter would have left both at the reaction
                // radius. A more distant final pair rules it out, even
                // when both survival values fit the planar tolerance.
                if isolated
                    && current.is_some()
                    && matches!(r.kernel, crate::pair::Kernel::Surface(_))
                    && crate::spatial::distance(a.center, b.center)
                        > r.kernel.radius() * (1. + 1e-10)
                {
                    continue;
                }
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
            let planar = matches!(r.kernel, crate::pair::Kernel::Surface(_));
            if !compatible_survival(planar, event.probability(), survival) {
                continue;
            }
            let retained = self
                .history_index(a, b)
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
    pub(super) writer: Option<u64>,
    history: Option<u64>,
    pub channels: Option<Vec<usize>>,
    pub products: Option<Vec<usize>>,
    pub shared: Option<Vec<i64>>,
    pub subtotals: Option<std::collections::BTreeMap<String, (i128, i64)>>,
}

impl Origin {
    pub(super) fn read(row: &str, requested: Option<u64>, contact: bool) -> Result<Self> {
        let (row, products) = if let Some((head, order)) = row.split_once(" PB1 ") {
            let mut fields = order.split_whitespace();
            let count = super::index(fields.next().ok_or("missing PB1 bond count")?)?;
            let ids = fields.map(super::index).collect::<Result<Vec<_>>>()?;
            if count != ids.len() || count < 2 {
                return Err("invalid PB1 bond count".into());
            }
            (head, Some(ids))
        } else {
            (row, None)
        };
        let (row, shared) = if let Some((head, tail)) = row.split_once(" PS1 ") {
            let bad = "invalid PS1 free counters";
            let mut fields = tail.split_whitespace();
            let count = super::index(fields.next().ok_or(bad)?)?;
            let values = fields
                .map(|s| s.parse::<i64>().map_err(|_| bad))
                .collect::<std::result::Result<Vec<_>, _>>()?;
            if count == 0 || values.len() != count {
                return Err(bad.into());
            }
            (head, Some(values))
        } else {
            (row, None)
        };
        let Some((_, tail)) = row.split_once(" PC1 ") else {
            if shared.is_some() {
                return Err("PS1 requires a PC1 point writer".into());
            }
            return Ok(Self {
                writer: requested,
                products,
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
            products,
            shared,
            subtotals: None,
        })
    }

    // A standalone input is compiled from the archive, so its fingerprint
    // need not equal the hash of the original input files. Bind the two
    // names only for the same source and history. tables() still compares
    // the complete reaction section, and history() checks every channel.
    pub(super) fn reconstruct(row: &str, base: u64) -> Result<Self> {
        let mut origin = Self::read(row, None, true)?;
        if origin.history != origin.writer {
            return Err("PC1 refers to earlier contact rates. Supply the original model and ordered rate edits".into());
        }
        origin.writer = Some(base);
        origin.history = Some(base);
        Ok(origin)
    }

    // The stock writer has one sum per label. An independent observation
    // from the same cut can provide the missing free contribution. Require
    // both the iteration and the displayed total to prevent pairing it
    // with a different cut. Never override a marked Rust writer.
    pub(super) fn read_subtotals(&mut self, text: &str, iteration: u64) -> Result<()> {
        if self.channels.is_some() {
            return Err("--cpp-free-counts cannot override a PC1 contact writer".into());
        }
        let mut rows = super::Rows(text.lines());
        let bad = "expected step label total free in --cpp-free-counts";
        if rows.fields::<4>()? != ["step", "label", "total", "free"] {
            return Err(bad.into());
        }
        let mut values = std::collections::BTreeMap::new();
        while rows.0.clone().next().is_some() {
            let [step, label, total, free] = rows.fields()?;
            if step.parse::<u64>().map_err(|_| bad)? != iteration {
                return Err("--cpp-free-counts step disagrees with the checkpoint".into());
            }
            let value = (
                total.parse().map_err(|_| bad)?,
                free.parse().map_err(|_| bad)?,
            );
            if values.insert(label.to_owned(), value).is_some() {
                return Err("duplicate label in --cpp-free-counts".into());
            }
        }
        if values.is_empty() {
            return Err("missing rows in --cpp-free-counts".into());
        }
        self.subtotals = Some(values);
        Ok(())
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
    // If the only free reaction opposes every forward contact on this
    // substrate, its count is observable even in an unmarked file.
    // The label increment is contacts + free. The change in the number
    // of points in the free reaction's source state is contacts - free.
    pub(super) fn shared_free_count(
        &self,
        rules: &PairRules,
        label: &str,
        initial: i64,
        combined: i128,
    ) -> Result<Option<i64>> {
        if self.model.before_add.is_some() || rules.population.active() {
            return Ok(None);
        }
        let mut free = rules
            .free_changes
            .values()
            .filter(|c| c.observable.as_deref() == Some(label));
        let Some(change) = free.next() else {
            return Ok(None);
        };
        let kind = change.source.kind;
        if free.next().is_some()
            || rules
                .free_changes
                .values()
                .any(|c| c.source.kind == kind && c.source != change.source)
        {
            return Ok(None);
        }
        let ReleaseAction::Change(to) = change.action else {
            return Ok(None);
        };
        let input = Pattern {
            state: Some(to),
            ..change.source
        };
        for r in &rules.entries {
            let Some(out) = r.state_product else { continue };
            let same_label = r.observable.as_deref() == Some(label);
            if out.kind != kind {
                if same_label {
                    return Ok(None);
                }
                continue;
            }
            let (from, target) = if r.reverse_switch {
                (change.source, input)
            } else {
                (input, change.source)
            };
            if !same_label || out != target || !r.reactants.contains(&from) {
                return Ok(None);
            }
        }
        let template = &self.model.templates[kind];
        let starting = template
            .groups
            .iter()
            .filter(|(_, states)| Some(states[0]) == change.source.state)
            .map(|(n, _)| *n)
            .sum::<usize>();
        let now = self
            .particles
            .iter()
            .filter(|p| p.matches(change.source))
            .count();
        let delta = now as i128 - starting as i128;
        let bad = "inconsistent shared point counts";
        let twice = combined
            .checked_sub(i128::from(initial))
            .and_then(|n| n.checked_sub(delta))
            .ok_or(bad)?;
        if twice < 0
            || twice % 2 != 0
            || twice / 2 > i128::from(self.iteration.saturating_mul(template.copies as u64))
        {
            return Err(bad.into());
        }
        let count = i64::try_from(twice / 2)
            .ok()
            .and_then(|n| initial.checked_add(n))
            .ok_or(bad)?;
        Ok(Some(count))
    }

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
        // The original file stores one total for each label. A shared
        // label needs its free contribution to recover the two native
        // counters. Both maps are sorted by label.
        let shared = self
            .sites
            .switches
            .iter()
            .filter(|(name, _)| self.sites.contact_counts.contains_key(*name));
        let n = shared.clone().count();
        if n != 0 {
            write!(out, " PS1 {n}")?;
            for (_, count) in shared {
                write!(out, " {count}")?;
            }
        }
        Ok(())
    }
}
