//! Native snapshot with a version, source fingerprint and payload checksum.
//! Decimal floats use Rust's round-trip representation.
use crate::{
    checksum,
    input::{finite, Vec3},
    math::{Rng, WORDS},
    read,
    simulation::Particle,
    Endpoint, Model, ParticleId, Result, Simulation,
};
use std::{
    fmt::Write,
    fs,
    path::Path,
    str::{FromStr, SplitWhitespace},
};

struct Tokens<'a>(SplitWhitespace<'a>);
impl Tokens<'_> {
    fn get<T: FromStr>(&mut self) -> Result<T> {
        self.0
            .next()
            .ok_or("truncated checkpoint")?
            .parse()
            .map_err(|_| "invalid checkpoint field".into())
    }
    fn vector(&mut self) -> Result<Vec3> {
        let mut v = [0.; 3];
        for x in &mut v {
            *x = finite(self.0.next().ok_or("missing coordinate")?)?
        }
        Ok(v)
    }
}
impl Model {
    // A v17 checkpoint always carries one free-site order row per molecule.
    // The compact permutation flags belong to two-site bulk versions 5 and 6.
    fn full_site_order(&self) -> bool {
        self.compartment.is_some() || self.variable_site_count() || self.uses_localization()
    }
}

impl<'a> Simulation<'a> {
    // Every encounter was computed in the same iteration. Axial and
    // planar encounters have no stored 3D kernel, so use their probability
    // to identify the rates needed to reconstruct the next survival weight.
    pub(crate) fn history_matches(&self, rules: &crate::reaction::PairRules) -> bool {
        let switches = rules.contact_switches();
        self.history.iter().all(|(&(a, b), event)| {
            let (p, q) = (&self.particles[self.slot(a)], &self.particles[self.slot(b)]);
            if switches {
                return rules.history_source(p, q, *event).is_some();
            }
            let Some(rule) = rules.lookup(p, q) else {
                return false;
            };
            match rule.kernel {
                crate::pair::Kernel::Bulk(k) => event.kernel == Some(k),
                _ => {
                    rule.kernel
                        .weighted(event.distance(), event.weight())
                        .as_ref()
                        == Ok(event)
                }
            }
        })
    }

    fn write_transition_state(&self, body: &mut String) {
        if self.model.records_transitions() {
            for t in self.sites.transitions.0.iter().flatten() {
                write!(body, "{}", t.last).unwrap();
                for v in &t.clocks {
                    write!(body, " {v}").unwrap();
                }
                body.push('\n');
                for row in &t.matrix {
                    for v in row {
                        write!(body, "{v} ").unwrap();
                    }
                    body.pop();
                    body.push('\n');
                }
                for life in &t.lifetimes {
                    write!(body, "{}", life.len()).unwrap();
                    for v in life {
                        write!(body, " {v}").unwrap();
                    }
                    body.push('\n');
                }
            }
        }
    }

    fn read_transition_state(
        &mut self,
        tokens: &mut Tokens<'_>,
        payload_size: usize,
    ) -> Result<()> {
        let (model, count, iteration, next_id) =
            (self.model, self.population(), self.iteration, self.next_id);
        self.sites.transitions = crate::transitions::Transitions::new(model, count);
        for table in self.sites.transitions.0.iter_mut().flatten() {
            table.last = tokens.get()?;
            if table.last > iteration {
                return Err("future transition event".into());
            }
            for clock in &mut table.clocks {
                *clock = tokens.get()?;
                if *clock > iteration {
                    return Err("future lifetime clock".into());
                }
            }
            for group in &self.complexes.groups {
                if group
                    .iter()
                    .any(|&i| table.clocks[i] != table.clocks[group[0]])
                {
                    return Err("inconsistent component clocks".into());
                }
            }
            for v in table.matrix.iter_mut().flatten() {
                *v = tokens.get()?;
                if *v > iteration.saturating_mul(next_id).saturating_mul(3) {
                    return Err("unreachable transition count".into());
                }
            }
            for times in &mut table.lifetimes {
                let n = tokens.get::<usize>()?;
                if n > payload_size / 2 || n as u64 > iteration.saturating_mul(next_id) {
                    return Err("invalid lifetime count".into());
                }
                for _ in 0..n {
                    let duration = tokens.get()?;
                    if duration > table.last {
                        return Err("invalid lifetime".into());
                    }
                    times.push(duration);
                }
            }
        }
        Ok(())
    }

    fn point_layout(&self, rules: &crate::reaction::PairRules) -> i32 {
        let tables = self.model.point_transitions();
        let rates = self.model.before_rates.is_some();
        if rules.contact_switches() {
            // v28-31 carry the contact source and optional tables/counts.
            // v32-35 also record which rate set generated the encounters.
            let observed = !self.sites.contact_counts.is_empty();
            28 + i32::from(tables) + 2 * i32::from(observed) + 4 * i32::from(rates)
        } else {
            match (tables, rates) {
                (true, true) => 27,
                (true, false) => 26,
                (false, true) => 13,
                (false, false) => 4,
            }
        }
    }

    /// Encode all dynamic state including the index within the MT19937 block.
    pub fn snapshot(&self) -> String {
        let mut body = self.model.fingerprint.to_string();
        let assembly_carrier = self.sites.carrier.filter(|_| self.model.uses_assembly());
        let plane_displacements = self.model.uses_assembly() && self.sites.rejected[4..] != [0; 2];
        let plane_probabilities = self.model.state_plane()
            && self.model.assembly.as_ref().is_some_and(|rule| {
                self.sites.history.iter().any(|(&key, _)| {
                    rule.lookup(self, key)
                        .and_then(|p| rule.preceding_plane_step(p))
                        .is_some()
                })
            });
        if assembly_carrier.is_some() {
            // v41 wraps the original rod layout and preserves the carrier.
            let layout = if self.sites.prior_rates.is_some() {
                40
            } else if self.model.last_rod_parent().is_some() {
                11
            } else {
                10
            };
            write!(body, " {layout}").unwrap();
        }
        if let Some(pair) = &self.model.rules.pair {
            if !self.sites.switches.is_empty() {
                // v38 wraps a point layout and appends signed edit counters.
                write!(body, " {}", self.point_layout(pair)).unwrap();
            }
        }
        write!(
            body,
            " {} {} {} {} {}",
            self.iteration,
            self.particles.len(),
            self.rng.next,
            self.next_id,
            self.complexes.len()
        )
        .unwrap();
        if self.model.uses_dynamic_pairs() {
            write!(
                body,
                " {} {}",
                self.associations.since, self.associations.total
            )
            .unwrap();
        }
        body.push('\n');
        for (i, word) in self.rng.words.iter().enumerate() {
            if i > 0 {
                body.push(' ')
            }
            write!(body, "{word}").unwrap()
        }
        body.push('\n');
        for x in &self.particles {
            write!(body, "{} {}", x.id.0, x.kind).unwrap();
            for v in x.center.iter().chain(x.offsets.iter().flatten()) {
                write!(body, " {v}").unwrap()
            }
            for s in &x.states {
                write!(body, " {s}").unwrap()
            }
            body.push('\n');
        }
        // v3 preserves insertion order so random release indices select
        // the same bonds after restore. Old sorted v3 rows are still valid.
        let edges = if self.model.uses_dynamic_pairs() {
            std::borrow::Cow::Borrowed(self.complexes.dynamic_bonds.as_slice())
        } else {
            std::borrow::Cow::Owned(self.links().collect::<Vec<_>>())
        };
        for &(a, b) in edges.iter() {
            writeln!(
                body,
                "{} {} {} {}",
                a.particle.0, a.site, b.particle.0, b.site
            )
            .unwrap();
        }
        let version = if let Some(plane) = &self.model.implicit {
            for &attached in &self.sites.attached {
                body.push(if attached { '1' } else { '0' });
            }
            body.push('\n');
            if plane.change.is_some() {
                writeln!(body, "{}", self.sites.lipid_conversions).unwrap();
                54
            } else if let Some(carrier) = self.sites.carrier {
                for [x, y, z] in [carrier.center, carrier.site] {
                    writeln!(body, "{x} {y} {z}").unwrap();
                }
                if self.model.sphere_radius().is_some() {
                    22
                } else {
                    43
                }
            } else {
                8
            }
        } else if let Some(active) = &self.model.rules.pair {
            let switches = active.contact_switches();
            let mut history_rules = active;
            if let Some(prior) = &self.model.before_rates {
                let old = !self.history_matches(active);
                let source = if old {
                    prior
                        .iter()
                        .find(|p| self.history_matches(&p.rules))
                        .expect("history must match one supplied rate set")
                } else {
                    prior
                };
                if old {
                    history_rules = &source.rules;
                }
                writeln!(body, "{} {}", source.fingerprint, u8::from(old)).unwrap();
            }
            writeln!(body, "{}", self.history.len()).unwrap();
            for ((a, b), event) in &self.history {
                if switches {
                    let source = history_rules
                        .history_source(
                            &self.particles[self.slot(*a)],
                            &self.particles[self.slot(*b)],
                            *event,
                        )
                        .expect("compatible contact history");
                    write!(body, "{source} ").unwrap();
                }
                writeln!(
                    body,
                    "{} {} {} {}",
                    a.0,
                    b.0,
                    event.distance(),
                    event.weight()
                )
                .unwrap();
            }
            for count in self.sites.contact_counts.values() {
                writeln!(body, "{count}").unwrap();
            }
            if self.model.point_transitions() {
                self.write_transition_state(&mut body);
            }
            if self.sites.switches.is_empty() {
                self.point_layout(active)
            } else {
                for value in self.sites.switches.values() {
                    writeln!(body, "{value}").unwrap();
                }
                38
            }
        } else if self.model.uses_assembly() {
            if self.model.last_rod_parent().is_some() {
                writeln!(body, "{}", self.sites.added_at).unwrap();
            }
            if self.model.bulk_population() {
                writeln!(body, "{}", self.sites.released.len()).unwrap();
                for ([a, b], [x, y]) in &self.sites.released {
                    writeln!(body, "{} {x} {} {y}", a.0, b.0).unwrap();
                }
            }
            if self.model.multi_anchor() {
                for sites in &self.sites.anchor_sites {
                    write!(body, "{}", sites.len()).unwrap();
                    for site in sites {
                        write!(body, " {site}").unwrap();
                    }
                    body.push('\n');
                }
            } else if self.model.reservoir().is_some() {
                for &v in &self.sites.attached {
                    body.push(if v { '1' } else { '0' });
                }
                body.push('\n');
                if self.model.lipid_network() {
                    for value in &self.sites.free_lipids {
                        write!(body, "{value} ").unwrap();
                    }
                    for product in self.sites.lipid_products.iter().flatten() {
                        write!(body, "{product} ").unwrap();
                    }
                    body.push('\n');
                }
            }
            let bins = if plane_displacements { 6 } else { 4 };
            for v in self.sites.sizes.iter().chain(&self.sites.rejected[..bins]) {
                write!(body, "{v} ").unwrap();
            }
            writeln!(body, "{}", self.sites.history.len()).unwrap();
            if let Some(source) = self.sites.prior_rates {
                writeln!(body, "{source}").unwrap();
            }
            if self.model.full_site_order() {
                for order in &self.sites.order {
                    for rank in order {
                        write!(body, "{rank} ").unwrap();
                    }
                    body.pop();
                    body.push('\n');
                }
            } else {
                for order in &self.sites.order {
                    body.push(if order[0] == 1 { '1' } else { '0' });
                }
                body.push('\n');
            }
            for ([a, b], (d, event)) in self.sites.ordered_history() {
                if plane_probabilities {
                    write!(body, "{} ", event.probability()).unwrap();
                }
                writeln!(
                    body,
                    "{} {} {} {} {} {} {}",
                    a.particle.0,
                    a.site,
                    b.particle.0,
                    b.site,
                    d,
                    event.distance(),
                    event.weight()
                )
                .unwrap();
            }
            self.write_transition_state(&mut body);
            if let Some(carrier) = assembly_carrier {
                for [x, y, z] in [carrier.center, carrier.site] {
                    writeln!(body, "{x} {y} {z}").unwrap();
                }
                if self.sites.rod_centers.is_empty() {
                    41
                } else {
                    writeln!(body, "{}", self.sites.rod_centers.len()).unwrap();
                    for (&(i, _), [x, y, z]) in &self.sites.rod_centers {
                        writeln!(body, "{i} {x} {y} {z}").unwrap();
                    }
                    42
                }
            } else if self.sites.prior_rates.is_some() && !self.model.bulk_population() {
                if self.model.rod_assembly() {
                    40
                } else if self.model.explicit_plane() {
                    // v49 carries the encounter source in a v9, v16 or v19 plane.
                    49
                } else if self.model.compartment.is_some() {
                    // v46 carries the encounter source in a v17 assembly.
                    46
                } else {
                    39
                }
            } else if self.model.last_rod_parent().is_some() {
                11
            } else if self.model.bulk_population() {
                // v45 extends the population payload with the contact
                // source directly after the number of pending encounters.
                let ordered = !self.model.rules.body_sinks.is_empty();
                if ordered {
                    writeln!(body, "{}", self.sites.monomers.len()).unwrap();
                    for id in &self.sites.monomers {
                        writeln!(body, "{}", id.0).unwrap();
                    }
                }
                if self.sites.prior_rates.is_some() {
                    45
                } else if ordered {
                    24
                } else {
                    18
                }
            } else if self.model.compartment.is_some() {
                17
            } else if self.model.multi_anchor() && !self.sites.opened.is_empty() {
                writeln!(body, "{}", self.sites.opened.len()).unwrap();
                for [a, b] in &self.sites.opened {
                    writeln!(
                        body,
                        "{} {} {} {}",
                        a.particle.0, a.site, b.particle.0, b.site
                    )
                    .unwrap();
                }
                23
            } else if self.model.multi_anchor() {
                15
            } else if self.model.state_plane() {
                19
            } else if self.model.explicit_network() {
                16
            } else if self.model.rotating_sphere() {
                21
            } else if self.model.two_sources() {
                20
            } else if self.model.lipid_network() {
                56
            } else if self.model.surface_network() {
                14
            } else if self.model.reservoir().is_some() {
                10
            } else if self.model.uses_localization() {
                9
            } else if self.model.variable_site_count() {
                7
            } else if self.model.records_transitions() {
                6
            } else {
                5
            }
        } else {
            for value in self.sites.switches.values() {
                writeln!(body, "{value}").unwrap();
            }
            let ordered = !self.removal_order.is_empty();
            if ordered {
                for (i, slot) in self.removal_order.iter().enumerate() {
                    if i > 0 {
                        body.push(' ');
                    }
                    write!(body, "{slot}").unwrap();
                }
                body.push('\n');
            }
            match (self.model.rules.independent_variable_counts(), ordered) {
                (true, true) => 37,
                (true, false) => 36,
                (false, true) => 12,
                (false, false) if !self.sites.switches.is_empty() => 25,
                _ => 2,
            }
        };
        // v50 wraps v19 or v49 only while the same catalyst site can
        // consume the next substrate. Prefix each contact with the
        // probability evaluated by the writer, before the state change.
        let version = if plane_probabilities {
            let end = body.find(' ').expect("checkpoint fingerprint");
            body.insert_str(end, &format!(" {version}"));
            50
        } else {
            version
        };
        // v51 appends two displacement bins after the old four rejection
        // counters. Continue writing the earlier layout while both are zero.
        let version = if plane_displacements {
            let end = body.find(' ').expect("checkpoint fingerprint");
            body.insert_str(end, &format!(" {version}"));
            51
        } else {
            version
        };
        // v44 retains the underlying rigid layout and appends cumulative
        // counts by label. Bonds can be reconstructed independently.
        let version = if self.model.uses_assembly() && !self.sites.switches.is_empty() {
            let end = body.find(' ').expect("checkpoint fingerprint");
            body.insert_str(end, &format!(" {version}"));
            for value in self.sites.switches.values() {
                writeln!(body, "{value}").unwrap();
            }
            44
        } else {
            version
        };
        // A variable parent may have issued any number of IDs before
        // inserting each batch. Preserve those boundaries even after
        // retiring the last member of an added type.
        let version = if self.sites.batch_starts.is_empty() {
            version
        } else {
            let end = body.find(' ').expect("checkpoint fingerprint");
            let mut prefix = format!(" {version}");
            for start in &self.sites.batch_starts {
                write!(prefix, " {start}").unwrap();
            }
            body.insert_str(end, &prefix);
            48
        };
        // v47 wraps an existing point layout only while visits differ
        // from sorted ID order. Geometry and bond rows keep stable IDs.
        let version = if self.sites.point_slots.order.is_empty() {
            version
        } else {
            let end = body.find(' ').expect("checkpoint fingerprint");
            body.insert_str(end, &format!(" {version}"));
            for slot in &self.sites.point_slots.order {
                writeln!(body, "{slot}").unwrap();
            }
            47
        };
        // v52 keeps the writer's point layout. Only models that can form
        // bonds in more than one dimension need separate cumulative bins.
        let version = if self
            .model
            .rules
            .pair
            .as_ref()
            .is_some_and(|p| p.multiple_dimer_classes())
        {
            let [bulk, mixed, plane] = self.associations.dimers;
            let end = body.find(' ').expect("checkpoint fingerprint");
            body.insert_str(end, &format!(" {version} {bulk} {mixed} {plane}"));
            52
        } else {
            version
        };
        // v55 wraps only point checkpoints that actually have canceled
        // association counts, retaining the complete underlying layout.
        let version = if self.model.rules.pair.is_some() && self.sites.rejected != [0; 6] {
            let [partner, system, _, bulk, mixed, plane] = self.sites.rejected;
            let end = body.find(' ').expect("checkpoint fingerprint");
            body.insert_str(
                end,
                &format!(" {version} {partner} {system} {bulk} {mixed} {plane}"),
            );
            55
        } else {
            version
        };
        let (version, body) = match self.time_origin {
            // v53 retains the complete original layout and writer identity.
            // Ordinary snapshots are unchanged, including their checksums.
            Some((step, seconds)) => (
                53,
                format!(
                    "{} {version} {step} {seconds}\n{body}",
                    self.model.fingerprint
                ),
            ),
            None => (version, body),
        };
        format!(
            "NERDSS-RS {version} {:016x}\n{body}",
            checksum(body.as_bytes())
        )
    }
    // The parent has already been validated. A subsequent rate edit can
    // disable a reverse contact while other channels retain their history.
    pub(crate) fn retire_disabled_contacts(&mut self, writer: Option<u64>) {
        let key = |id| {
            let p = &self.particles[crate::turnover::point_slot(&self.particles, id).unwrap()];
            (p.kind, p.states[0])
        };
        self.history
            .retain(|&(a, b), _| self.model.retained_channel(writer, key(a), key(b)));
    }

    pub(crate) fn extend_bulk(mut self, model: &'a Model) -> Result<Self> {
        if self.iteration > model.last_iteration() {
            return Err("add duration precedes checkpoint".into());
        }
        let first = self.model.templates.len();
        let old = self.population();
        let parent = self.model;
        let writer = parent.fingerprint;
        self.model = model;
        // A second conversion can be attached to the original catalyst.
        // Carry the first label from the converted population into its
        // own counter before initializing any newly introduced labels.
        if model.tracks_plane_conversions() {
            if let Some((label, count)) = parent.plane_observation(self.particles.iter()) {
                self.sites.switches.insert(label.to_owned(), count);
            }
        }
        // An addition can introduce the first observed transition without
        // placing a single body. Preserve the existing signed subtotals.
        if model.assembly.is_some() {
            for (label, initial) in model.initial_switches() {
                self.sites.switches.entry(label).or_insert(initial);
            }
        }
        let same_templates = first == model.templates.len();
        if model.editable_assembly() && (same_templates || model.extends_body_rates()) {
            // Keep the writer's probabilities for pending encounters even
            // if the batch places copies as well as adding a condition.
            // Retire a disabled channel now, even if another file enables it.
            let rule = model.assembly.as_ref().unwrap();
            for (key, (d, event)) in std::mem::take(&mut self.sites.history) {
                let product = rule
                    .lookup(&self, key)
                    .ok_or("missing updated rigid product")?;
                if self.history_on(product, key, d)?.is_some() {
                    self.sites.history.insert(key, (d, event));
                }
            }
            self.sites.prior_rates = (!self.sites.history.is_empty())
                .then_some(self.sites.prior_rates.unwrap_or(writer));
            if same_templates {
                self.validate_sites(rule)?;
                return Ok(self);
            }
        }
        if parent.bulk_population() && first < model.templates.len() {
            self.sites.batch_starts.push(self.next_id);
        }
        for (kind, t) in model.templates.iter().enumerate().skip(first) {
            self.particles
                .try_reserve(t.copies)
                .map_err(|e| e.to_string())?;
            for (n, states) in &t.groups {
                for _ in 0..*n {
                    let mut p =
                        Particle::place(ParticleId(self.next_id), kind, model, &mut self.rng)?;
                    self.next_id = self
                        .next_id
                        .checked_add(1)
                        .ok_or("particle ID limit reached")?;
                    p.states.copy_from_slice(states);
                    self.particles.push(p);
                }
            }
        }
        let count = self.population();
        if model.uses_assembly() || model.point_transitions() {
            // Preserve the parent tables. New types start at this iteration.
            let mut tables = crate::transitions::Transitions::new(model, count);
            for table in tables.0.iter_mut().skip(first).flatten() {
                table.last = self.iteration;
                table.clocks.fill(self.iteration);
            }
            for (dest, mut prior) in tables.0.iter_mut().zip(self.sites.transitions.0.drain(..)) {
                if let Some(table) = &mut prior {
                    table.clocks.resize(count, self.iteration);
                }
                *dest = prior;
            }
            self.sites.transitions = tables;
        }
        if let Some(rule) = &model.assembly {
            self.sites.order.extend(
                self.particles[old..]
                    .iter()
                    .map(|p| (0..p.offsets.len()).collect::<Vec<_>>()),
            );
            let mut fixed = vec![false; count];
            fixed[..old].fill(true);
            self.separate_sites(rule, &fixed, old)?;
            if self.iteration > 0 && !model.rules.body_sinks.is_empty() {
                // Keep any prior per-template removal order, including
                // members reinserted on release. Initialize only new pools.
                let mut pools = std::mem::take(&mut self.sites.monomers);
                pools.extend(
                    self.particles
                        .iter()
                        .filter(|p| {
                            model.ordered_body_sink(p.kind)
                                && !parent.ordered_body_sink(p.kind)
                                && !self.complexes.linked(p.id)
                        })
                        .map(|p| p.id),
                );
                pools.sort_by_key(|&id| self.particles[self.slot(id)].kind);
                self.sites.monomers = pools;
            }
            self.validate_sites(rule)?;
            return Ok(self);
        }
        let pair = model
            .rules
            .pair
            .as_ref()
            .ok_or("missing added pair rules")?;
        if !self.sites.point_slots.order.is_empty() {
            let mut order = std::mem::take(&mut self.sites.point_slots.order);
            order.extend(old..count);
            self.sites.point_slots.restore(order)?;
        }
        if first < model.templates.len() {
            self.place_added_points(pair, old)?;
        }
        if model.before_rates.is_some() && pair.contact_switches() {
            self.retire_disabled_contacts(None);
        }
        for (name, initial) in model.initial_switches() {
            self.sites.switches.entry(name).or_insert(initial);
        }
        for name in model.initial_contacts().into_keys() {
            self.sites.contact_counts.entry(name).or_default();
        }
        self.validate_pairs()?;
        Ok(self)
    }

    /// Restore a native snapshot. The original .inp and .mol contents must match.
    pub fn restore(model: &'a Model, path: impl AsRef<Path>) -> Result<Self> {
        Self::decode(model, &read(path.as_ref())?)
    }
    // Use only the saved stage. New bodies belong to the distributed
    // placement stream, so the serial decoder must not append them here.
    pub(crate) fn restore_rigid_origin(model: &'a Model, path: &Path) -> Result<Self> {
        let text = read(path)?;
        let (writer, _) = model.rigid_prefix(Self::native_writer(&text)?)?;
        Self::decode(writer, &text)
    }

    pub(crate) fn native_writer(text: &str) -> Result<u64> {
        let (_, body) = text.split_once('\n').ok_or("missing checkpoint header")?;
        Tokens(body.split_whitespace()).get()
    }

    pub(crate) fn decode(model: &'a Model, text: &str) -> Result<Self> {
        let (header, body) = text.split_once('\n').ok_or("missing checkpoint header")?;
        let (version, digest) = header
            .rsplit_once(' ')
            .ok_or("missing checkpoint checksum")?;
        if version == "NERDSS-RS 53" {
            if digest != format!("{:016x}", checksum(body.as_bytes())) {
                return Err("checkpoint checksum mismatch".into());
            }
            let (clock, state) = body.split_once('\n').ok_or("missing checkpoint clock")?;
            let mut fields = Tokens(clock.split_whitespace());
            let writer = fields.get::<u64>()?;
            let layout = fields.get::<u32>()?;
            let step = fields.get()?;
            let seconds = fields.get()?;
            if fields.0.next().is_some()
                || !matches!(layout, 1..=52 | 54..=56)
                || Tokens(state.split_whitespace()).get::<u64>()? != writer
            {
                return Err("invalid checkpoint clock".into());
            }
            let original = format!(
                "NERDSS-RS {layout} {:016x}\n{state}",
                checksum(state.as_bytes())
            );
            let mut sim = Self::decode(model, &original)?;
            sim.set_time_origin(step, seconds)?;
            return Ok(sim);
        }
        if let Some(parent) = &model.before_add {
            if model.uses_implicit_surface()
                && matches!(
                    version,
                    "NERDSS-RS 8"
                        | "NERDSS-RS 22"
                        | "NERDSS-RS 43"
                        | "NERDSS-RS 10"
                        | "NERDSS-RS 11"
                        | "NERDSS-RS 40"
                        | "NERDSS-RS 41"
                        | "NERDSS-RS 42"
                )
                && body.split_whitespace().next().and_then(|s| s.parse().ok())
                    != Some(model.fingerprint)
            {
                return Self::decode(parent, text)?.extend_surface(model);
            }
        }
        // An added type may introduce wider bodies, new contact channels,
        // observable columns or transition tables. Decode the writer's
        // layout before introducing new templates and their clocks.
        if model.rules.pair.is_some()
            || (model.explicit_plane()
                && matches!(
                    version,
                    "NERDSS-RS 9"
                        | "NERDSS-RS 16"
                        | "NERDSS-RS 19"
                        | "NERDSS-RS 44"
                        | "NERDSS-RS 49"
                        | "NERDSS-RS 50"
                        | "NERDSS-RS 51"
                ))
            || (model.editable_bulk_assembly()
                && matches!(
                    version,
                    "NERDSS-RS 5"
                        | "NERDSS-RS 6"
                        | "NERDSS-RS 7"
                        | "NERDSS-RS 17"
                        | "NERDSS-RS 18"
                        | "NERDSS-RS 24"
                        | "NERDSS-RS 39"
                        | "NERDSS-RS 44"
                        | "NERDSS-RS 45"
                        | "NERDSS-RS 46"
                        | "NERDSS-RS 48"
                ))
        {
            if let Some(parent) = &model.before_add {
                let saved = body
                    .split_whitespace()
                    .next()
                    .and_then(|s| s.parse::<u64>().ok());
                if saved != Some(model.fingerprint)
                    && !model
                        .before_rates
                        .as_ref()
                        .is_some_and(|r| r.iter().any(|p| Some(p.fingerprint) == saved))
                {
                    return Self::decode(parent, text)?.extend_bulk(model);
                }
            }
        }
        let mut tokens = Tokens(body.split_whitespace());
        let saved = tokens.get::<u64>()?;
        let mut rejected = [0u64; 6];
        let point_layout;
        let version = if version == "NERDSS-RS 55" {
            let layout = tokens.get::<u8>()?;
            if model.rules.pair.is_none() || !matches!(layout, 4 | 13 | 26..=35 | 38 | 47 | 52) {
                return Err("unexpected point rejection layout".into());
            }
            for i in [0, 1, 3, 4, 5] {
                rejected[i] = tokens.get()?;
            }
            if rejected == [0; 6] {
                return Err("empty point rejection counts".into());
            }
            point_layout = format!("NERDSS-RS {layout}");
            point_layout.as_str()
        } else {
            version
        };
        let multiple = model
            .rules
            .pair
            .as_ref()
            .is_some_and(|p| p.multiple_dimer_classes());
        if (version == "NERDSS-RS 52") != multiple {
            return Err("point association class layout mismatch".into());
        }
        let dimer_layout;
        let (version, dimers) = if multiple {
            let layout = tokens.get::<u8>()?;
            if !matches!(layout, 4 | 13 | 26..=35 | 38 | 47) {
                return Err("unexpected point histogram layout".into());
            }
            dimer_layout = format!("NERDSS-RS {layout}");
            (
                dimer_layout.as_str(),
                Some([tokens.get()?, tokens.get()?, tokens.get()?]),
            )
        } else {
            (version, None)
        };
        let batches = model.rigid_batch_count();
        if (version == "NERDSS-RS 48") != (batches > 0) {
            return Err("rigid addition batch layout mismatch".into());
        }
        let mut batch_starts = Vec::new();
        let batch_layout;
        let version = if batches > 0 {
            let layout = tokens.get::<u8>()?;
            if !matches!(layout, 18 | 24 | 44 | 45) {
                return Err("unexpected rigid addition layout".into());
            }
            for _ in 0..batches {
                batch_starts.push(tokens.get::<u64>()?);
            }
            batch_layout = format!("NERDSS-RS {layout}");
            batch_layout.as_str()
        } else {
            version
        };
        let point_slots = version == "NERDSS-RS 47";
        let slot_layout;
        let version = if point_slots {
            let layout = tokens.get::<u8>()?;
            if !model.serial_point_deletions() || !matches!(layout, 4 | 13 | 26..=35 | 38) {
                return Err("unexpected serial point slot layout".into());
            }
            slot_layout = format!("NERDSS-RS {layout}");
            slot_layout.as_str()
        } else {
            version
        };
        let assembly_counts = version == "NERDSS-RS 44";
        let state_labels = model.rules.changes.iter().any(|c| c.observable.is_some())
            || model.bulk_contact_labels().next().is_some()
            || (model.tracks_plane_conversions() && !model.initial_switches().is_empty());
        if assembly_counts
            != (model.uses_assembly() && (state_labels || model.rules.observes_population()))
        {
            return Err("rigid observable checkpoint mismatch".into());
        }
        let rigid_layout;
        let version = if assembly_counts {
            let layout = tokens.get::<u8>()?;
            if !matches!(layout, 5..=7 | 15 | 17..=20 | 23 | 24 | 39 | 45 | 46 | 49..=51) {
                return Err("unsupported observed assembly layout".into());
            }
            rigid_layout = format!("NERDSS-RS {layout}");
            rigid_layout.as_str()
        } else {
            version
        };
        let plane_displacements = version == "NERDSS-RS 51";
        let plane_layout;
        let version = if plane_displacements {
            let layout = tokens.get::<u8>()?;
            // The nested layout still passes all of its own model checks.
            // Implicit assemblies can also reject a mixed or planar move.
            let compatible = if model.explicit_plane() {
                matches!(layout, 9 | 16 | 19 | 49 | 50)
            } else {
                model.reservoir().is_some()
                    && matches!(layout, 10 | 11 | 14 | 15 | 20 | 21 | 23 | 40 | 41 | 42)
            };
            if !compatible {
                return Err("unexpected plane displacement layout".into());
            }
            plane_layout = format!("NERDSS-RS {layout}");
            plane_layout.as_str()
        } else {
            version
        };
        let plane_probabilities = version == "NERDSS-RS 50";
        let version = if plane_probabilities {
            match tokens.get::<u8>()? {
                19 if model.state_plane() => "NERDSS-RS 19",
                49 if model.state_plane() => "NERDSS-RS 49",
                _ => return Err("unexpected plane probability layout".into()),
            }
        } else {
            version
        };
        let stored_centers = version == "NERDSS-RS 42";
        let assembly_carrier = stored_centers || version == "NERDSS-RS 41";
        let version = if assembly_carrier {
            if model.assembly_rod_sphere().is_none()
                && (stored_centers || !model.planar_rod_carrier())
            {
                return Err("unexpected rod assembly carrier".into());
            }
            match tokens.get::<usize>()? {
                10 => "NERDSS-RS 10",
                11 => "NERDSS-RS 11",
                40 => "NERDSS-RS 40",
                _ => return Err("invalid rod assembly layout".into()),
            }
        } else {
            version
        };
        let pending_body_rates = matches!(
            version,
            "NERDSS-RS 39" | "NERDSS-RS 40" | "NERDSS-RS 45" | "NERDSS-RS 46" | "NERDSS-RS 49"
        );
        let version = if pending_body_rates {
            if model.body_rate_sources().next().is_none()
                || (version == "NERDSS-RS 40") != model.rod_assembly()
                || (version == "NERDSS-RS 45") != model.bulk_population()
                || (version == "NERDSS-RS 46")
                    != (model.compartment.is_some() && !model.bulk_population())
                || (version == "NERDSS-RS 49") != model.explicit_plane()
            {
                return Err("missing or incompatible rigid rate updates".into());
            }
            if model.rod_assembly() {
                if model.last_rod_parent().is_some() {
                    "NERDSS-RS 11"
                } else {
                    "NERDSS-RS 10"
                }
            } else if model.state_plane() {
                "NERDSS-RS 19"
            } else if model.explicit_network() {
                "NERDSS-RS 16"
            } else if model.explicit_plane() {
                "NERDSS-RS 9"
            } else if model.compartment.is_some() && !model.bulk_population() {
                "NERDSS-RS 17"
            } else if model.bulk_population() {
                if !model.rules.body_sinks.is_empty() {
                    "NERDSS-RS 24"
                } else {
                    "NERDSS-RS 18"
                }
            } else if model.variable_site_count() {
                "NERDSS-RS 7"
            } else if model.records_transitions() {
                "NERDSS-RS 6"
            } else {
                "NERDSS-RS 5"
            }
        } else {
            version
        };
        let point_counts = version == "NERDSS-RS 38";
        if point_counts
            != (model.rules.pair.is_some()
                && (model.rules.observes_population()
                    || model.rules.state_observations().next().is_some()))
        {
            return Err("point edit observable checkpoint mismatch".into());
        }
        let layout;
        let version = if point_counts {
            let base = tokens.get::<u8>()?;
            if !matches!(base, 4 | 13 | 26..=35) {
                return Err("unsupported observed point layout".into());
            }
            layout = format!("NERDSS-RS {base}");
            layout.as_str()
        } else {
            version
        };
        // v26 and v27 append type-specific transition records to v4
        // and v13 respectively. Reuse their encounter and rate decoding.
        // v28/v29 identify the channel that produced each survival term.
        // v30/v31 add one signed count per distinct contact label in name order.
        let (version, contact_rates) = match version {
            "NERDSS-RS 32" => ("NERDSS-RS 28", true),
            "NERDSS-RS 33" => ("NERDSS-RS 29", true),
            "NERDSS-RS 34" => ("NERDSS-RS 30", true),
            "NERDSS-RS 35" => ("NERDSS-RS 31", true),
            other => (other, false),
        };
        let mut contacts = model.initial_contacts();
        let observed = matches!(version, "NERDSS-RS 30" | "NERDSS-RS 31");
        if observed == contacts.is_empty() {
            return Err("contact observable checkpoint mismatch".into());
        }
        let switches = observed || matches!(version, "NERDSS-RS 28" | "NERDSS-RS 29");
        if switches
            != model
                .rules
                .pair
                .as_ref()
                .is_some_and(|p| p.contact_switches())
        {
            return Err("contact switch checkpoint mismatch".into());
        }
        let point_tables = matches!(
            version,
            "NERDSS-RS 26" | "NERDSS-RS 27" | "NERDSS-RS 29" | "NERDSS-RS 31"
        );
        if point_tables != model.point_transitions() {
            return Err("point transition checkpoint mismatch".into());
        }
        let version = match version {
            "NERDSS-RS 26" | "NERDSS-RS 28" | "NERDSS-RS 29" | "NERDSS-RS 30" | "NERDSS-RS 31" => {
                "NERDSS-RS 4"
            }
            "NERDSS-RS 27" => "NERDSS-RS 13",
            other => other,
        };
        let population_counts = matches!(version, "NERDSS-RS 36" | "NERDSS-RS 37");
        if population_counts
            != (!model.uses_assembly() && model.rules.independent_variable_counts())
        {
            return Err("population observable checkpoint mismatch".into());
        }
        let counted = version == "NERDSS-RS 25";
        if counted != (!population_counts && !assembly_counts && state_labels) {
            return Err("state observable checkpoint mismatch".into());
        }
        let version = match version {
            "NERDSS-RS 25" | "NERDSS-RS 36" => "NERDSS-RS 2",
            "NERDSS-RS 37" => "NERDSS-RS 12",
            _ => version,
        };
        let ordered_sink = version == "NERDSS-RS 24";
        if ordered_sink && model.rules.body_sinks.is_empty() {
            return Err("unexpected body removal pool".into());
        }
        if (ordered_sink || version == "NERDSS-RS 18") != model.bulk_population() {
            return Err("incompatible bulk population checkpoint".into());
        }
        let version = if model.bulk_population() {
            // Variable populations use the usual v18/v24 ID payload,
            // followed by the full site ordering of a wall model.
            if model.compartment.is_some() {
                "NERDSS-RS 17"
            } else if model.variable_site_count() {
                "NERDSS-RS 7"
            } else {
                "NERDSS-RS 5"
            }
        } else {
            version
        };
        if (version == "NERDSS-RS 17") != model.compartment.is_some() {
            return Err("incompatible compartment checkpoint".into());
        }
        let version = if model.compartment.is_some() {
            "NERDSS-RS 7"
        } else {
            version
        };
        let updated = contact_rates || version == "NERDSS-RS 13";
        let switching = model.before_rates.is_some() && !updated;
        if (updated && model.before_rates.is_none()) || (switching && version != "NERDSS-RS 4") {
            return Err("rate update requires its original v4 or updated v13 checkpoint".into());
        }
        let version = if updated { "NERDSS-RS 4" } else { version };
        // v11 extends the v10 payload with the iteration of the addition.
        if (version == "NERDSS-RS 11") != model.last_rod_parent().is_some() {
            return Err("checkpoint and add file disagree".into());
        }
        let version = if version == "NERDSS-RS 11" {
            "NERDSS-RS 10"
        } else {
            version
        };
        if (version == "NERDSS-RS 21") != model.rotating_sphere() {
            return Err("incompatible rotating sphere checkpoint".into());
        }
        let version = if model.rotating_sphere() {
            "NERDSS-RS 14"
        } else {
            version
        };
        if (version == "NERDSS-RS 20") != model.two_sources() {
            return Err("incompatible two-source checkpoint".into());
        }
        let version = if model.two_sources() {
            "NERDSS-RS 14"
        } else {
            version
        };
        let opened = version == "NERDSS-RS 23";
        let version = if opened { "NERDSS-RS 15" } else { version };
        if (version == "NERDSS-RS 15") != model.multi_anchor() {
            return Err("incompatible multi-anchor checkpoint".into());
        }
        let version = if version == "NERDSS-RS 15" {
            "NERDSS-RS 14"
        } else {
            version
        };
        if (version == "NERDSS-RS 19") != model.state_plane() {
            return Err("incompatible plane state checkpoint".into());
        }
        let version = if model.state_plane() {
            "NERDSS-RS 16"
        } else {
            version
        };
        let stateful = version == "NERDSS-RS 56";
        if stateful != model.lipid_network() {
            return Err("incompatible implicit lipid pools".into());
        }
        let version = if stateful { "NERDSS-RS 14" } else { version };
        let explicit = model.explicit_network();
        if (version == "NERDSS-RS 16") != explicit {
            return Err("incompatible explicit surface checkpoint".into());
        }
        if (version == "NERDSS-RS 14") != (model.surface_network() && !explicit) {
            return Err("incompatible surface event counters".into());
        }
        let version = if explicit {
            "NERDSS-RS 9"
        } else if version == "NERDSS-RS 14" {
            "NERDSS-RS 10"
        } else {
            version
        };
        // v8 has no stored carrier. Continue those runs with the original
        // relative-coordinate path, including when writing the next snapshot.
        let lipid_change = version == "NERDSS-RS 54";
        if lipid_change != model.implicit.as_ref().is_some_and(|s| s.change.is_some()) {
            return Err("implicit conversion checkpoint mismatch".into());
        }
        let version = if lipid_change { "NERDSS-RS 8" } else { version };
        let stored_carrier = matches!(version, "NERDSS-RS 22" | "NERDSS-RS 43");
        let version = if stored_carrier {
            if !model.single_fixed_rod()
                || (version == "NERDSS-RS 22") != model.sphere_radius().is_some()
            {
                return Err("unexpected single-rule rod carrier".into());
            }
            "NERDSS-RS 8"
        } else {
            version
        };
        let legacy = match version {
            "NERDSS-RS 1" => true,
            "NERDSS-RS 12" | "NERDSS-RS 2" | "NERDSS-RS 3" | "NERDSS-RS 4" | "NERDSS-RS 5"
            | "NERDSS-RS 6" | "NERDSS-RS 7" | "NERDSS-RS 8" | "NERDSS-RS 9" | "NERDSS-RS 10" => {
                false
            }
            _ => return Err("unsupported checkpoint version".into()),
        };
        if matches!(version, "NERDSS-RS 3" | "NERDSS-RS 4") != model.rules.pair.is_some()
            || matches!(
                version,
                "NERDSS-RS 5" | "NERDSS-RS 6" | "NERDSS-RS 7" | "NERDSS-RS 9" | "NERDSS-RS 10"
            ) != model.uses_assembly()
            || matches!(version, "NERDSS-RS 9" | "NERDSS-RS 10") != model.uses_localization()
            || (version == "NERDSS-RS 10") != model.reservoir().is_some()
            || (version == "NERDSS-RS 8") != model.implicit.is_some()
            || (version == "NERDSS-RS 7") != (model.full_site_order() && !model.uses_localization())
            || (!model.variable_site_count()
                && (version == "NERDSS-RS 6")
                    != (model.uses_assembly() && model.records_transitions()))
        {
            return Err("incompatible pair checkpoint version".into());
        }
        if digest != format!("{:016x}", checksum(body.as_bytes())) {
            return Err("checkpoint checksum mismatch".into());
        }
        // Only the exact base or a prefix of the supplied rate sequence
        // can supply a checkpoint. A v4 file must precede every change.
        let saved_rates = if switching {
            let base = model.before_rates.as_ref().unwrap().iter().last().unwrap();
            if base.history_only || saved != base.fingerprint {
                return Err("checkpoint input mismatch".into());
            }
            Some(base)
        } else if saved == model.fingerprint {
            None
        } else if updated {
            Some(
                model
                    .before_rates
                    .as_ref()
                    .unwrap()
                    .iter()
                    .find(|p| !p.history_only && p.fingerprint == saved && p.previous.is_some())
                    .ok_or("checkpoint input mismatch")?,
            )
        } else {
            return Err("checkpoint input mismatch".into());
        };
        let iteration = tokens.get::<u64>()?;
        let count = tokens.get::<usize>()?;
        let next = tokens.get::<usize>()?;
        let (next_id, links): (u64, usize) = if legacy {
            (count as u64, 0)
        } else {
            (tokens.get()?, tokens.get()?)
        };
        if model.independent_plane() && (next_id != count as u64 || links != 0) {
            return Err("invalid independent planar population".into());
        }
        if next_id < count as u64 || links > body.len() / 8 {
            return Err("invalid ID or link count".into());
        }
        if iteration > model.last_iteration() || next > WORDS || count > body.len() {
            return Err("invalid checkpoint counters".into());
        }
        let associations = match version {
            "NERDSS-RS 4" | "NERDSS-RS 5" | "NERDSS-RS 6" | "NERDSS-RS 7" | "NERDSS-RS 8"
            | "NERDSS-RS 9" | "NERDSS-RS 10" => {
                let since = tokens.get::<u64>()?;
                let total = tokens.get::<u64>()?;
                if since > iteration
                    || total
                        > (iteration - since).saturating_mul(if model.uses_implicit_surface() {
                            next_id
                        } else {
                            next_id / 2
                        })
                    || (!model.uses_assembly() && since == 0 && total < links as u64)
                    || (model.uses_assembly() && since != 0)
                {
                    return Err("invalid association counters".into());
                }
                if let Some(pair) = &model.rules.pair {
                    crate::events::Associations::restore_points(
                        since,
                        total,
                        pair.dimer_classes,
                        dimers,
                    )?
                } else {
                    crate::events::Associations {
                        since,
                        total,
                        ..Default::default()
                    }
                }
            }
            "NERDSS-RS 3" => crate::events::Associations {
                since: iteration,
                ..Default::default()
            },
            _ => Default::default(),
        };
        let mut words = [0; WORDS];
        for x in &mut words {
            *x = tokens.get()?
        }
        if words == [0; WORDS] {
            return Err("invalid random state".into());
        }
        let mut particles = vec![];
        let mut seen = std::collections::BTreeSet::new();
        for i in 0..count {
            let id = ParticleId(if legacy { i as u64 } else { tokens.get()? });
            if id.0 >= next_id
                || !seen.insert(id)
                || (model.uses_assembly() && !model.changing_assembly() && id.0 != i as u64)
            {
                return Err("duplicate or out of range particle ID".into());
            }
            let kind = tokens.get::<usize>()?;
            let template = model.templates.get(kind).ok_or("unknown particle type")?;
            if template.implicit {
                return Err("implicit carrier cannot be a particle".into());
            }
            let center = tokens.vector()?;
            let mut offsets = vec![];
            let mut states = vec![];
            for _ in &template.sites {
                offsets.push(tokens.vector()?)
            }
            for site in &template.sites {
                let state = tokens.get::<usize>()?;
                if state >= site.states.len().max(1) {
                    return Err("invalid site state".into());
                }
                states.push(state)
            }
            let p = Particle {
                id,
                kind,
                center,
                offsets,
                states,
            };
            // Surface-bound sites have their own projection tolerance.
            if !model.uses_implicit_surface()
                && model
                    .sphere_radius()
                    .is_some_and(|r| !crate::sphere::inside(&p, r))
            {
                return Err("particle outside sphere".into());
            }
            p.validate_independent_plane(model)?;
            if !p.inside(model.size) {
                return Err("particle outside box".into());
            }
            particles.push(p)
        }
        if model.independent_plane() {
            let mut actual = vec![0usize; model.templates.len()];
            for p in &particles {
                actual[p.kind] += 1;
            }
            if actual
                .iter()
                .zip(&model.templates)
                .any(|(&n, t)| n != t.copies)
            {
                return Err("invalid independent planar population".into());
            }
        }
        let mut sim = Self {
            model,
            iteration,
            rng: Rng { words, next },
            next_id,
            particles,
            complexes: Default::default(),
            sites: crate::assembly::SiteState {
                batch_starts,
                rejected,
                ..Default::default()
            },
            removal_order: Vec::new(),
            time_origin: None,
            bond_changes: Vec::new(),
            history: Default::default(),
            associations,
        };
        if let Some(plane) = &model.implicit {
            if links != 0
                || sim.association_origin() != 0
                || count != model.templates[1].copies
                || next_id != count as u64
            {
                return Err("invalid surface population".into());
            }
            if count > 0 {
                let flags = tokens.0.next().ok_or("missing surface occupancy")?;
                if flags.len() != count || !flags.bytes().all(|b| matches!(b, b'0' | b'1')) {
                    return Err("invalid surface occupancy".into());
                }
                sim.sites.attached = flags.bytes().map(|b| b == b'1').collect();
            }
            if lipid_change {
                sim.sites.lipid_conversions = tokens.get()?;
            }
            if stored_carrier {
                let carrier = crate::angles::rod::Carrier {
                    center: tokens.vector()?,
                    site: tokens.vector()?,
                };
                if let Some(s) = model.spherical_rod() {
                    carrier.validate(s, iteration == 0)?;
                } else {
                    carrier.validate_plane(model)?;
                }
                sim.sites.carrier = Some(carrier);
            }
            sim.validate_implicit(plane)?;
        }
        if links > 0 {
            let mut edges = vec![];
            for _ in 0..links {
                let a = Endpoint::new(tokens.get()?, tokens.get()?);
                let b = Endpoint::new(tokens.get()?, tokens.get()?);
                edges.push((a, b));
            }
            sim.complexes = crate::complex::Complexes::build(model, &sim.particles, edges)?;
        }
        if let Some(current) = &model.rules.pair {
            let saved_rule = saved_rates.map_or(current, |p| &p.rules);
            let mut marked_old = false;
            let rule = if updated {
                let prior = match saved_rates {
                    Some(p) => p.previous.as_deref(),
                    None => model.before_rates.as_deref(),
                }
                .ok_or("missing rate update base")?;
                let source = tokens.get::<u64>()?;
                match tokens.get::<u8>()? {
                    0 if source == prior.fingerprint => saved_rule,
                    0 => return Err("rate update base mismatch".into()),
                    1 => {
                        marked_old = true;
                        &prior
                            .iter()
                            .find(|p| p.fingerprint == source)
                            .ok_or("rate update base mismatch")?
                            .rules
                    }
                    _ => return Err("invalid rate history flag".into()),
                }
            } else {
                saved_rule
            };
            let n = tokens.get::<usize>()?;
            if n > body.len() / 8 {
                return Err("invalid history count".into());
            }
            for _ in 0..n {
                let source = switches.then(|| tokens.get::<usize>()).transpose()?;
                let key = (ParticleId(tokens.get()?), ParticleId(tokens.get()?));
                let endpoint = |id: ParticleId| {
                    crate::turnover::point_slot(&sim.particles, id)
                        .and_then(|i| sim.particles.get(i))
                        .ok_or("unknown encounter endpoint")
                };
                let (a, b) = (endpoint(key.0)?, endpoint(key.1)?);
                let kernel = &match source {
                    Some(i) => rule.entries.get(i),
                    None => rule.lookup(a, b),
                }
                .ok_or("invalid dynamic pair history")?
                .kernel;
                let encounter = kernel.weighted(tokens.get()?, tokens.get()?)?;
                if switches && rule.history_source(a, b, encounter) != source {
                    return Err("incompatible contact history source".into());
                }
                if sim.history.insert(key, encounter).is_some() {
                    return Err("duplicate pair history".into());
                }
            }
            if marked_old && sim.history_matches(saved_rule) {
                return Err("no encounter requires the previous rates".into());
            }
            if switches && saved_rates.is_some() {
                // Disabling a reverse channel ends its free encounters at
                // the update. Keep unchanged channels and their old survival.
                sim.validate_point_history(saved_rule)?;
                sim.retire_disabled_contacts(Some(saved));
            }
            sim.validate_pairs()?;
            // A switch consumes two free participants for the remainder
            // of the step. Opposite directions can cancel in a label.
            let mut budget = u128::from(iteration) * u128::from(next_id / 2);
            for count in contacts.values_mut() {
                *count = tokens.get()?;
                budget = budget
                    .checked_sub(u128::from(count.unsigned_abs()))
                    .ok_or("invalid contact observable count")?;
            }
            sim.sites.contact_counts = contacts;
            if point_tables {
                sim.read_transition_state(&mut tokens, body.len())?;
            }
        }
        if let Some(rule) = &model.assembly {
            if let Some(base) = model.last_rod_parent() {
                sim.sites.added_at = tokens.get()?;
                if sim.sites.added_at > iteration || sim.sites.added_at > base.last_iteration() {
                    return Err("invalid addition iteration".into());
                }
            }
            if model.bulk_population() {
                let n = tokens.get::<usize>()?;
                if n > count / 2 {
                    return Err("too many released dimers".into());
                }
                for _ in 0..n {
                    let a = Endpoint::new(tokens.get()?, tokens.get()?);
                    let b = Endpoint::new(tokens.get()?, tokens.get()?);
                    if sim
                        .sites
                        .released
                        .insert([a.particle, b.particle], [a.site, b.site])
                        .is_some()
                    {
                        return Err("duplicate released dimer".into());
                    }
                }
            }
            if model.multi_anchor() {
                for _ in 0..count {
                    let n = tokens.get::<usize>()?;
                    if n > 3 {
                        return Err("too many anchors on one body".into());
                    }
                    let mut sites = Vec::new();
                    for _ in 0..n {
                        sites.push(tokens.get()?);
                    }
                    sim.sites.attached.push(n != 0);
                    sim.sites.anchor_sites.push(sites);
                }
            } else if rule.reservoir.is_some() && count > 0 {
                let flags = tokens.0.next().ok_or("missing reservoir occupancy")?;
                if flags.len() != count || !flags.bytes().all(|b| matches!(b, b'0' | b'1')) {
                    return Err("invalid reservoir occupancy".into());
                }
                sim.sites.attached = flags.bytes().map(|b| b == b'1').collect();
            }
            if stateful {
                for _ in &model.templates[0].sites[0].states {
                    sim.sites.free_lipids.push(tokens.get()?);
                }
                for &flag in &sim.sites.attached {
                    sim.sites
                        .lipid_products
                        .push(if flag { Some(tokens.get()?) } else { None });
                }
                sim.validate_lipid_pools()?;
            }
            sim.sites.sizes.resize(model.event_bins(), 0);
            let bins = if plane_displacements { 6 } else { 4 };
            for value in sim
                .sites
                .sizes
                .iter_mut()
                .chain(&mut sim.sites.rejected[..bins])
            {
                *value = tokens.get()?;
            }
            if plane_displacements && sim.sites.rejected[4..] == [0; 2] {
                return Err("empty plane displacement extension".into());
            }
            let histories = tokens.get::<usize>()?;
            if histories > body.len() / 14 {
                return Err("invalid site history length".into());
            }
            let history_rules = if pending_body_rates {
                let source = tokens.get::<u64>()?;
                if histories == 0 {
                    return Err("empty rigid rate history".into());
                }
                let writer = model
                    .body_rate_sources()
                    .find(|m| m.fingerprint == source)
                    .ok_or("unknown rigid history source")?;
                sim.sites.prior_rates = Some(source);
                writer.assembly.as_ref().unwrap()
            } else {
                rule
            };
            if model.full_site_order() {
                for p in &sim.particles {
                    let width = p.offsets.len();
                    let mut row = Vec::with_capacity(width);
                    for _ in 0..width {
                        let rank = tokens.get::<usize>()?;
                        if rank >= width || row.contains(&rank) {
                            return Err("invalid site order".into());
                        }
                        row.push(rank);
                    }
                    sim.sites.order.push(row);
                }
            } else if count > 0 {
                let order = tokens.0.next().ok_or("missing site order")?;
                if order.len() != count || !order.bytes().all(|c| matches!(c, b'0' | b'1')) {
                    return Err("invalid site order".into());
                }
                sim.sites.order = order
                    .bytes()
                    .map(|c| if c == b'1' { vec![1, 0] } else { vec![0, 1] })
                    .collect();
            }
            let mut repeated = false;
            for _ in 0..histories {
                let probability = plane_probabilities
                    .then(|| tokens.get::<f64>())
                    .transpose()?;
                let key = [
                    Endpoint::new(tokens.get()?, tokens.get()?),
                    Endpoint::new(tokens.get()?, tokens.get()?),
                ];
                let d = tokens.get::<f64>()?;
                let product = history_rules
                    .lookup(&sim, key)
                    .ok_or("invalid survivor product")?;
                let on = sim
                    .history_on(product, key, d)?
                    .ok_or("invalid survivor condition")?;
                if let Some(source) = sim.sites.prior_rates {
                    sim.check_rigid_channel(source, key, d)?;
                }
                let k = sim.history_kernel(product, key, d, on)?;
                let r = tokens.get()?;
                let w = tokens.get()?;
                let event = if let Some(value) = probability {
                    repeated |= history_rules.preceding_plane_step(product).is_some();
                    k.weighted(r, w)
                        .ok()
                        .filter(|e| e.probability() == value)
                        .or_else(|| {
                            sim.plane_step_event(history_rules, product, key, d, [r, w, value])
                                .filter(|e| e.probability() == value)
                        })
                        .ok_or("unmatched plane contact probability")?
                } else {
                    k.weighted(r, w)?
                };
                if sim.sites.history.insert(key, (d, event)).is_some() {
                    return Err("duplicate site history".into());
                }
            }
            if plane_probabilities && !repeated {
                return Err("missing repeated plane contact".into());
            }
            sim.read_transition_state(&mut tokens, body.len())?;
            if opened {
                let n = tokens.get::<usize>()?;
                if n == 0 || n > sim.complexes.dynamic_bonds.len() {
                    return Err("invalid former ring count".into());
                }
                for _ in 0..n {
                    let a = Endpoint::new(tokens.get()?, tokens.get()?);
                    let b = Endpoint::new(tokens.get()?, tokens.get()?);
                    if !sim.sites.opened.insert([a, b]) {
                        return Err("duplicate former ring edge".into());
                    }
                }
            }
            if !model.rules.body_sinks.is_empty() {
                let mut expected: std::collections::BTreeSet<_> = sim
                    .particles
                    .iter()
                    .filter(|p| {
                        iteration > 0
                            && model.ordered_body_sink(p.kind)
                            && !sim.complexes.linked(p.id)
                    })
                    .map(|p| p.id)
                    .collect();
                if ordered_sink {
                    let n: usize = tokens.get()?;
                    if n != expected.len() {
                        return Err("wrong monomer pool count".into());
                    }
                    for _ in 0..n {
                        let id = ParticleId(tokens.get()?);
                        if !expected.remove(&id) {
                            return Err("unexpected monomer in removal pool".into());
                        }
                        sim.sites.monomers.push(id);
                    }
                } else {
                    // Earlier v18 two-site runs sampled in storage order.
                    sim.sites.monomers.extend(expected);
                }
            }
            if assembly_carrier {
                let carrier = crate::angles::rod::Carrier {
                    center: tokens.vector()?,
                    site: tokens.vector()?,
                };
                carrier.validate_assembly(model, iteration == 0)?;
                sim.sites.carrier = Some(carrier);
            }
            if stored_centers {
                let n = tokens.get::<usize>()?;
                if n == 0 || n > sim.surface_bound() {
                    return Err("invalid surface center count".into());
                }
                for _ in 0..n {
                    let i = tokens.get::<usize>()?;
                    if i >= count
                        || !sim.sites.attached[i]
                        || sim.complexes.linked(sim.particles[i].id)
                    {
                        return Err("incompatible spherical rod center".into());
                    }
                    sim.record_rod_center(i, sim.particles[i].center, tokens.vector()?)?;
                }
                if n != sim.sites.rod_centers.len() {
                    return Err("duplicate or redundant surface center".into());
                }
            }
            // Validate contact geometry once the component clocks are available.
            sim.validate_sites(rule)?;
        }
        if counted || population_counts || point_counts || assembly_counts {
            sim.sites.switches = model.initial_switches();
            for value in sim.sites.switches.values_mut() {
                *value = tokens.get()?;
            }
            sim.validate_restored_counts()?;
        }
        if version == "NERDSS-RS 12" {
            if model.rules.removal.is_empty() || iteration == 0 {
                return Err("unexpected removal order".into());
            }
            let mut seen = vec![false; count];
            for _ in 0..count {
                let slot = tokens.get::<usize>()?;
                if slot >= count || seen[slot] {
                    return Err("invalid removal order".into());
                }
                seen[slot] = true;
                sim.removal_order.push(slot);
            }
            if sim.removal_order.is_sorted() {
                return Err("redundant removal order".into());
            }
        }
        if point_slots {
            let order = (0..count)
                .map(|_| tokens.get())
                .collect::<Result<Vec<_>>>()?;
            if iteration == 0 || count as u64 == next_id || order.is_sorted() {
                return Err("unexpected serial point slot order".into());
            }
            sim.sites.point_slots.restore(order)?;
        }
        if tokens.0.next().is_some() {
            return Err("unexpected checkpoint fields".into());
        }
        Ok(sim)
    }
    pub(crate) fn save(&self, dir: &Path) -> std::io::Result<()> {
        let tmp = dir.join("restart.tmp");
        fs::write(&tmp, self.snapshot())?;
        fs::rename(tmp, dir.join("restart.rsdat"))
    }
}
