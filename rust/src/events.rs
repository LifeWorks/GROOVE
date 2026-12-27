//! Time-sampled association counts and per-step bond changes.
use crate::{output::decimal, Simulation};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, BufWriter, Write},
    path::Path,
};

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Action {
    Bond,
    Break,
}

#[derive(Clone, Copy)]
struct End {
    kind: usize,
    index: u64,
    site: usize,
}

#[derive(Clone)]
pub(crate) struct BondChange {
    action: Action,
    ends: [End; 2],
}

impl BondChange {
    pub(crate) fn point(action: Action, points: [(usize, u64); 2]) -> Self {
        Self {
            action,
            ends: points.map(|(kind, index)| End {
                kind,
                index,
                site: 0,
            }),
        }
    }

    pub(crate) fn write(
        &self,
        out: &mut impl Write,
        model: &crate::Model,
        step: u64,
    ) -> io::Result<()> {
        let action = match self.action {
            Action::Bond => "BOND",
            Action::Break => "BREAK",
        };
        let [a, b] = self.ends;
        let t = &model.templates;
        writeln!(
            out,
            "ITR:{step},{action},{},{},{},{},{},{}",
            t[a.kind].name, a.index, a.site, t[b.kind].name, b.index, b.site
        )
    }
}

impl Simulation<'_> {
    // The point observable is the number of currently bound products.
    // Several distinct reactions may contribute to one label.
    fn point_label(&self, a: crate::Endpoint, b: crate::Endpoint) -> Option<&str> {
        self.model
            .rules
            .pair
            .as_ref()?
            .lookup(
                &self.particles[self.slot(a.particle)],
                &self.particles[self.slot(b.particle)],
            )?
            .observable
            .as_deref()
    }

    // Serial checkpoints combine all contributions for a name. During
    // import the edit counters are still empty, giving just the bond term.
    pub(crate) fn point_observables(&self) -> BTreeMap<&str, i128> {
        let mut labels = BTreeMap::new();
        if let Some(rules) = &self.model.rules.pair {
            for rule in &rules.entries {
                if let Some(label) = rule.observable.as_deref() {
                    labels.insert(label, 0);
                }
            }
            let declarations = self
                .model
                .rules
                .population_observations()
                .chain(self.model.rules.state_observations());
            for (_, label, _, _) in declarations {
                labels.insert(label, 0);
            }
            // Count each counter once even when several declarations
            // share its label or represent opposite directions.
            for (&name, value) in &mut labels {
                *value = i128::from(self.sites.switches.get(name).copied().unwrap_or(0))
                    + i128::from(self.sites.contact_counts.get(name).copied().unwrap_or(0));
            }
        }
        if !labels.is_empty() {
            for &(a, b) in &self.complexes.dynamic_bonds {
                if let Some(label) = self.point_label(a, b) {
                    *labels.entry(label).or_default() += 1;
                }
            }
        }
        labels
    }
}

impl Simulation<'_> {
    fn event_end(&self, e: crate::Endpoint) -> End {
        End {
            kind: self.particles[self.slot(e.particle)].kind,
            index: e.particle.0 + u64::from(self.model.uses_implicit_surface()),
            site: e.site,
        }
    }

    pub(crate) fn log_change(&mut self, action: Action, ends: [crate::Endpoint; 2]) {
        if self.model.bond_log || self.model.point_transitions() {
            self.bond_changes.push(BondChange {
                action,
                ends: ends.map(|e| self.event_end(e)),
            });
        }
    }

    pub(crate) fn log_surface(&mut self, action: Action, i: usize, site: usize) {
        if self.model.bond_log {
            let p = &self.particles[i];
            self.bond_changes.push(BondChange {
                action,
                ends: [
                    End {
                        kind: p.kind,
                        index: p.id.0 + 1,
                        site,
                    },
                    End {
                        kind: 0,
                        index: 0,
                        site: 0,
                    },
                ],
            });
        }
    }

    // The point solver can restore individual releases after an overlap.
    // Only committed events contribute to point lifetime and size tables.
    // Read IDs before compacting any particles removed on release.
    pub(crate) fn record_point_changes(&mut self, before: &Self) -> crate::Result<()> {
        let mut tables = before.sites.transitions.clone();
        for table in tables.0.iter_mut().flatten() {
            table.clocks.resize(self.population(), self.iteration);
        }
        for change in &self.bond_changes {
            let [a, b] = change.ends.map(|e| self.slot(crate::ParticleId(e.index)));
            tables.record(
                &self.particles,
                &before.complexes,
                self.iteration,
                (&[a], &[b]),
                change.action == Action::Bond,
                self.model.optimized,
            )?;
        }
        self.sites.transitions = tables;
        Ok(())
    }

    // Point models have no implicit carrier, so indices equal stable IDs.
    pub(crate) fn discard_canceled_breaks(&mut self) {
        self.bond_changes.retain(|change| {
            change.action != Action::Break
                || !self
                    .complexes
                    .linked(crate::ParticleId(change.ends[0].index))
        });
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Associations {
    pub since: u64,
    pub total: u64,
    pub dimers: [u64; 3],
}

impl Associations {
    pub(crate) fn restore_points(
        since: u64,
        total: u64,
        classes: [bool; 3],
        saved: Option<[u64; 3]>,
    ) -> crate::Result<Self> {
        let dimers = saved.unwrap_or_else(|| classes.map(|active| if active { total } else { 0 }));
        if dimers.iter().copied().try_fold(0u64, u64::checked_add) != Some(total)
            || dimers
                .into_iter()
                .zip(classes)
                .any(|(n, active)| n != 0 && !active)
        {
            return Err("inconsistent association histogram".into());
        }
        Ok(Self {
            since,
            total,
            dimers,
        })
    }
}

impl crate::Model {
    /// Each terminal point identifies its original catalyst until the
    /// first addition introduces a second channel. Count only owned points.
    pub(crate) fn plane_observation<'p>(
        &self,
        points: impl Iterator<Item = &'p crate::simulation::Particle>,
    ) -> Option<(&str, i64)> {
        if !self.state_plane() || self.tracks_plane_conversions() {
            return None;
        }
        let (label, target) = self
            .assembly
            .as_ref()?
            .products
            .iter()
            .find_map(|p| Some((p.observable.as_deref()?, p.contact_change?.target)))?;
        let changed = points
            .filter(|p| p.kind == 0 && p.states[0] == target)
            .count();
        Some((label, changed as i64))
    }
}

impl Simulation<'_> {
    pub(crate) fn plane_state_observation(&self) -> Option<(&str, i64)> {
        self.model.plane_observation(self.particles.iter())
    }

    /// Number of successful dynamic associations since the counter origin.
    /// Dissociation does not decrement the cumulative total.
    pub fn association_count(&self) -> u64 {
        self.associations.total
    }

    /// Successful point bonds in solution, between solution and membrane,
    /// and on the membrane. Free contact conversions do not form dimers.
    pub fn point_association_counts(&self) -> Option<[u64; 3]> {
        self.model
            .rules
            .pair
            .as_ref()
            .map(|_| self.associations.dimers)
    }

    /// First iteration covered by the counter. Zero for a fresh run.
    /// A v3 snapshot has no counter, so its iteration becomes the origin.
    pub fn association_origin(&self) -> u64 {
        self.associations.since
    }
}

pub(crate) struct EventTables {
    pairs: BufWriter<File>,
    events: BufWriter<File>,
    changes: Option<BufWriter<File>>,
    observables: Option<BufWriter<File>>,
    labels: BTreeMap<String, i64>,
    // One column per unordered pair of types, shared across site states.
    columns: BTreeMap<[usize; 2], usize>,
}

impl EventTables {
    pub fn new(dir: &Path, sim: &Simulation<'_>) -> io::Result<Self> {
        Self::open(dir, sim, None)
    }

    pub(crate) fn open(dir: &Path, sim: &Simulation<'_>, rank: Option<usize>) -> io::Result<Self> {
        let create = |name: &str| {
            let suffix = rank.map_or_else(String::new, |r| format!("_{r}"));
            File::create(dir.join(format!("{name}{suffix}.dat")))
        };
        let mut pairs = BufWriter::new(create("bound_pair_time")?);
        let events = BufWriter::new(create("event_counters_time")?);
        let mut columns = BTreeMap::new();
        let mut labels = sim.sites.switches.clone();
        if let Some(rules) = &sim.model.rules.pair {
            for rule in &rules.entries {
                if let Some(label) = &rule.observable {
                    labels.insert(label.clone(), 0);
                }
                let mut key = rule.reactants.map(|p| p.kind);
                key.sort_unstable();
                columns.insert(key, 0);
            }
        }
        if sim.model.uses_implicit_surface() && sim.model.reservoir().is_none() {
            if let Some(label) = sim
                .model
                .implicit
                .as_ref()
                .and_then(|s| s.change.as_ref())
                .and_then(|c| c.label.as_ref())
            {
                labels.insert(label.clone(), 0);
            }
            columns.insert([0, 1], 0);
        }
        if let Some(rule) = &sim.model.assembly {
            for p in &rule.products {
                if let Some(label) = &p.observable {
                    labels.insert(label.clone(), 0);
                }
                let mut key = p.kinds;
                key.sort_unstable();
                columns.insert(key, 0);
            }
        }
        write!(pairs, "TIME(s)\t")?;
        for [a, b] in columns.keys() {
            let t = &sim.model.templates;
            write!(pairs, "'{},{}'\t", t[*a].name, t[*b].name)?;
        }
        writeln!(pairs,"Nloops\tnOverlapPartner\tnOverlapSystem\tnOverlapSpanBox\tnDisplace2D\tnDisplace3D\tnDisplace3Dto2D\tnAssocSuccess")?;
        if rank.is_none() && sim.association_origin() != 0 {
            std::fs::write(
                dir.join("event_counter_origin.txt"),
                format!("{}\n", sim.association_origin()),
            )?;
        }
        // The serial writer creates an empty file even with no labels.
        let file = create("observables_time")?;
        let observables = if labels.is_empty() {
            None
        } else {
            let mut out = BufWriter::new(file);
            write!(out, "Time (s)")?;
            for label in labels.keys() {
                write!(out, ",{label}")?;
            }
            writeln!(out)?;
            Some(out)
        };
        let changes = sim
            .model
            .bond_log
            .then(|| create("assoc_dissoc_time").map(BufWriter::new))
            .transpose()?;
        Ok(Self {
            changes,
            labels,
            observables,
            pairs,
            events,
            columns,
        })
    }

    pub fn record_changes(&mut self, sim: &Simulation<'_>) -> io::Result<()> {
        self.selected_changes(sim, true, |_| true)
    }

    pub(crate) fn selected_changes(
        &mut self,
        sim: &Simulation<'_>,
        writer: bool,
        owns: impl Fn(usize) -> bool,
    ) -> io::Result<()> {
        if let Some(out) = &mut self.changes {
            for change in &sim.bond_changes {
                // Attribute the line to the first surviving endpoint. A
                // removed pair with no live owner belongs to the writer.
                let slot = change.ends.iter().find_map(|p| {
                    let id = p
                        .index
                        .checked_sub(u64::from(sim.model.uses_implicit_surface()))?;
                    crate::turnover::point_slot(&sim.particles, crate::ParticleId(id))
                });
                if slot.map_or(writer, &owns) {
                    change.write(out, sim.model, sim.iteration)?;
                }
            }
        }
        Ok(())
    }

    pub fn record(&mut self, sim: &Simulation<'_>) -> io::Result<()> {
        self.record_selected(sim, true, None)
    }

    // Current populations follow the owner of the complete component.
    // The deterministic decision stream has one owner for global history.
    pub(crate) fn record_selected(
        &mut self,
        sim: &Simulation<'_>,
        writer: bool,
        owner: Option<&dyn Fn(usize) -> bool>,
    ) -> io::Result<()> {
        let include = |slot: usize| owner.is_none_or(|f| f(slot));
        let time = decimal(sim.time_seconds());
        write!(self.pairs, "{time}\t")?;
        for n in self.columns.values_mut() {
            *n = 0;
        }
        for n in self.labels.values_mut() {
            *n = 0;
        }
        if writer {
            for (name, value) in &sim.sites.switches {
                *self.labels.get_mut(name).expect("known switch observable") = *value;
            }
            if let Some((label, changed)) = sim.plane_state_observation() {
                *self.labels.get_mut(label).expect("state observable") += changed;
            }
        }
        if let Some(plane) = sim.model.reservoir() {
            let products = &sim.model.assembly.as_ref().unwrap().products;
            for (i, (p, &attached)) in sim.particles.iter().zip(&sim.sites.attached).enumerate() {
                if !attached || !include(i) {
                    continue;
                }
                if let Some(label) = &products[plane.bound_product(sim, i)].observable {
                    *self.labels.get_mut(label).expect("known observable") += i64::from(attached);
                }
                *self
                    .columns
                    .get_mut(&[0, p.kind])
                    .expect("reservoir column") += sim.anchors(&[i]);
            }
        } else if sim.model.uses_implicit_surface() {
            let attached = sim
                .sites
                .attached
                .iter()
                .enumerate()
                .filter(|(i, v)| **v && include(*i))
                .count();
            self.columns.insert([0, 1], attached);
            if let Some(label) = sim
                .model
                .implicit
                .as_ref()
                .and_then(|s| s.change.as_ref())
                .and_then(|c| c.label.as_ref())
            {
                *self.labels.get_mut(label).expect("lipid observable") = if writer {
                    sim.sites.lipid_conversions
                } else {
                    0
                };
            }
        }
        for &(a, b) in &sim.complexes.dynamic_bonds {
            if !include(sim.slot(a.particle)) {
                continue;
            }
            if let Some(label) = sim
                .model
                .assembly
                .as_ref()
                .and_then(|r| r.lookup(sim, [a, b]))
                .and_then(|p| p.observable.as_deref())
                .or_else(|| {
                    if self.labels.is_empty() {
                        None
                    } else {
                        sim.point_label(a, b)
                    }
                })
            {
                *self.labels.get_mut(label).expect("known observable") += 1;
            }
            let mut key = [a, b].map(|e| sim.particles[sim.slot(e.particle)].kind);
            key.sort_unstable();
            *self
                .columns
                .get_mut(&key)
                .expect("validated bond has a rule") += 1;
        }
        // The serial writer emits a zero-time sample only for a single label.
        if let Some(out) = self
            .observables
            .as_mut()
            .filter(|_| sim.iteration != 0 || self.labels.len() == 1)
        {
            write!(out, "{time}")?;
            for (name, &n) in &self.labels {
                // The serial header writes a literal zero for the single
                // label, even if the initial switch count includes copies.
                let value = if sim.iteration == 0 && !sim.sites.switches.is_empty() {
                    0
                } else {
                    i128::from(n)
                        + if writer {
                            i128::from(sim.sites.contact_counts.get(name).copied().unwrap_or(0))
                        } else {
                            0
                        }
                };
                write!(out, ",{value}")?;
            }
            writeln!(out)?;
        }
        for n in self.columns.values() {
            write!(self.pairs, "{n}\t")?;
        }
        // Single-site points cannot close loops or attempt oriented joins.
        // Free-motion retries are not rejected associations.
        let hits = if writer { sim.association_count() } else { 0 };
        let loops = if !sim.model.uses_assembly() {
            0
        } else if owner.is_some() {
            let edges = sim
                .links()
                .filter(|(a, _)| include(sim.slot(a.particle)))
                .count();
            let joins = sim
                .complexes
                .groups
                .iter()
                .filter(|g| include(g[0]))
                .map(|g| g.len() - 1)
                .sum::<usize>();
            edges - joins
        } else {
            sim.complexes.len() + sim.complex_count() - sim.population()
        };
        let [partner, system, span, bulk, mixed, plane] =
            if writer { sim.sites.rejected } else { [0; 6] };
        writeln!(
            self.pairs,
            "{loops}\t{partner}\t{system}\t{span}\t{plane}\t{bulk}\t{mixed}\t{hits}"
        )?;
        writeln!(self.events, "time (s): {time}")?;
        if !writer {
            return Ok(());
        }
        if sim.model.uses_assembly() {
            for (i, n) in sim.sites.sizes.iter().enumerate() {
                if *n == 0 {
                    continue;
                }
                let (dimension, i) = if sim.model.uses_localization() {
                    let stride = sim.model.event_stride();
                    (["3D", "3Dto2D", "2D"][i / stride], i % stride)
                } else {
                    ("3D", i)
                };
                let label = match i {
                    0 => "dimers".to_owned(),
                    1..=9 => format!("n={i}"),
                    19 => "n>100".to_owned(),
                    _ => format!("n={} to {}", (i - 9) * 10, (i - 9) * 10 + 9),
                };
                writeln!(self.events, "{dimension} {label}: {n}")?;
            }
        } else if let Some(dimers) = sim.point_association_counts() {
            for (dimension, n) in ["3D", "3Dto2D", "2D"].into_iter().zip(dimers) {
                if n != 0 {
                    writeln!(self.events, "{dimension} dimers: {n}")?;
                }
            }
        } else if hits > 0 {
            let dimension = if sim.model.is_planar() {
                "2D"
            } else if sim.model.is_mixed() {
                "3Dto2D"
            } else {
                "3D"
            };
            writeln!(self.events, "{dimension} dimers: {hits}")?;
        }
        Ok(())
    }

    pub fn flush(&mut self) -> io::Result<()> {
        if let Some(out) = &mut self.observables {
            out.flush()?;
        }
        if let Some(out) = &mut self.changes {
            out.flush()?;
        }
        self.pairs.flush()?;
        self.events.flush()
    }
}
