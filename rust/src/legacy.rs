//! State-only importer for the serial write_restart.cpp layout at 8159fc9.
//! The supplied Model owns all parameters and rules. The stream is supplied separately.
use crate::{
    input::{finite, Vec3},
    math::Rng,
    read,
    simulation::Particle,
    Model, Result, Simulation,
};
use std::{path::Path, str::Lines};

#[path = "legacy_assembly.rs"]
mod assembly;
pub(crate) use assembly::archived_anchors;
#[path = "legacy_binary.rs"]
mod binary;
#[path = "legacy_body.rs"]
mod body;
#[path = "legacy_model.rs"]
pub(crate) mod model;

#[path = "legacy_contact.rs"]
mod contact;

#[path = "legacy_pairs.rs"]
mod pairs;
pub(crate) use pairs::PointForward;
#[path = "legacy_surface.rs"]
mod surface;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ImportMode<'f> {
    Serial(Option<&'f Path>),
    PointOrigin(Option<&'f Path>),
    RigidOrigin,
}

impl Model {
    pub(crate) fn independent_serial_ids(&self) -> bool {
        self.rules.pair.is_none() && !self.uses_assembly() && !self.rules.removal.is_empty()
    }

    pub(crate) fn check_serial_points(&self) -> Result<()> {
        if !self.uses_assembly()
            && self.implicit.is_none()
            && (self.rules.parents.active() || !self.rules.population_rows.is_empty())
            && self.templates.iter().any(|t| {
                t.sites
                    .iter()
                    .flat_map(|s| &s.states)
                    .any(|v| v.len() != 1 || !v.is_ascii())
            })
        {
            return Err("C++ population exchange requires single-character states".into());
        }
        if !self.uses_assembly()
            && self.records_transitions()
            && (self.serial_bodies() || self.implicit.is_some())
        {
            return Err("these transition tables require a native restart".into());
        }
        Ok(())
    }
}

struct Rows<'a>(Lines<'a>);
impl<'a> Rows<'a> {
    fn row(&mut self) -> Result<&'a str> {
        self.0
            .next()
            .map(str::trim)
            .ok_or_else(|| "truncated C++ restart".into())
    }
    fn fields<const N: usize>(&mut self) -> Result<[&'a str; N]> {
        let line = self.row()?;
        line.split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| format!("expected {N} fields in {line}"))
    }
    fn parameter(&self, name: &str) -> Option<&'a str> {
        self.0
            .clone()
            .filter_map(|line| line.split_once('='))
            .find(|(k, _)| k.trim() == name)
            .map(|(_, v)| v.trim())
    }
    fn expect(&mut self, s: &str) -> Result<()> {
        let row = self.row()?;
        if row != s {
            return Err(format!("expected {s}, found {row}"));
        }
        Ok(())
    }
    fn list(&mut self) -> Result<Vec<&'a str>> {
        let mut row = self.row()?.split_whitespace();
        let n = index(row.next().ok_or("missing list length")?)?;
        let values: Vec<_> = row.collect();
        if n != values.len() {
            return Err("invalid C++ list length".into());
        }
        Ok(values)
    }
    fn indices(&mut self) -> Result<Vec<usize>> {
        self.list()?.into_iter().map(index).collect()
    }
    fn finish(self) -> Result<()> {
        if self.0.into_iter().any(|s| !s.trim().is_empty()) {
            return Err("extra C++ section data".into());
        }
        Ok(())
    }
    fn vector(&mut self) -> Result<Vec3> {
        let [a, b, c] = self.fields()?;
        Ok([finite(a)?, finite(b)?, finite(c)?])
    }
}
fn index(s: &str) -> Result<usize> {
    s.parse().map_err(|_| format!("invalid index {s}"))
}

// C++ keeps one ordered sampling list per type. Native removal filters
// one global permutation by type and state. Replace just the positions of
// each removable type so ordinary storage order stays on v2 when possible.
fn removal_order(
    model: &Model,
    particles: &[Particle],
    pools: Vec<Vec<usize>>,
) -> Result<Vec<usize>> {
    let mut seen = vec![false; particles.len()];
    let mut ordered = Vec::with_capacity(pools.len());
    for (kind, slots) in pools.into_iter().enumerate() {
        for &slot in &slots {
            if particles.get(slot).is_none_or(|p| p.kind != kind) || seen[slot] {
                return Err("invalid C++ monomer list membership".into());
            }
            seen[slot] = true;
        }
        let removable = model.rules.removal.iter().any(|(p, _)| p.kind == kind);
        ordered.push(removable.then(|| slots.into_iter()));
    }
    let mut order = Vec::new();
    for (i, p) in particles.iter().enumerate() {
        if let Some(pool) = &mut ordered[p.kind] {
            let slot = pool.next().ok_or("incomplete C++ monomer list")?;
            if slot != i {
                if order.is_empty() {
                    order.extend(0..particles.len());
                }
                order[i] = slot;
            }
        }
    }
    Ok(order)
}

impl Model {
    // C++ groups state changes before population records in the file,
    // but the absolute IDs still follow the original input declarations.
    pub(crate) fn independent_records(&self, offsets: &[usize]) -> (Vec<usize>, String) {
        use crate::reaction::{EditRecord, PopulationRow};
        enum Row<'a> {
            Change(usize),
            Population(&'a PopulationRow),
            Parent(&'a EditRecord),
        }
        let rules = &self.rules;
        let mut rows = rules
            .changes
            .iter()
            .enumerate()
            .map(|(i, c)| (c.line, Row::Change(i)))
            .chain(
                rules
                    .population_rows
                    .iter()
                    .map(|r| (r.line, Row::Population(r))),
            )
            .chain(
                rules
                    .parents
                    .serial
                    .iter()
                    .map(|r| (r.line, Row::Parent(r))),
            )
            .collect::<Vec<_>>();
        rows.sort_by_key(|(line, _)| *line);
        let mut changes = vec![0; rules.changes.len()];
        let mut edits = String::new();
        let mut rel = 0;
        for (abs, (_, row)) in rows.into_iter().enumerate() {
            match row {
                Row::Change(i) => {
                    changes[i] = abs;
                    continue;
                }
                Row::Population(r) => {
                    self.append_population_record(&mut edits, offsets, (abs, rel), r)
                }
                Row::Parent(r) => self.append_point_edit(&mut edits, offsets, (abs, rel), r),
            }
            rel += 1;
        }
        (changes, edits)
    }

    pub(crate) fn serial_species_count(&self) -> usize {
        self.templates
            .iter()
            .flat_map(|t| &t.sites)
            .map(|site| site.states.len().max(1))
            .sum()
    }

    // #464: a legacy free switch reuses a state ID, but the original
    // conditional merger subtracts one species per additional rate.
    // The template and the actual product IDs are still checked in full.
    fn serial_total_matches(&self, saved: usize) -> bool {
        let total = self.serial_species_count() + self.serial_product_count();
        if saved == total {
            return true;
        }
        let extra: usize = self.rules.changes.iter().map(|c| c.rates.len() - 1).sum();
        total.checked_sub(extra) == Some(saved)
    }

    pub(crate) fn serial_change_observable(&self, relative: usize) -> Option<&str> {
        match &self.rules.pair {
            Some(rules) => match rules.serial_forwards().get(relative)? {
                pairs::PointForward::Change(c) => c.observable.as_deref(),
                pairs::PointForward::Pair(_) => None,
            },
            None => self.rules.changes.get(relative)?.observable.as_deref(),
        }
    }

    /// The serial template lists all matching forward changes as ordered
    /// (forward, reverse) pairs. Conversions are one-way, so the reverse
    /// field is -1 even for the catalyst's unchanged site.
    pub(crate) fn serial_site_changes(&self, kind: usize, site: usize, state: usize) -> String {
        use std::fmt::Write;
        if let Some(change) = self
            .implicit
            .as_ref()
            .filter(|s| s.serial_partners(kind, site, state).is_some())
            .and_then(|s| s.change.as_ref())
        {
            return if change.reverse.is_some() {
                "1 0 0"
            } else {
                "1 0 -1"
            }
            .into();
        }
        let matches = |p: crate::reaction::Pattern| {
            p.kind == kind && p.site == site && p.state == Some(state)
        };
        if let Some(rules) = self.rules.pair.as_ref().filter(|p| p.contact_switches()) {
            return rules
                .contact_site(kind, state, &self.serial_state_offsets())
                .2;
        }
        let mut indices: Vec<_> = if let Some(rules) = &self.rules.pair {
            rules
                .serial_forwards()
                .iter()
                .enumerate()
                .filter(|(_, r)| matches!(r, pairs::PointForward::Change(c) if matches(c.source)))
                .map(|(i, _)| (i, None))
                .collect()
        } else {
            self.rules
                .changes
                .iter()
                .enumerate()
                .filter(|(_, c)| matches(c.from))
                .map(|(i, _)| (self.serial_forward_change(i).1, self.serial_change_back(i)))
                .collect()
        };
        if let Some(a) = &self.assembly {
            for (id, p) in a.products.iter().enumerate() {
                if let Some(change) = p
                    .contact_change
                    .filter(|_| p.serial_side(kind, site, state).is_some())
                {
                    indices.push((
                        self.serial_forward_product(id),
                        change.reversible.then(|| self.serial_back_product(id)),
                    ));
                }
            }
            indices.sort_unstable();
        }
        let mut row = indices.len().to_string();
        for (i, back) in indices {
            if let Some(b) = back {
                write!(row, " {i} {b}").unwrap();
            } else {
                write!(row, " {i} -1").unwrap();
            }
        }
        row
    }
    pub(crate) fn serial_site_lists(
        &self,
        offsets: &[usize],
        kind: usize,
        state: usize,
    ) -> (Vec<usize>, Vec<usize>) {
        let mut partners = Vec::new();
        let mut indices = Vec::new();
        if let Some(rules) = &self.rules.pair {
            if rules.contact_switches() {
                let (partners, indices, _) = rules.contact_site(kind, state, offsets);
                return (partners, indices);
            }
            for (i, record) in rules.serial_forwards().into_iter().enumerate() {
                let pairs::PointForward::Pair(product) = record else {
                    continue;
                };
                let rule = &rules.entries[product];
                let ids = rule
                    .reactants
                    .map(|p| offsets[p.kind] + p.state.unwrap_or(0));
                if let Some(pos) = ids.iter().position(|&j| j == offsets[kind] + state) {
                    partners.push(ids[1 - pos]);
                    indices.push(i);
                }
            }
        }
        partners.sort_unstable();
        (partners, indices)
    }
    // Serial point checkpoints number states consecutively over all types,
    // including a single unnamed state for a stateless site.
    pub(crate) fn serial_state_offsets(&self) -> Vec<usize> {
        let mut next = 0;
        self.templates
            .iter()
            .map(|t| {
                let base = next;
                next += t.sites.iter().map(|s| s.states.len().max(1)).sum::<usize>();
                base
            })
            .collect()
    }
}

impl<'a> Simulation<'a> {
    fn restore_removal_order(&mut self, order: Vec<usize>) -> Result<()> {
        let n = self.population();
        if order.len() != n || order.is_sorted() {
            return Err("invalid RO1 removal order".into());
        }
        let mut seen = vec![false; n];
        let mut rank = vec![0; n];
        for i in 0..n {
            rank[self.removal_order.get(i).copied().unwrap_or(i)] = i;
        }
        let mut removable = vec![false; self.model.templates.len()];
        for (pattern, _) in &self.model.rules.removal {
            removable[pattern.kind] = true;
        }
        let mut last = vec![None; removable.len()];
        for &i in &order {
            if i >= n || seen[i] {
                return Err("invalid RO1 slot permutation".into());
            }
            seen[i] = true;
            let k = self.particles[i].kind;
            if removable[k] && last[k].is_some_and(|prior| prior >= rank[i]) {
                return Err("RO1 order conflicts with the monomer list".into());
            }
            last[k] = Some(rank[i]);
        }
        self.removal_order = order;
        Ok(())
    }

    /// Import supported serial points, independent bodies, assemblies, surfaces or compartments.
    /// Compartment archives require the original model to recover the selected
    /// site, contact radius, density and diffusion missing from the text.
    /// Kinetics come from the provided model. This starts a fresh RNG stream.
    pub fn import_cpp(model: &'a Model, path: impl AsRef<Path>, seed: u32) -> Result<Self> {
        Self::import_with_rng(model, path.as_ref(), Rng::new(seed), None, None)
    }

    /// Restore a supported serial restart and its matching GSL MT19937 state.
    /// The state file contains no iteration or model identifier. Both files
    /// must come from the same run and step.
    pub fn import_cpp_with_rng(
        model: &'a Model,
        path: impl AsRef<Path>,
        rng: impl AsRef<Path>,
    ) -> Result<Self> {
        Self::import_with_rng(
            model,
            path.as_ref(),
            Rng::read_gsl(rng.as_ref())?,
            None,
            None,
        )
    }
    pub(crate) fn import_with_rng(
        model: &'a Model,
        path: &Path,
        rng: Rng,
        stage: Option<usize>,
        counts: Option<&Path>,
    ) -> Result<Self> {
        Self::read_staged(model, path, rng, stage, ImportMode::Serial(counts))
    }

    pub(crate) fn import_rigid_origin(
        model: &'a Model,
        path: &Path,
        seed: u32,
        stage: Option<usize>,
    ) -> Result<Self> {
        Self::read_staged(model, path, Rng::new(seed), stage, ImportMode::RigidOrigin)
    }

    fn read_staged(
        model: &'a Model,
        path: &Path,
        rng: Rng,
        stage: Option<usize>,
        mode: ImportMode<'_>,
    ) -> Result<Self> {
        let archive = crate::archive::read(path)?;
        archive.check(model)?;
        let mut writer = None;
        if let Some(n) = stage {
            if model
                .rules
                .pair
                .as_ref()
                .is_some_and(|r| r.contact_switches())
            {
                let versions = model.point_writer_ids();
                let id = *versions
                    .get(n)
                    .ok_or_else(|| format!("--cpp-stage must be in 0..={}", versions.len() - 1))?;
                return Self::read_serial(model, &archive.text, rng, Some(id), mode);
            }
            if !model.editable_assembly() && model.implicit.is_none() {
                return Err(
                    "--cpp-stage requires an assembly with editable rates or implicit rods".into(),
                );
            }
            // A schedule alone does not change model identity.
            let mut chain = std::iter::successors(Some(model), |m| m.before_add.as_deref());
            let last = chain.clone().count() - 1;
            if n > last {
                return Err(format!("--cpp-stage must be in 0..={last}"));
            }
            writer = chain.nth(last - n).map(|m| m.fingerprint);
        }
        Self::read_serial(model, &archive.text, rng, writer, mode)
    }

    // Rank zero needs the writer before it can choose the point model
    // used to decode templates, reaction counts and old encounters.
    pub(crate) fn point_text_writer(text: &str) -> Result<Option<u64>> {
        let mut params = Rows(text.split('#').nth(1).ok_or("invalid C++ restart")?.lines());
        params.expect("Parameters--update these for restart")?;
        let row = params.parameter("rMaxLimit").unwrap_or_default();
        if !row.contains(" PC1 ") {
            return Ok(None);
        }
        Ok(contact::Origin::read(row, None, true)?.writer)
    }

    pub(crate) fn import_point_origin(
        model: &'a Model,
        text: &str,
        seed: u32,
        counts: Option<&Path>,
    ) -> Result<Self> {
        Self::read_serial(
            model,
            text,
            Rng::new(seed),
            None,
            ImportMode::PointOrigin(counts),
        )
    }

    fn read_bulk_parent(
        model: &'a Model,
        parent: &'a Model,
        text: &str,
        rng: Rng,
        requested: Option<u64>,
        mode: ImportMode<'_>,
    ) -> Result<Self> {
        let saved = Self::read_serial(parent, text, rng, requested, mode)?;
        if mode == ImportMode::RigidOrigin {
            // The owners will replay every later stage after the scatter.
            Ok(saved)
        } else {
            saved.extend_bulk(model)
        }
    }

    fn read_serial(
        model: &'a Model,
        text: &str,
        rng: Rng,
        requested: Option<u64>,
        mode: ImportMode<'_>,
    ) -> Result<Self> {
        let mut sim = Self::read_serial_state(model, text, rng, requested, mode)?;
        let params = Rows(text.split('#').nth(1).ok_or("invalid C++ restart")?.lines());
        let seconds = finite(
            params
                .parameter("currSimTime (s)")
                .ok_or("missing currSimTime (s)")?,
        )?;
        sim.set_time_origin(sim.iteration, seconds)?;
        Ok(sim)
    }

    fn read_serial_state(
        model: &'a Model,
        text: &str,
        rng: Rng,
        requested: Option<u64>,
        mode: ImportMode<'_>,
    ) -> Result<Self> {
        let counts_file = match mode {
            ImportMode::Serial(file) | ImportMode::PointOrigin(file) => file,
            ImportMode::RigidOrigin => None,
        };
        if counts_file.is_some()
            && !model
                .rules
                .pair
                .as_ref()
                .is_some_and(|r| r.contact_switches())
        {
            return Err("--cpp-free-counts requires point contacts".into());
        }
        let mut sections = text.split('#');
        if sections.next() != Some("") {
            return Err("invalid C++ restart".into());
        }
        let mut section = |name: &str| -> Result<Rows<'_>> {
            let mut rows = Rows(sections.next().ok_or("missing restart section")?.lines());
            rows.expect(name)?;
            Ok(rows)
        };
        let params = section("Parameters--update these for restart")?;
        let parameter = |name: &str| -> Result<&str> {
            params
                .parameter(name)
                .ok_or_else(|| format!("missing {name}"))
        };
        let iteration = parameter("currItr")?
            .parse::<u64>()
            .map_err(|_| "invalid currItr")?;
        let types = index(parameter("numMolTypes")?)?;
        let marked = if model.editable_assembly() || model.implicit.is_some() {
            let raw = if model.compartment.is_some() {
                parameter("rMaxLimit").unwrap_or_default()
            } else {
                parameter("implicitLipidsParams")?
            };
            raw.split_once(" BR1 ")
                .or_else(|| raw.split_once(" SA1 "))
                .map(|(_, tail)| {
                    let [saved, _] = Rows(tail.lines()).fields()?;
                    saved
                        .parse::<u64>()
                        .map_err(|_| "invalid BR1 writer".to_string())
                })
                .transpose()?
        } else {
            None
        };
        if requested.is_some() && marked.is_some() && requested != marked {
            return Err("--cpp-stage disagrees with BR1 writer".into());
        }
        let writer = requested.or(marked);
        if matches!(mode, ImportMode::PointOrigin(_)) && types != model.templates.len() {
            return Err("serial point types disagree with --cpp-stage".into());
        }
        let earlier = if let Some(pair) = &model.rules.pair {
            // A binding adds a product. A contact-only addition leaves
            // species unchanged but adds a forward declaration. Count
            // records, not active channels, since a rate edit alone can
            // enable or disable the reverse of a reversible contact.
            if types == model.templates.len()
                && model
                    .before_add
                    .as_ref()
                    .is_some_and(|p| p.templates.len() == types)
            {
                let saved = index(parameter("numTotalSpecies")?)?;
                let current = model.serial_species_count() + pair.serial_products();
                if saved == current && pair.contact_switches() {
                    let header = text
                        .split_once("#Reactions")
                        .ok_or("missing C++ reactions")?
                        .1;
                    let [_, forwards, _, _, _, _] = Rows(header.trim_start().lines()).fields()?;
                    index(forwards)? < pair.serial_forwards().len()
                } else {
                    saved < current
                }
            } else {
                types < model.templates.len()
            }
        } else {
            writer.map_or(types < model.templates.len(), |id| id != model.fingerprint)
        };
        if (model.rod_assembly() || model.implicit.is_some()) && earlier {
            let parent = model
                .before_add
                .as_ref()
                .ok_or("missing surface addition prefix")?;
            return Self::read_serial(parent, text, rng, requested, mode)?.extend_surface(model);
        }
        if (model.rules.pair.is_some() || model.editable_assembly()) && earlier {
            let parent = model
                .before_add
                .as_ref()
                .ok_or("unknown serial writer or missing model prefix")?;
            return Self::read_bulk_parent(model, parent, text, rng, requested, mode);
        }
        // Only the writer has to be serial-compatible. After restoring
        // it, native additions can introduce new contact channels.
        model.check_serial_points()?;
        let flag = if model.serial_two_d() { "1" } else { "0" };
        if model.rules.pair.is_some() && !model.supports_serial_pairs() {
            return Err(
                "C++ pair import requires supported point rules and single-character states".into(),
            );
        }
        let bodies = !model.uses_dynamic_pairs() && model.serial_bodies();
        let fixed_groups = bodies || model.independent_plane();
        if bodies {
            model.check_serial_bodies()?;
        }
        if iteration > model.last_iteration()
            || types != model.templates.len()
            || index(parameter("numLipids")?)? != model.serial_lipids()
            || finite(parameter("timestep")?)? != model.dt
            || Rows(parameter("simulDimensions")?.lines()).vector()? != model.size
        {
            return Err("incompatible C++ iteration, geometry or timestep".into());
        }
        if model.implicit.is_some() || model.assembly.is_some() {
            let data = [
                section("MolTemplates")?,
                section("Reactions")?,
                section("All Molecules and coordinates")?,
                section("All Complexes and their components")?,
                section("Observables")?,
                section("counterArrays.NLoops .nCancels")?,
                section("counterArrays.bindPairList")?,
            ];
            if sections.next().is_some() {
                return Err("extra C++ restart sections".into());
            }
            if let Some(plane) = &model.implicit {
                // An original file has no writer marker. Select its table
                // before applying the next rate change. Implicit encounters
                // carry no soluble contact history across steps.
                if let Some(parent) = model.before_add.as_deref().filter(|_| writer.is_none()) {
                    if binary::check(Rows(data[1].0.clone()), &plane.serial_rules(model)).is_err() {
                        return Self::read_serial(parent, text, rng, None, mode)?
                            .extend_surface(model);
                    }
                }
                return surface::import(model, plane, iteration, rng, parameter, data);
            }
            // Original C++ files only identify the complete reaction list.
            // Equivalent lists can occur on either side of a disabled stage.
            let mut alternatives = Vec::new();
            if let Some(parent) = model.before_add.as_deref().filter(|p| {
                writer.is_none() && model.editable_assembly() && p.templates.len() == types
            }) {
                let matches = |m: &Model| -> Result<()> {
                    m.check_assembly_records(Rows(data[1].0.clone()), &m.serial_assembly_rule()?)
                };
                if matches(model).is_err() {
                    return Self::read_bulk_parent(model, parent, text, rng, None, mode);
                }
                for prior in model
                    .body_rate_sources()
                    .take_while(|p| p.templates.len() == types)
                {
                    if matches(prior).is_ok() {
                        alternatives.push(prior.fingerprint);
                    }
                }
            }
            let last = params
                .0
                .clone()
                .last()
                .ok_or("missing assembly transition times")?;
            let sim = assembly::import(
                model,
                iteration,
                rng,
                parameter,
                Rows(last.lines()).indices()?,
                data,
            )?;
            for id in alternatives {
                if sim
                    .sites
                    .history
                    .iter()
                    .any(|(&key, &(d, _))| sim.check_rigid_channel(id, key, d).is_err())
                {
                    return Err("ambiguous rigid rate history, supply --cpp-stage N (0 for the original input, count species and rate updates only)".into());
                }
            }
            return Ok(sim);
        }
        let raw = parameter("implicitLipidsParams")?;
        let (geometry, metadata) = if let Some((geometry, tail)) = raw.split_once(" RX1 ") {
            if !model.independent_serial_ids()
                && !model
                    .rules
                    .pair
                    .as_ref()
                    .is_some_and(|r| r.population.active())
            {
                return Err("unexpected RX1 extension".into());
            }
            (geometry, Some(tail))
        } else {
            (raw, None)
        };
        let removals = model.independent_serial_ids()
            || model
                .rules
                .pair
                .as_ref()
                .is_some_and(|p| !p.population.deaths.is_empty());
        if matches!(mode, ImportMode::PointOrigin(_))
            && iteration > 0
            && removals
            && metadata.is_none()
        {
            return Err("distributed point import after possible removals requires RX1 IDs or a native snapshot".into());
        }
        let geometry = geometry.split_whitespace().collect::<Vec<_>>();
        let compatible = match (geometry.as_slice(), model.sphere_radius()) {
            (["0", "0", "0", "1", radius, "0", _], Some(r)) => finite(radius)? == r,
            (["0", mode, "1", "0", _, "0", _], None) => *mode == flag,
            _ => false,
        };
        if !compatible {
            return Err("incompatible C++ boundary geometry".into());
        }
        let mut templates = section("MolTemplates")?;
        let counts = templates
            .row()?
            .split_whitespace()
            .map(index)
            .collect::<Result<Vec<_>>>()?;
        if counts.len() != model.templates.len() + 1 || counts[0] != model.templates.len() {
            return Err("invalid type counts".into());
        }
        if model.independent_plane()
            && counts[1..]
                .iter()
                .zip(&model.templates)
                .any(|(&n, t)| n != t.copies)
        {
            return Err("wrong planar population".into());
        }
        let population = counts[1..]
            .iter()
            .try_fold(0usize, |sum, &n| sum.checked_add(n))
            .ok_or("invalid C++ point population")?;
        let offsets = model.serial_state_offsets();
        let mut pools = Vec::new();
        // Independent points cannot join or split. Recorded tables and
        // last-event times must therefore be empty, even after a birth.
        let mut transitions = crate::transitions::Transitions::new(model, 0);
        if model.records_transitions() {
            let last = params
                .0
                .clone()
                .last()
                .ok_or("missing point transition times")?;
            let times = Rows(last.lines()).indices()?;
            if times.len() != transitions.0.len() {
                return Err("wrong number of point transition times".into());
            }
            for (entry, time) in transitions.0.iter_mut().zip(times) {
                if time as u64 > iteration
                    || (time != 0 && (model.rules.pair.is_none() || entry.is_none()))
                {
                    return Err("invalid point transition times".into());
                }
                if let Some(table) = entry {
                    table.last = time as u64;
                }
            }
        }
        if bodies {
            let (initial, live_units) = model.serial_body_counts(&counts[1..], iteration)?;
            if index(parameter("numComplexs")?)? != initial
                || !model.serial_total_matches(index(parameter("numTotalSpecies")?)?)
                || index(parameter("numTotalUnits")?)? != live_units
                || templates
                    .indices()?
                    .into_iter()
                    .ne(model.templates.iter().flat_map(|t| {
                        t.sites
                            .iter()
                            .enumerate()
                            .flat_map(|(j, s)| std::iter::repeat_n(j, s.states.len().max(1)))
                    }))
                || index(templates.row()?)? != model.serial_species_count()
            {
                return Err("C++ rigid population or site numbering mismatch".into());
            }
        } else {
            templates.row()?; // relative site lookup
            templates.row()?; // total states
        }
        for (i, t) in model.templates.iter().enumerate() {
            let [id, name] = templates.fields()?;
            if index(id)? != i || name != t.name {
                return Err("template order mismatch".into());
            }
            let [copies, mass, radius] = templates.fields()?;
            if bodies
                && (index(copies)? != t.copies
                    || finite(mass)? != t.mass
                    || (finite(radius)? - t.serial_radius()).abs()
                        > 1e-10 * t.serial_radius().max(1.))
            {
                return Err("C++ rigid mass or radius mismatch".into());
            }
            let flags = templates.fields::<11>()?;
            if flags[..2] != [if t.planar { "1" } else { "0" }, "0"]
                || !(flags[4] == "0" || (flags[4] == "1" && t.check_overlap))
                || index(flags[5])? != usize::from(t.transitions.is_some())
                || (t.transitions.is_some()
                    && index(flags[6])? as u64 != t.serial_transition_size())
                || flags[7..10] != ["0", "0", "0"]
            {
                return Err("unsupported C++ template options".into());
            }
            if templates.vector()? != [0.; 3]
                || templates.vector()? != t.d
                || templates.vector()? != t.dr
            {
                return Err("template geometry or diffusion mismatch".into());
            }
            if let Some(rules) = &model.rules.pair {
                pairs::check_partners(&mut templates, rules, i)?;
            } else {
                templates.expect("0")?;
            }
            if bodies {
                let (rod, point) = t.serial_shape();
                if flags[2] != if rod { "1" } else { "0" }
                    || flags[3] != if point { "1" } else { "0" }
                {
                    return Err("C++ rigid shape flags mismatch".into());
                }
                body::template(&mut templates, model, i, offsets[i])?;
            } else {
                let bonds = index(templates.row()?)?;
                for _ in 0..bonds {
                    templates.fields::<2>()?;
                }
                templates.expect("1")?;
                let site = &t.sites[0];
                if templates.fields::<2>()?[1] != site.name
                    || templates.vector()? != site.offset
                    || index(templates.row()?)? != site.states.len().max(1)
                {
                    return Err("site mismatch".into());
                }
                for j in 0..site.states.len().max(1) {
                    let label = site.states.get(j).map_or("\0", String::as_str);
                    let [absolute, name] = templates.fields()?;
                    if index(absolute)? != offsets[i] + j || name != label {
                        return Err("state mismatch".into());
                    }
                    if model.rules.pair.is_some() {
                        let (partners, indices) = model.serial_site_lists(&offsets, i, j);
                        let mut stored = templates.indices()?;
                        stored.sort_unstable();
                        if stored != partners || templates.indices()? != indices {
                            return Err("C++ site partner or rule index mismatch".into());
                        }
                        templates.expect("0")?;
                        templates.expect(&model.serial_site_changes(i, 0, j))?;
                    } else {
                        for _ in 0..4 {
                            templates.row()?;
                        }
                    }
                }
                templates.row()?; // sites with states
            }
            let mut row = templates.row()?.split_whitespace();
            let n = index(row.next().ok_or("missing C++ monomer list")?)?;
            let slots = row.map(index).collect::<Result<Vec<_>>>()?;
            if n != slots.len() || n > counts[i + 1] {
                return Err("invalid C++ monomer list length".into());
            }
            pools.push(slots);
            if let Some(table) = &mut transitions.0[i] {
                assembly::read_table(&mut templates, table, model.dt)?;
                // Pair histories can include members retired before this cut.
                // Validate them after restoring the original ID domain.
                if model.rules.pair.is_none() {
                    table.check_serial_history(counts[i + 1] as u64, population as u64)?;
                }
            }
        }
        if templates.0.any(|s| !s.trim().is_empty()) {
            return Err("extra template data".into());
        }
        if let Some(rules) = &model.rules.pair {
            if index(parameter("numTotalSpecies")?)?
                != model.serial_species_count() + rules.serial_products()
            {
                return Err("invalid C++ species count".into());
            }
            if counts[1..]
                .iter()
                .zip(&model.templates)
                .any(|(&n, t)| t.planar && n != t.copies)
            {
                return Err("wrong C++ planar pair population".into());
            }
            let rows = [
                section("Reactions")?,
                section("All Molecules and coordinates")?,
                section("All Complexes and their components")?,
                section("Observables")?,
                section("counterArrays.NLoops .nCancels")?,
                section("counterArrays.bindPairList")?,
            ];
            if sections.next().is_some() {
                return Err("extra C++ restart sections".into());
            }
            let selection = if matches!(mode, ImportMode::PointOrigin(_)) {
                Some(model.fingerprint)
            } else {
                requested
            };
            let cutoff = parameter("rMaxLimit").unwrap_or_default();
            let mut origin = if rules.contact_switches()
                && matches!(mode, ImportMode::Serial(_))
                && cutoff.contains(" PC1 ")
                && model
                    .archive_text
                    .is_some_and(|id| id == crate::checksum(text.as_bytes()))
            {
                let base = model.point_writer_ids()[0];
                if selection.is_some_and(|id| id != base) {
                    return Err("--cpp-stage disagrees with reconstructed PC1 writer".into());
                }
                contact::Origin::reconstruct(cutoff, base)?
            } else {
                contact::Origin::read(cutoff, selection, rules.contact_switches())?
            };
            if let Some(path) = counts_file {
                origin.read_subtotals(&read(path)?, iteration)?;
            }
            return pairs::import(
                model,
                rules,
                iteration,
                rng,
                (&counts[1..], transitions),
                rows,
                (metadata, origin),
            );
        }
        let mut reactions = section("Reactions")?;
        let [total, forward, back, source, transmission, species] = reactions.fields()?;
        if index(forward)? != model.rules.changes.len()
            || index(source)?
                != model.rules.sources.len()
                    + model.rules.removal.len()
                    + model.rules.parents.serial.len()
            || back != "0"
            || transmission != "0"
        {
            return Err("reaction class mismatch".into());
        }
        let mut switches = model.initial_switches();
        if bodies
            || model.rules.parents.active()
            || model.rules.observes_population()
            || !switches.is_empty()
            || model.rules.changes.iter().any(|c| c.label.is_some())
            || (!model.rules.population_rows.is_empty() && !model.rules.changes.is_empty())
        {
            if index(total)? != model.rules.changes.len() + index(source)?
                || !model.serial_total_matches(index(species)?)
                || (bodies && index(species)? != index(parameter("numTotalSpecies")?)?)
            {
                return Err("C++ independent reaction counts mismatch".into());
            }
            let (absolute, records) = model.independent_records(&offsets);
            for (i, change) in model.rules.changes.iter().enumerate() {
                pairs::read_transition(
                    &mut reactions,
                    model,
                    (
                        absolute[i],
                        i,
                        change.label.as_deref().unwrap_or("nonspecified"),
                    ),
                    offsets[change.from.kind],
                    change.from,
                    change.to,
                    change.rates[0].rate,
                )?;
            }
            binary::check(reactions, &records)?;
        }
        let mut rows = section("All Molecules and coordinates")?;
        let [slots, active] = rows.fields()?;
        let count = index(slots)?;
        if active != slots {
            return Err("empty particle slots unsupported".into());
        }
        let mut particles = Vec::new();
        let mut actual = vec![0; model.templates.len()];
        for i in 0..count {
            let [id, empty, parent, kind, _] = rows.fields()?;
            let kind = index(kind)?;
            let t = model.templates.get(kind).ok_or("invalid template")?;
            let [mass, flags @ ..] = rows.fields::<6>()?;
            if index(id)? != i
                || (fixed_groups && (index(parent)? != i || finite(mass)? != t.mass))
                || empty != "0"
                || flags != [if t.planar { "1" } else { "0" }, "0", "0", "0", "0"]
            {
                return Err("unsupported C++ particle".into());
            }
            let center = rows.vector()?;
            let (pose, states) = if bodies {
                body::sites(&mut rows, t, kind, offsets[kind], center)?
            } else {
                for expected in ["1 0", "0", "0", "1"] {
                    rows.expect(expected)?
                }
                let [absolute, rel, ty, state, label, bound] = rows.fields()?;
                let state = index(state)?;
                let states = &t.sites[0].states;
                if rel != "0"
                    || index(ty)? != kind
                    || bound != "0"
                    || state >= states.len().max(1)
                    || index(absolute)? != offsets[kind] + state
                    || label != states.get(state).map_or("\0", String::as_str)
                    || rows.vector()? != center
                {
                    return Err("invalid or bound point site".into());
                }
                (vec![[0.; 3]], vec![state])
            };
            for _ in 0..6 {
                rows.expect("0")?
            }
            let x = Particle {
                id: crate::ParticleId(i as u64),
                kind,
                center,
                offsets: pose,
                states,
            };
            x.validate_independent_plane(model)?;
            if model
                .sphere_radius()
                .is_some_and(|r| !crate::sphere::inside(&x, r))
            {
                return Err("C++ particle outside sphere".into());
            }
            if !x.inside(model.size) {
                return Err("C++ particle outside box".into());
            }
            actual[kind] += 1;
            particles.push(x);
        }
        rows.expect("0")?;
        if actual != counts[1..] || rows.0.any(|s| !s.trim().is_empty()) {
            return Err("particle count mismatch".into());
        }
        let removal_order = removal_order(model, &particles, pools)?;
        let mut complexes = section("All Complexes and their components")?;
        if complexes.fields::<2>()? != [slots, slots] {
            return Err("expected one complex per particle".into());
        }
        let mut seen = vec![false; count];
        for (slot, particle) in particles.iter().enumerate() {
            if fixed_groups {
                body::group(&mut complexes, model, particle, slot)?;
                continue;
            }
            let [_, empty, _, _] = complexes.fields()?;
            if empty != "0" {
                return Err("empty complex".into());
            }
            for _ in 0..5 {
                complexes.row()?;
            }
            let [n, id] = complexes.fields()?;
            let id = index(id)?;
            if n != "1" || id >= count || seen[id] {
                return Err("expected unique singleton complex".into());
            }
            seen[id] = true;
            complexes.row()?;
            if model.records_transitions() {
                if complexes.indices()? != vec![0; model.templates.len()] {
                    return Err("invalid independent component clock".into());
                }
            } else {
                complexes.row()?;
            }
        }
        complexes.expect("0")?;
        let mut observed = section("Observables")?;
        observed.expect(&switches.len().to_string())?;
        for (name, value) in &mut switches {
            let [label, saved] = observed.fields()?;
            if label != name {
                return Err("invalid serial state observable".into());
            }
            *value = saved
                .parse()
                .map_err(|_| "invalid serial state observable")?;
        }
        observed.finish()?;
        section("counterArrays.NLoops .nCancels")?;
        section("counterArrays.bindPairList")?.row()?;
        let mut sim = Self {
            model,
            iteration,
            next_id: count as u64,
            complexes: Default::default(),
            sites: crate::assembly::SiteState {
                switches,
                ..Default::default()
            },
            removal_order,
            time_origin: None,
            bond_changes: Vec::new(),
            history: Default::default(),
            associations: Default::default(),
            particles,
            rng,
        };
        if let Some(tail) = metadata {
            assembly::restore_ids(&mut sim, tail)?;
        } else if bodies && removals {
            body::restore_unmarked_ids(&mut sim, &counts[1..])?;
        }
        model
            .validate_observations(&sim.sites.switches, iteration, count, sim.next_id)
            .map_err(|_| "invalid serial state observable")?;
        Ok(sim)
    }
}
