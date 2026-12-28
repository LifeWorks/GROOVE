//! Fixed two-site chains, rings and implicit surface assemblies from the serial writer.
//! The binding list determines the draw order, independent of slot order.
use super::{
    binary::{self, close},
    body, finite, index, pairs, Model, Particle, Result, Rng, Rows, Simulation,
};
use crate::{
    assembly::{Key, SiteState},
    complex::Complexes,
    spatial::distance,
    transitions::{Table, Transitions},
    Endpoint, ParticleId,
};
use std::collections::BTreeMap;

impl crate::site_rules::Product {
    fn serial_forward(&self) -> bool {
        !self.contact_change.is_some_and(|c| c.reverse)
    }

    fn serial_backward(&self) -> bool {
        self.contact_change
            .is_none_or(|c| c.reversible && !c.reverse)
    }

    // Both substrate states share a forward ID. The catalyst lists
    // both as possible partners, even when the reverse rate vanishes.
    pub(super) fn serial_side(&self, kind: usize, site: usize, state: usize) -> Option<usize> {
        (0..2).find(|&i| {
            self.serial_forward()
                && (self.kinds[i], self.sites[i]) == (kind, site)
                && (self.states[i].unwrap_or(0) == state
                    || self
                        .contact_change
                        .is_some_and(|c| c.reversible && c.side == i && c.target == state))
        })
    }
}

impl Model {
    pub(crate) fn serial_compartment_flags(&self, kind: usize) -> String {
        let Some(c) = &self.compartment else {
            return "0 0 0 -1".into();
        };
        let side = if c.interior(kind) { "0 1" } else { "1 0" };
        match c.transmission_index(kind) {
            Some(index) => format!("{side} 1 {index}"),
            None => format!("{side} 0 -1"),
        }
    }

    // Rod localization disables center checks internally. The serial
    // parameter still records the original default separation.
    pub(crate) fn serial_assembly_separation(&self) -> f64 {
        if self.uses_localization() && !self.wide_sites() {
            0.1
        } else {
            self.assembly.as_ref().unwrap().separation
        }
    }

    // Expansion gives the two directions of a reversible declaration
    // the same source line. Two explicit, opposed one-way declarations
    // always have separate lines and remain separate forward records.
    pub(crate) fn serial_reverse_change(&self, id: usize) -> bool {
        if !self.optimized || self.assembly.is_none() || id == 0 {
            return false;
        }
        let changes = &self.rules.changes;
        let Some(b) = changes.get(id) else {
            return false;
        };
        let a = &changes[id - 1];
        a.line == b.line
            && a.from.kind == b.from.kind
            && a.from.site == b.from.site
            && a.from.state == Some(b.to)
            && b.from.state == Some(a.to)
    }

    pub(crate) fn serial_switches_before(&self, line: usize) -> usize {
        self.rules
            .changes
            .iter()
            .enumerate()
            .filter(|(j, c)| c.line < line && self.serial_reverse_change(*j))
            .count()
    }

    pub(crate) fn serial_change_back(&self, id: usize) -> Option<usize> {
        if !self.serial_reverse_change(id) && !self.serial_reverse_change(id + 1) {
            return None;
        }
        let line = self.rules.changes[id].line;
        let bound = self
            .assembly
            .iter()
            .flat_map(|a| &a.products)
            .filter(|p| p.line < line && p.serial_backward())
            .count();
        Some(bound + self.serial_switches_before(line))
    }

    pub(crate) fn serial_back_product(&self, id: usize) -> usize {
        let products = &self.assembly.as_ref().unwrap().products;
        products[..id]
            .iter()
            .filter(|p| p.serial_backward())
            .count()
            + self.serial_switches_before(products[id].line)
    }

    // The forward, reverse and bound-species lists have distinct numbering.
    pub(crate) fn serial_forward_product(&self, id: usize) -> usize {
        let Some(a) = &self.assembly else {
            return id;
        };
        a.products[..id]
            .iter()
            .filter(|p| p.serial_forward())
            .count()
            + self
                .rules
                .changes
                .iter()
                .filter(|s| s.line < a.products[id].line)
                .count()
            - self.serial_switches_before(a.products[id].line)
    }

    // The file groups records by category. C++ assigns the absolute IDs
    // before grouping, including any intervening source or sink (#225).
    pub(crate) fn serial_assembly_absolute(&self, line: usize) -> usize {
        let products = self
            .assembly
            .iter()
            .flat_map(|a| &a.products)
            .filter(|p| p.line < line)
            .map(|p| usize::from(p.serial_forward()) + usize::from(p.serial_backward()))
            .sum::<usize>();
        products
            + self.rules.changes.iter().filter(|s| s.line < line).count()
            + self.serial_population_and_transfer_count(line)
    }

    pub(crate) fn serial_population_and_transfer_count(&self, line: usize) -> usize {
        self.rules
            .population_rows
            .iter()
            .filter(|p| p.line < line)
            .count()
            + 2 * self
                .compartment
                .as_ref()
                .map_or(0, |c| c.transfers.iter().filter(|t| t.line < line).count())
    }

    pub(crate) fn serial_forward_change(&self, id: usize) -> (usize, usize) {
        let line = self.rules.changes[id].line;
        let products = self
            .assembly
            .iter()
            .flat_map(|a| &a.products)
            .filter(|p| p.line < line && p.serial_forward())
            .count();
        let index = id - usize::from(self.serial_reverse_change(id));
        (
            self.serial_assembly_absolute(line),
            index + products - self.serial_switches_before(line),
        )
    }

    // C++ sorts the partner species IDs but keeps the product indices
    // in declaration order. The two arrays are not parallel mappings.
    pub(crate) fn serial_assembly_site_lists(
        &self,
        kind: usize,
        site: usize,
        state: usize,
    ) -> (Vec<usize>, Vec<usize>) {
        let mut partners = Vec::new();
        let mut indices = Vec::new();
        if let Some(a) = &self.assembly {
            for (id, p) in a.products.iter().enumerate() {
                if let Some(side) = p.serial_side(kind, site, state) {
                    let other = side ^ 1;
                    partners.push(self.assembly_species(p, other));
                    if let Some(c) = p.contact_change.filter(|c| c.reversible && c.side == other) {
                        let k = p.kinds[other];
                        partners.push(
                            self.templates[k]
                                .serial_site_base(self.assembly_offset(k), p.sites[other])
                                + c.target,
                        );
                    }
                    indices.push(self.serial_forward_product(id));
                }
            }
        }
        partners.sort_unstable();
        (partners, indices)
    }

    pub(crate) fn assembly_species(&self, p: &crate::site_rules::Product, side: usize) -> usize {
        let kind = p.kinds[side];
        self.templates[kind].serial_site_base(self.assembly_offset(kind), p.sites[side])
            + p.states[side].unwrap_or(0)
    }
    pub(crate) fn assembly_offset(&self, kind: usize) -> usize {
        self.templates[..kind]
            .iter()
            .flat_map(|t| &t.sites)
            .map(|s| s.states.len().max(1))
            .sum()
    }
    pub(crate) fn serial_product_count(&self) -> usize {
        self.assembly.as_ref().map_or(0, |a| {
            a.products
                .iter()
                .filter(|p| p.contact_change.is_none())
                .count()
        })
    }
    pub(crate) fn serial_product(&self, index: usize) -> usize {
        self.assembly.as_ref().unwrap().products[..index]
            .iter()
            .filter(|p| p.contact_change.is_none())
            .count()
    }
    pub(crate) fn product_for_serial(&self, index: usize) -> Result<usize> {
        self.assembly
            .as_ref()
            .unwrap()
            .products
            .iter()
            .enumerate()
            .filter(|(_, p)| p.contact_change.is_none())
            .nth(index)
            .map(|(i, _)| i)
            .ok_or("invalid serial product".into())
    }

    pub(crate) fn serial_assembly_neighbors(&self, kind: usize) -> Vec<usize> {
        let mut partners: Vec<_> = self
            .assembly
            .iter()
            .flat_map(|a| &a.products)
            .filter_map(|p| {
                p.kinds
                    .iter()
                    .position(|&k| k == kind)
                    .map(|side| p.kinds[side ^ 1])
            })
            .collect();
        partners.sort_unstable();
        partners.dedup();
        partners
    }

    pub(crate) fn serial_assembly_rule(&self) -> Result<String> {
        self.assembly_records(false)
    }

    pub(super) fn check_assembly_records(&self, rows: Rows<'_>, expected: &str) -> Result<()> {
        // Compare complete reaction tables. Never switch between writers
        // within a table or accept a permutation of individual fields.
        // Match the original grouped-switch count only in the total field.
        // Compare every other field, including the real binding species IDs.
        let adjusted;
        let [_, _, _, _, _, saved] = Rows(rows.0.clone()).fields()?;
        let expected = if self.serial_total_matches(index(saved)?)
            && index(saved)? != self.serial_species_count() + self.serial_product_count()
        {
            let (header, rest) = expected
                .split_once('\n')
                .ok_or("missing serial reactions")?;
            let (prefix, _) = header.rsplit_once(' ').ok_or("missing serial species")?;
            adjusted = format!("{prefix} {saved}\n{rest}");
            &adjusted
        } else {
            expected
        };
        let first = binary::check(Rows(rows.0.clone()), expected);
        if first.is_err()
            && self.assembly.as_ref().is_some_and(|assembly| {
                assembly
                    .products
                    .iter()
                    .any(|p| p.contact_change.is_some_and(|c| c.side == 0))
            })
            && binary::check(rows, &self.assembly_records(true)?).is_ok()
        {
            return Ok(());
        }
        first
    }

    fn assembly_records(&self, cpp_plane_order: bool) -> Result<String> {
        let a = self.assembly.as_ref().ok_or("missing assembly rules")?;
        let unsupported = "serial assembly exchange requires fixed site types or a supported surface or compartment assembly in a box, with one loop multiplier per product";
        // The model compiler already checks each network topology. The
        // 11-product adapter has one capture, three gated targets, six
        // leg products sharing a label and one inactive center exclusion.
        // The five-type network has anchors on types 1 and 3. The
        // dual-binder family can also have 17 products but anchors type 2.
        let layout = (self.templates.len(), a.products.len());
        let extended = layout == (5, 17)
            && a.products.iter().any(|p| p.kinds == [1, 0])
            && a.products.iter().any(|p| p.kinds == [3, 0])
            && !a.products.iter().any(|p| p.kinds == [2, 0]);
        // The compiler guarantees one irreversible side anchor and five
        // distinct symmetric products, including the inactive tip.
        let slab = layout == (2, 6) && self.side_anchor() && self.templates[1].sites.len() == 6;
        // v15 records the three competing contacts in attachment order.
        // The header carries the initial number of bodies. Additional
        // contiguous slots can follow any number of initial bodies.
        let multi = matches!(layout, (2, 2 | 10)) && self.multi_anchor();
        let dual = matches!(layout.0, 4 | 5) && a.products.iter().any(|p| p.kinds == [2, 0]);
        let indirect = self.surface_network()
            && (dual || extended || matches!(layout, (3, 5 | 11) | (4, 7)))
            && !self.side_anchor()
            && !self.multi_anchor();
        let implicit_rods = self.rod_assembly();
        let surface = implicit_rods
            || self.rotating_sphere()
            || self.two_sources()
            || a.reservoir.is_some()
                && a.local
                && self.templates[0].implicit
                && (indirect
                    || self.lipid_network()
                    || slab
                    || multi
                    || !self.surface_network()
                        && a.products.iter().filter(|p| !p.kinds.contains(&0)).count() == 1);
        // The v16 point is a real molecule, with its own slot and mass.
        // Switching variants also retain the state of each planar point.
        let rods = self.explicit_plane() && !self.wide_sites();
        let explicit = self.state_plane() || rods || self.explicit_network() && layout == (3, 10);
        let bulk = !a.local
            && (self.bulk_population() || self.variable_site_count() && !self.changing_assembly());
        let transmission = self.compartment.is_some();
        let network = surface || explicit || transmission || bulk;
        if (!network && (a.local || a.reservoir.is_some()))
            || (self.sphere_radius().is_some()
                && !self.rotating_sphere()
                && !implicit_rods
                && !self.editable_bulk_assembly())
            || (self.before_add.is_some() && !self.editable_assembly())
            || (self.changing_assembly() && !multi && !bulk && !self.two_sources())
            // The cluster option is a common header field checked
            // against the input on read. It does not change the layout.
            || self.templates.iter().enumerate().any(|(k, t)| {
                (t.copies == 0
                    && !explicit
                    && !transmission
                    && !self.bulk_population()
                    && !self.fixed_bulk_assembly())
                    || t.planar
                        != if rods {
                            t.sites.len() == 1
                        } else {
                            explicit && k == 0
                        }
                    || t.implicit != (surface && k == 0)
                    || (!network && t.sites.len() != 2)
                    || (network
                        && !bulk
                        && !dual
                        && t.transitions.is_some()
                        && !(extended && k == 4
                            || slab && k == 1
                            || indirect && layout == (3, 11) && k == 2))
                    || (!self.state_plane()
                        && t.sites.iter().any(|s| {
                            !s.states.is_empty()
                                && (!(self.fixed_two_site_bulk() || bulk || transmission || self.lipid_network())
                                    || s.states.iter().any(|v| v.len() != 1 || !v.is_ascii()))
                        }))
            })
        {
            return Err(unsupported.into());
        }
        if self
            .templates
            .iter()
            .any(|t| t.serial_transition_size() > i32::MAX as u64)
        {
            return Err("transition matrix width exceeds the C++ int range".into());
        }
        if self.rules.changes.iter().enumerate().any(|(i, c)| {
            self.rules.changes[..i]
                .iter()
                .any(|other| other.from == c.from)
        }) {
            return Err("different actions on one state require native checkpoints".into());
        }
        let mut rules = Vec::new();
        for (id, p) in a.products.iter().enumerate() {
            if p.switch_on_release
                .as_ref()
                .is_some_and(|c| c.label.contains('#') || c.label.contains(char::is_whitespace))
            {
                return Err("invalid serial coupling label".into());
            }
            if surface && !indirect && !multi && !self.lipid_network() && p.conditional() {
                return Err(unsupported.into());
            }
            let angles = p.angles;
            rules.push(binary::Rule {
                contact_change: p.contact_change,
                cpp_plane_order,
                // Carrier-first declarations retain the original angles.
                // Only the internal endpoint indices were swapped.
                endpoints: [0, 1].map(|slot| {
                    let i = if (slab || multi && !self.two_anchors()) && p.kinds == [1, 0] {
                        1 - slot
                    } else {
                        slot
                    };
                    (p.kinds[i], p.sites[i], self.assembly_species(p, i))
                }),
                label: &p.label,
                observable: p.observable.as_deref(),
                radius: p.radius,
                length: p.surface_length,
                rates: p
                    .serial_rates()
                    .map(|(mut values, auxiliary)| {
                        if p.contact_change.is_some_and(|c| c.reversible && !c.reverse) {
                            // A zero reverse rate still needs an archive record.
                            values[1] = a
                                .products
                                .get(id + 1)
                                .filter(|q| q.line == p.line && !q.serial_forward())
                                .map_or(0., |q| q.base_rate());
                        }
                        binary::Rate { values, auxiliary }
                    })
                    .collect(),
                angles: [
                    angles.theta[0],
                    angles.theta[1],
                    angles.phi[0],
                    angles.phi[1],
                    angles.omega,
                ],
                normals: angles.normals,
                range: p.loop_cutoff / p.radius,
                exclude_bound: p.exclude_bound,
                cooperation: p.serial_cooperation().ok_or(unsupported)?,
            });
        }
        Ok(binary::Rule::records(self, &rules))
    }
}

pub(super) fn read_table(rows: &mut Rows<'_>, table: &mut Table, dt: f64) -> Result<()> {
    for times in &mut table.lifetimes {
        let values = rows.list()?;
        for value in values {
            times.push(Table::serial_steps(finite(value)?, dt, table.last)?);
        }
    }
    rows.expect("")?;
    for row in &mut table.matrix {
        let mut values = rows.row()?.split_whitespace();
        for cell in row {
            *cell = index(values.next().ok_or("short assembly transition row")?)? as u64;
        }
        if values.next().is_some() {
            return Err("long assembly transition row".into());
        }
    }
    rows.expect("")
}

impl Table {
    pub(super) fn check_serial_history(&self, copies: u64, issued: u64) -> Result<()> {
        let limit = self.last.saturating_mul(issued);
        for (size, times) in self.lifetimes.iter().enumerate() {
            if times.len() as u64 > limit || (size as u64 >= copies && !times.is_empty()) {
                return Err("unreachable assembly lifetime count".into());
            }
        }
        for (to, row) in self.matrix.iter().enumerate() {
            for (from, &cell) in row.iter().enumerate() {
                if cell > limit.saturating_mul(3).min(i64::MAX as u64)
                    || (cell != 0 && to.max(from) as u64 >= copies)
                {
                    return Err("unreachable assembly transition count".into());
                }
            }
        }
        Ok(())
    }
}

fn template(
    mut rows: Rows<'_>,
    model: &Model,
    slots: &[Slot],
    transitions: &mut Transitions,
) -> Result<Vec<usize>> {
    let mut monomers = Vec::new();
    let count = model.serial_species_count();
    if rows
        .indices()?
        .into_iter()
        .ne(model.templates.iter().enumerate().map(|(kind, t)| {
            if model.compartment.is_some()
                || model.bulk_population()
                || (model.two_sources() && !t.implicit)
            {
                slots.iter().filter(|s| s.kind == kind).count()
            } else if t.implicit {
                1
            } else if model.changing_assembly() {
                slots.len()
            } else {
                t.copies
            }
        }))
        || rows
            .indices()?
            .into_iter()
            .ne(model.templates.iter().flat_map(|t| {
                t.sites
                    .iter()
                    .enumerate()
                    .flat_map(|(i, s)| std::iter::repeat_n(i, s.states.len().max(1)))
            }))
        || index(rows.row()?)? != count
    {
        return Err("C++ assembly template counts".into());
    }
    let mut start = 0usize;
    // In the absence of destruction, the serial writer keeps the initial
    // monomer lists across transmission. Rust exports the current lists.
    // All templates in an archive must agree on one convention.
    let (mut initial_pools, mut current_pools) = (true, true);
    for (kind, t) in model.templates.iter().enumerate() {
        rows.expect(&format!("{kind} {}", t.name))?;
        let [n, mass, r] = rows.fields()?;
        let (rod, point) = t.serial_shape();
        if index(n)? != t.copies
            || !close(finite(mass)?, t.mass)
            || !close(finite(r)?, t.serial_radius())
        {
            return Err("C++ assembly template dimensions".into());
        }
        rows.expect(&format!(
            "{} {} {} {} {} {} {} {}",
            u8::from(t.planar || t.implicit),
            u8::from(t.implicit),
            u8::from(rod),
            u8::from(point),
            u8::from(t.check_overlap),
            u8::from(t.transitions.is_some()),
            t.serial_transition_size(),
            model.serial_compartment_flags(kind)
        ))?;
        if rows.vector()? != [0.; 3] || rows.vector()? != t.d || rows.vector()? != t.dr {
            return Err("C++ assembly template mobility".into());
        }
        let mut partners = rows.indices()?;
        partners.sort_unstable();
        if partners != model.serial_assembly_neighbors(kind) {
            return Err("C++ assembly partner types".into());
        }
        body::template(&mut rows, model, kind, model.assembly_offset(kind))?;
        if t.implicit {
            rows.expect("0")?;
            start = 1;
            continue;
        }
        let live = if model.bulk_population() {
            slots.iter().filter(|s| s.kind == kind).count()
        } else if model.changing_assembly() {
            slots.len()
        } else {
            t.copies
        };
        let end = start
            .checked_add(live)
            .ok_or("assembly population overflow")?;
        // With removal enabled, only an unbound molecule is eligible.
        let eligible = (start..end).filter(|&s| {
            !model.multi_anchor()
                || model.rules.removal.is_empty()
                || slots[s - 1].anchors.is_empty()
        });
        let pool = rows.indices()?;
        let matches = if model.two_sources() {
            pool.is_empty()
        } else if model.ordered_body_sink(kind) {
            // Released members need not follow slot order. Validate membership
            // separately and recover the saved sampling order after RX1.
            let mut sorted = pool.clone();
            sorted.sort_unstable();
            monomers.extend(pool);
            sorted.into_iter().eq((0..slots.len())
                .filter(|&i| slots[i].kind == kind && slots[i].peers.iter().all(Option::is_none)))
        } else if model.bulk_population() {
            pool.into_iter().eq((0..slots.len()).filter(|&i| {
                model
                    .rules
                    .removal
                    .first()
                    .is_some_and(|(p, _)| p.kind == kind)
                    && slots[i].kind == kind
                    && slots[i].peers.iter().all(Option::is_none)
            }))
        } else if model.compartment.is_some() {
            initial_pools &= pool.iter().copied().eq(start..end);
            current_pools &= pool
                .into_iter()
                .eq((0..slots.len()).filter(|&s| slots[s].kind == kind));
            initial_pools || current_pools
        } else {
            pool.into_iter().eq(eligible)
        };
        if !matches {
            return Err("C++ assembly sampling list".into());
        }
        if let Some(table) = &mut transitions.0[kind] {
            read_table(&mut rows, table, model.dt)?;
            table.check_serial_history(t.copies as u64, table.clocks.len() as u64)?;
        }
        start = end;
    }
    rows.finish()?;
    Ok(monomers)
}

#[derive(Clone, Copy, PartialEq)]
struct Binding {
    peer: usize,
    site: usize,
    product: usize,
}

struct Slot {
    group: usize,
    kind: usize,
    peers: Vec<Option<Binding>>,
    anchors: Vec<usize>,
    lipid_product: Option<usize>,
    capture: bool,
    transfer_pose: bool,
    order: Vec<usize>,
}

type History = BTreeMap<Key, [f64; 3]>;

fn contacts(
    rows: &mut Rows<'_>,
    i: usize,
    n: usize,
    shift: usize,
    is_anchor: impl Fn(usize) -> bool,
    old: &mut History,
) -> Result<bool> {
    let peers = rows.indices()?;
    let own = rows.indices()?;
    let other = rows.indices()?;
    let weights = rows.list()?;
    let survival = rows.list()?;
    let distances = rows.list()?;
    if [
        own.len(),
        other.len(),
        weights.len(),
        survival.len(),
        distances.len(),
    ] != [peers.len(); 5]
    {
        return Err("unequal assembly contact arrays".into());
    }
    let mut carrier = false;
    for (k, &j) in peers.iter().enumerate() {
        if j == 0 && shift == 1 {
            // Surface trials are sampled anew. A contact on an occupied
            // site dates the attachment to this update.
            if !is_anchor(own[k])
                || (0..k).any(|idx| peers[idx] == 0 && own[idx] == own[k])
                || other[k] != 0
                || finite(weights[k])? != 1.
                || !(0. ..=1.).contains(&finite(survival[k])?)
                || finite(distances[k])? < 0.
            {
                return Err("invalid implicit assembly contact".into());
            }
            carrier = true;
            continue;
        }
        let j = j.checked_sub(shift).ok_or("unexpected carrier encounter")?;
        if j == i || j >= n {
            return Err("invalid assembly encounter sites".into());
        }
        let mut key = [
            Endpoint::new(i as u64, own[k]),
            Endpoint::new(j as u64, other[k]),
        ];
        key.sort_unstable();
        let record = [
            finite(distances[k])?,
            finite(weights[k])?,
            finite(survival[k])?,
        ];
        if old.insert(key, record).is_some() {
            return Err("duplicate assembly encounter".into());
        }
    }
    Ok(carrier)
}

fn particle(
    rows: &mut Rows<'_>,
    model: &Model,
    i: usize,
    initial_type: usize,
    n: usize,
    iteration: u64,
    old: &mut History,
) -> Result<(Particle, Slot)> {
    let [slot, empty, group, kind, cell] = rows.fields()?;
    // Transmission changes a slot's live type without changing its ID.
    let ty = if model.compartment.is_some() || model.two_sources() || model.bulk_population() {
        index(kind)?
    } else {
        initial_type
    };
    let t = model.templates.get(ty).ok_or("invalid assembly type")?;
    let transferred = iteration > 0
        && ty != initial_type
        && model
            .compartment
            .as_ref()
            .is_some_and(|c| c.destination(initial_type) == Some(ty) && c.active(initial_type));
    if t.implicit {
        return Err("implicit type in explicit slots".into());
    }
    let [mass, a, b, c, d, e] = rows.fields()?;
    let shift = usize::from(model.reservoir().is_some());
    let width = t.sites.len();
    let anchor = |s| model.reservoir().and_then(|plane| plane.for_site(ty, s));
    if index(slot)? != i + shift
        || empty != "0"
        || index(kind)? != ty
        || cell.parse::<i32>().is_err()
        || !close(finite(mass)?, t.mass)
        || index(a)? != usize::from(t.planar)
        || [b, d, e] != ["0"; 3]
    {
        return Err("invalid assembly slot".into());
    }
    let center = rows.vector()?;
    if model
        .compartment
        .as_ref()
        .is_some_and(|c| !c.accepts(ty, center))
    {
        return Err("wrong compartment side in serial archive".into());
    }
    let free = rows.indices()?;
    let sites = rows.indices()?;
    let mut peers = rows.indices()?;
    if sites.len() != peers.len() || sites.len() + free.len() != width {
        return Err("inconsistent assembly occupancy".into());
    }
    // Loop closure can put the bound sites and bound partners in
    // different orders. The individual site records specify the mapping.
    let mut bound = vec![false; width];
    let mut order = vec![usize::MAX; width];
    for (rank, &site) in free.iter().chain(&sites).enumerate() {
        if site >= width || order[site] != usize::MAX {
            return Err("invalid assembly site list".into());
        }
        order[site] = rank;
        bound[site] = rank >= free.len();
    }
    if width == 2 && free.len() < 2 {
        order = vec![0, 1];
    }
    // Preserve the declared bound list, including repeated carrier slot
    // zero. The release cursor visits sites in this order.
    let anchors: Vec<_> = sites
        .iter()
        .copied()
        .filter(|&s| anchor(s).is_some())
        .collect();
    if index(c)? != anchors.len() {
        return Err("invalid implicit link count".into());
    }
    rows.expect(&width.to_string())?;
    let mut offsets = Vec::new();
    let mut states = Vec::new();
    // Transmission resets the full pose to the unrotated template. For
    // this pose subtracting a large center would lose tiny components.
    let mut reset_pose = model
        .compartment
        .as_ref()
        .is_some_and(|c| c.destination(ty).is_some());
    let mut occupied = vec![None; width];
    let mut lipid_product = None;
    for (s, is_bound) in bound.into_iter().enumerate() {
        // At a shared site the occupied species selects the product.
        // Verify its ID again in the local link and the ordered bond list.
        let [species, local, kind, state, name, flag] = rows.fields()?;
        let abs = index(species)?;
        let state = index(state)?;
        let label = t.sites[s].states.get(state).map_or("\0", String::as_str);
        // The C++ transmission initializer clears unqualified spectator
        // names (#167). Recover only the numeric default on a free site
        // after a side change. The species check below must also agree.
        let unnamed_default = transferred && !is_bound && state == 0 && name == "\0";
        if state >= t.sites[s].states.len().max(1) || (name != label && !unnamed_default) {
            return Err("invalid assembly state".into());
        }
        states.push(state);
        let base = t.serial_site_base(model.assembly_offset(ty), s);
        // The original transmitter can leave the free site's absolute
        // species at its base despite writing the product label and local
        // state correctly (#480). A return trip may restore the initial kind.
        let legacy_product = iteration > 0
            && abs == base
            && state != 0
            && model
                .compartment
                .as_ref()
                .and_then(|c| c.incoming_state(ty))
                == Some((s, state));
        if index(local)? != s
            || index(kind)? != ty
            || flag != if is_bound { "1" } else { "0" }
            || (!is_bound && abs != base + state && !legacy_product)
        {
            return Err("invalid assembly site record".into());
        }
        let site = rows.vector()?;
        reset_pose = reset_pose
            && (0..3).all(|k| body::written_coordinate(site[k], center[k] + t.sites[s].offset[k]));
        offsets.push(std::array::from_fn(|k| site[k] - center[k]));
        if is_bound {
            let [peer, other, product_id] = rows.fields()?;
            let j = index(peer)?;
            let serial = abs
                .checked_sub(model.serial_species_count())
                .ok_or("invalid bound species")?;
            let product = model.product_for_serial(serial)?;
            let site = index(other)?;
            if j == i + shift
                || j >= n + shift
                || index(product_id)? != model.serial_back_product(product)
            {
                return Err("invalid assembly site partner".into());
            }
            let pos = peers
                .iter()
                .position(|&v| v == j)
                .ok_or("inconsistent assembly partner list")?;
            peers.swap_remove(pos);
            if let Some(expected) = anchor(s) {
                if j != 0 || site != 0 || (!model.lipid_network() && expected != product) {
                    return Err("invalid assembly carrier bond".into());
                }
                if model.lipid_network() {
                    let r = &model.assembly.as_ref().unwrap().products[product];
                    if r.kinds != [ty, 0]
                        || r.sites != [s, 0]
                        || r.contact_change.is_some()
                        || lipid_product.replace(product).is_some()
                    {
                        return Err("incompatible carrier state or partner".into());
                    }
                }
                continue;
            }
            occupied[s] = Some(Binding {
                peer: j.checked_sub(shift).ok_or("unexpected carrier bond")?,
                site,
                product,
            });
        }
    }
    if reset_pose {
        offsets = t.sites.iter().map(|s| s.offset).collect();
    }
    let entries = old.len();
    let capture = contacts(rows, i, n, shift, |s| anchor(s).is_some(), old)? && !anchors.is_empty();
    // A transmitted monomer is created afresh. A different body can
    // still list an earlier encounter with this slot in its own record.
    let transfer_pose = reset_pose
        && (iteration > 1 || transferred)
        && free.iter().copied().eq(0..width)
        && states.iter().all(|v| *v == 0)
        && entries == old.len();
    let p = Particle {
        id: ParticleId(i as u64),
        kind: ty,
        center,
        offsets,
        states,
    };
    if !p.inside(model.size) {
        return Err("assembly pose outside box".into());
    }
    Ok((
        p,
        Slot {
            group: index(group)?,
            kind: ty,
            peers: occupied,
            anchors,
            lipid_product,
            capture,
            transfer_pose,
            order,
        },
    ))
}

fn links(mut rows: Rows<'_>, slots: &[Slot], model: &Model) -> Result<Vec<(Endpoint, Endpoint)>> {
    let products = &model.assembly.as_ref().unwrap().products;
    let base = model.serial_species_count();
    rows.expect(&(base + model.serial_product_count()).to_string())?;
    for _ in 0..base {
        rows.expect("0")?;
        rows.expect("")?;
    }
    let mut seen: Vec<_> = slots.iter().map(|s| vec![false; s.peers.len()]).collect();
    let mut edges = Vec::new();
    // The file carries a separate ordered dissociation list per product.
    for (id, product) in products.iter().enumerate() {
        if product.contact_change.is_some() {
            continue;
        }
        let [first, second] = product.sites;
        let n = index(rows.row()?)?;
        if model.reservoir().is_some() && product.kinds[1] == 0 && n != 0 {
            return Err("unexpected carrier sampling list".into());
        }
        let start = edges.len();
        for slot in rows.row()?.split_whitespace() {
            let i = index(slot)?
                .checked_sub(usize::from(model.reservoir().is_some()))
                .ok_or("invalid assembly slot")?;
            let binding = slots
                .get(i)
                .and_then(|s| s.peers.get(first).copied().flatten())
                .ok_or("missing assembly bond")?;
            let j = binding.peer;
            if binding.product != id
                || binding.site != second
                || [slots[i].kind, slots[j].kind] != product.kinds
                || seen[i][first]
                || seen[j][second]
                || slots[j].peers[second]
                    != Some(Binding {
                        peer: i,
                        site: first,
                        product: id,
                    })
                || slots[i].group != slots[j].group
            {
                return Err("inconsistent reciprocal assembly bond".into());
            }
            seen[i][first] = true;
            seen[j][second] = true;
            edges.push((
                Endpoint::new(i as u64, first),
                Endpoint::new(j as u64, second),
            ));
        }
        if edges.len() - start != n {
            return Err("assembly binding list count mismatch".into());
        }
    }
    if slots
        .iter()
        .zip(seen)
        .any(|(s, used)| used.into_iter().ne(s.peers.iter().map(Option::is_some)))
    {
        return Err("incomplete assembly binding list".into());
    }
    rows.finish()?;
    Ok(edges)
}

impl Simulation<'_> {
    pub(crate) fn serial_component_radius(&self, members: &[usize], center: [f64; 3]) -> f64 {
        if members.len() == 1
            && (self.model.compartment.is_some()
                || (self.model.optimized
                    && self.model.templates[self.particles[members[0]].kind]
                        .serial_shape()
                        .1))
        {
            // Transfers and optimized monomer points carry the template radius,
            // including the serial minimum of 0.0001 nm.
            self.model.templates[self.particles[members[0]].kind].serial_radius()
        } else {
            self.component_radius(members, center)
        }
    }

    pub(crate) fn serial_assembly_diffusion(&self, members: &[usize], bulk: [f64; 3]) -> [f64; 3] {
        let n = self.anchors(members);
        if n == 0 {
            bulk
        } else if self.model.explicit_plane() {
            let d = crate::plane::quantize(bulk[0]);
            [d, d, 0.]
        } else {
            let d = self.reservoir_diffusion(members, n);
            [d, d, 0.]
        }
    }
    pub(crate) fn serial_assembly_observables(&self) -> BTreeMap<&str, i128> {
        let mut out = BTreeMap::new();
        let Some(a) = &self.model.assembly else {
            return out;
        };
        for p in &a.products {
            if let Some(name) = p.observable.as_deref() {
                // A later bond may reuse a conversion label. Only the
                // dynamic bond list below contributes to the total.
                let value = out.entry(name).or_default();
                if let Some(change) = p.contact_change {
                    *value = if !self.model.state_plane() || self.model.tracks_plane_conversions() {
                        i128::from(self.sites.switches.get(name).copied().unwrap_or(0))
                    } else {
                        self.particles
                            .iter()
                            .filter(|p| p.kind == 0 && p.states[0] == change.target)
                            .count() as i128
                    };
                }
            }
        }
        // Imported sites are initially empty. In that case only the
        // structural contribution is known until we read #Observables.
        let declarations = self
            .model
            .rules
            .population_observations()
            .chain(self.model.rules.state_observations());
        for (_, label, _, _) in declarations {
            *out.entry(label).or_default() =
                i128::from(self.sites.switches.get(label).copied().unwrap_or(0));
        }
        for &(x, y) in &self.complexes.dynamic_bonds {
            if let Some(name) = a.lookup(self, [x, y]).and_then(|p| p.observable.as_deref()) {
                *out.entry(name).or_default() += 1;
            }
        }
        if let Some(plane) = &a.reservoir {
            for (i, &bound) in self.sites.attached.iter().enumerate() {
                if bound {
                    if let Some(name) = a.products[plane.bound_product(self, i)]
                        .observable
                        .as_deref()
                    {
                        *out.entry(name).or_default() += 1;
                    }
                }
            }
        }
        out
    }
}

// Slot zero belongs to the reusable surface carrier, not to the
// explicit bond graph. Check both records before shifting any IDs.
fn carrier(rows: &mut Rows<'_>, model: &Model) -> Result<crate::angles::rod::Carrier> {
    let t = &model.templates[0];
    let [a, b, c, d, cell] = rows.fields()?;
    let [mass, l, implicit, x, y, z] = rows.fields()?;
    let center = rows.vector()?;
    if [a, b, c, d] != ["0"; 4]
        || cell.parse::<i32>().is_err()
        || !close(finite(mass)?, t.mass)
        || [l, implicit, x, y, z] != ["1", "1", "0", "0", "0"]
        || (model.sphere_radius().is_none() && !close(center[2], -model.size[2] / 2.))
    {
        return Err("invalid surface carrier".into());
    }
    for line in ["1 0", "0", "0", "1"] {
        rows.expect(line)?;
    }
    let name = t.sites[0].states.first().map_or("\0", String::as_str);
    rows.expect(&format!("0 0 0 0 {name} 0"))?;
    let pos = rows.vector()?;
    if if let Some(r) = model.sphere_radius() {
        // Slot zero is a virtual lipid. C++ create_position_implicit_lipid
        // moves its site outside the shell by the binding radius and
        // places its center a further site length out along the same ray.
        let norm = crate::sphere::length(center);
        let arm = crate::sphere::length(t.sites[0].offset);
        let initial = (norm - r).abs() <= 1e-8;
        let external = model.assembly.as_ref().is_some_and(|a| {
            a.products
                .iter()
                .any(|p| p.kinds.contains(&0) && (norm - (r + p.radius + arm)).abs() <= 1e-8)
        });
        !norm.is_finite()
            || norm <= 0.
            || !(initial || external)
            || (distance(pos, center) - arm).abs() > 1e-8
            || (external && distance(pos, center.map(|v| v * (1. - arm / norm))) > 1e-8)
    } else {
        distance(
            pos,
            std::array::from_fn(|i| center[i] + t.sites[0].offset[i]),
        ) > 1e-8
    } {
        return Err("invalid surface carrier pose".into());
    }
    for _ in 0..6 {
        rows.expect("0")?;
    }
    Ok(crate::angles::rod::Carrier { center, site: pos })
}

// On the first spherical propagation a captured dummy starts outside
// the wall at R + sigma + arm. The molecular projection can restore R
// while the component keeps its reflected center on the same ray (#178).
fn carrier_center_matches(sim: &Simulation<'_>, center: [f64; 3], group: [f64; 3]) -> bool {
    if distance(group, center) <= 1e-8 {
        return true;
    }
    let model = sim.model;
    let Some(radius) = model.sphere_radius() else {
        return false;
    };
    if !model.rod_assembly() || sim.iteration == 0 || sim.association_count() == 0 {
        return false;
    }
    let arm = crate::sphere::length(model.templates[0].sites[0].offset);
    let sigma = model.assembly.as_ref().unwrap().radius;
    let r = crate::sphere::length(group);
    (crate::sphere::length(center) - radius).abs() <= 1e-8
        && r > 0.
        && (radius - sigma - arm - 1e-8..=radius - 1e-4 + 1e-8).contains(&r)
        && distance(center, group.map(|v| v * radius / r)) <= 1e-8
}

fn groups(
    mut rows: Rows<'_>,
    sim: &mut Simulation<'_>,
    slots: &[Slot],
    carrier: Option<[f64; 3]>,
) -> Result<()> {
    let shift = usize::from(carrier.is_some());
    let n = sim.complex_count() + shift;
    rows.expect(&format!("{n} {n}"))?;
    if let Some(center) = carrier {
        let t = &sim.model.templates[0];
        let [id, empty, r, m] = rows.fields()?;
        rows.expect("0 0 1")?;
        rows.expect("0")?;
        if [id, empty] != ["0", "0"]
            // C++ measures the radius after subtracting the computed center.
            // Even a single particle can lose a few ulps of the box coordinate.
            || (finite(r)? - t.serial_radius()).abs() > 1e-10
            || !close(finite(m)?, t.mass)
            || !carrier_center_matches(sim, center, rows.vector()?)
            || !super::surface::carrier_mobility(t, rows.vector()?)
            || rows
                .vector()?
                .into_iter()
                .zip(t.dr)
                .any(|(x, y)| !close(x, y))
        {
            return Err("invalid carrier component".into());
        }
        rows.expect("1 0")?;
        let len = sim.model.templates.len();
        if rows
            .indices()?
            .into_iter()
            .ne((0..len).map(|k| usize::from(k == 0)))
            || rows.indices()? != vec![0; len]
        {
            return Err("invalid carrier component counts".into());
        }
    }
    let mut seen = vec![false; slots.len()];
    let types = sim.model.templates.len();
    for group in shift..n {
        let [id, deleted, radius, mass] = rows.fields()?;
        let [bound, unused, flat] = rows.fields()?;
        rows.expect("0")?;
        let center = rows.vector()?;
        let d = rows.vector()?;
        let dr = rows.vector()?;
        let mut members = rows.indices()?;
        for slot in &mut members {
            *slot = slot.checked_sub(shift).ok_or("unexpected carrier member")?;
        }
        let len = members.len();
        if index(id)? != group || deleted != "0" || len == 0 || len > slots.len() {
            return Err("invalid assembly component header".into());
        }
        let mut counts = vec![0; types];
        let mut total = 0.;
        for &i in &members {
            if slots.get(i).is_none_or(|s| s.group != group) || seen[i] {
                return Err("invalid assembly component member".into());
            }
            seen[i] = true;
            counts[slots[i].kind] += 1;
            total += sim.model.templates[slots[i].kind].mass;
        }
        members.sort_unstable();
        let body = sim.component_body(&members)?;
        let anchors = sim.anchors(&members);
        let radius = finite(radius)?;
        // Earlier Rust point checkpoints wrote the geometric radius of zero.
        let valid_radius = (radius - sim.serial_component_radius(&members, body.center)).abs()
            <= 1e-7
            || (members.len() == 1
                && (sim.model.compartment.is_some() || sim.model.optimized)
                && (radius - sim.component_radius(&members, body.center)).abs() <= 1e-7);
        if index(bound)?
            != if sim.model.explicit_plane() {
                0
            } else {
                anchors
            }
            || unused != "0"
            || index(flat)? != usize::from(anchors > 0)
            || members != sim.members(members[0])
            || !close(finite(mass)?, total)
            || distance(center, body.center) > 1e-8
            || !valid_radius
            || d.into_iter()
                .zip(sim.serial_assembly_diffusion(&members, body.d))
                .chain(dr.into_iter().zip(body.dr))
                .any(|(a, b)| !close(a, b))
        {
            return Err("inconsistent assembly component properties".into());
        }
        if sim.sites.carrier.is_some()
            && sim.model.sphere_radius().is_some()
            && len == 1
            && anchors == 1
        {
            let i = members[0];
            sim.record_rod_center(i, sim.particles[i].center, center)?;
        }
        if rows.indices()? != counts {
            return Err("assembly component composition mismatch".into());
        }
        let clocks = rows.indices()?;
        if clocks.len() != types || clocks.iter().any(|&v| v as u64 > sim.iteration) {
            return Err("invalid component clock".into());
        }
        for (kind, clock) in clocks.into_iter().enumerate() {
            if let Some(table) = &mut sim.sites.transitions.0[kind] {
                if counts[kind] != 0 && clock as u64 > table.last {
                    return Err("component clock exceeds last transition".into());
                }
                if counts[kind] > table.matrix.len() {
                    return Err("assembly component exceeds transition matrix".into());
                }
                for &i in &members {
                    table.clocks[i] = clock as u64;
                }
            }
        }
    }
    rows.expect("0")?;
    if seen.contains(&false) {
        return Err("missing assembly member".into());
    }
    rows.finish()
}

fn restore_history(
    sim: &mut Simulation<'_>,
    old: History,
    slots: &[Slot],
    saved: Option<u64>,
) -> Result<()> {
    // Contacts are measured before association. Remove newly formed
    // edges to recover the motion of the two original components.
    let model = sim.model;
    if let Some(id) = saved {
        if id != model.fingerprint {
            let writer = model
                .body_rate_sources()
                .find(|m| m.fingerprint == id)
                .ok_or("unknown BR1 contact source")?;
            recover_contacts(sim, &old, slots, writer)?;
            if sim.sites.prior_rates != Some(id) {
                return Err("missing BR1 contacts".into());
            }
            return Ok(());
        }
    }
    if old.is_empty() {
        return Ok(());
    }
    let result = recover_contacts(sim, &old, slots, model);
    // Before the first step after an edit the serial rules can be newer
    // than the stored survival terms. Require one table for all contacts.
    if result.is_err() && saved.is_none() {
        for source in model.body_rate_sources() {
            if recover_contacts(sim, &old, slots, source).is_ok() {
                return Ok(());
            }
        }
    }
    result
}

// The serial lists are recorded before binding and transmission. Restore
// the former type only for validating the old collision kernel. A reset
// monomer has no surviving encounter on the destination side.
fn prior_compartment_types(
    prior: &mut Simulation<'_>,
    old: &History,
    slots: &[Slot],
    source: &Model,
) -> Result<()> {
    let Some(c) = &source.compartment else {
        return Ok(());
    };
    for key in old.keys() {
        let [i, j] = key.map(|end| prior.slot(end.particle));
        if c.interior(slots[i].kind) == c.interior(slots[j].kind) {
            continue;
        }
        let (moved, other) = match (slots[i].transfer_pose, slots[j].transfer_pose) {
            (true, false) => (i, j),
            (false, true) => (j, i),
            _ => return Err("invalid assembly encounter sites".into()),
        };
        // The retained contact may belong to a different template on
        // that side. Only the transmitted molecule identifies its source.
        let from = c
            .destination(slots[moved].kind)
            .ok_or("invalid assembly encounter transfer")?;
        let p = &mut prior.particles[moved];
        if c.interior(from) != c.interior(slots[other].kind)
            || !c.active(from)
            || c.density == 0.
            || !c
                .mirror(p.center)
                .is_some_and(|center| c.accepts(from, center))
        {
            return Err("invalid assembly encounter transfer".into());
        }
        p.kind = from;
    }
    Ok(())
}

// The serial encounter list predates selection. A successful transient
// conversion leaves no bond, but its two sites still have the projected
// contact pose. Reconstruct the source only in the validation copy.
fn prior_plane_conversions(
    saved: &Simulation<'_>,
    prior: &mut Simulation<'_>,
    old: &History,
    source: &Model,
    frozen: &mut [bool],
) -> Result<()> {
    if !source.state_plane() {
        return Ok(());
    }
    let rules = source.assembly.as_ref().unwrap();
    let paths = rules.plane_paths(&source.templates[0])?;
    let mut changed = BTreeMap::new();
    let mut selected = BTreeMap::new();
    let mut unresolved = Vec::new();
    let mut contacts = BTreeMap::<_, Vec<_>>::new();
    if !paths.removed.is_empty() {
        for &key in old.keys() {
            for end in key {
                contacts.entry(end.particle).or_default().push(key);
            }
        }
    }
    for &key in old.keys() {
        // A surviving contact with the next catalyst already has the
        // correct reactant state. A consumed contact uses its predecessor.
        if rules.lookup(prior, key).is_some() {
            continue;
        }
        for end in key {
            let i = prior.slot(end.particle);
            let p = &mut prior.particles[i];
            if p.kind != 0 || changed.contains_key(&i) {
                continue;
            }
            let initial = source.templates[0].initial_plane_state(p.id.0)?;
            let target = p.states[0];
            let [first, alternative] = paths.predecessors(initial, target, prior.iteration);
            let Some(first) = first else {
                if target != initial {
                    return Err("unreachable plane state".into());
                }
                continue;
            };
            changed.insert(i, target);
            let Some(second) = alternative else {
                p.states[0] = first;
                continue;
            };
            // A competing unselected contact can sort before the one
            // that converted this point. Use all records of this point.
            let entries = &contacts[&end.particle];
            let mut inspect = |state| {
                prior.particles[i].states[0] = state;
                let mut converted = false;
                let mut kernels = Vec::new();
                for &pair in entries {
                    let rule = rules.lookup(prior, pair)?;
                    let [a, b] = pair.map(|e| prior.position(e));
                    let matches = rule.contact_change.map(|c| c.target) == Some(target)
                        && rule.can_bind()
                        && (distance(a, b) / rule.radius - 1.).abs() <= 1e-7;
                    converted |= matches;
                    kernels.push((matches, rule.radius, rule.base_rate()));
                }
                converted.then_some(kernels)
            };
            let state = match (inspect(first), inspect(second)) {
                (Some(a), Some(b)) if a == b => {
                    // Both alternatives consume the same encounter. They
                    // are indistinguishable here, so leave this choice
                    // open for the joint count assignment.
                    prior.particles[i].states[0] = first;
                    continue;
                }
                (Some(_), Some(_)) => {
                    unresolved.push((i, first, second));
                    continue;
                }
                (Some(_), None) => first,
                (None, Some(_)) => second,
                (None, None) => return Err("missing plane conversion contact".into()),
            };
            prior.particles[i].states[0] = state;
            selected.insert(end.particle, state);
        }
    }
    if !selected.is_empty() {
        saved.validate_plane_sources(&selected)?;
    }
    // Decide any remaining different kernels only after all uniquely
    // determined points have contributed their constraints.
    for (i, first, second) in unresolved {
        let point = prior.particles[i].id;
        let mut fits = |state| {
            selected.insert(point, state);
            saved.validate_plane_sources(&selected).is_ok()
        };
        let state = match (fits(first), fits(second)) {
            (true, false) => first,
            (false, true) => second,
            (false, false) => return Err("inconsistent plane conversion counts".into()),
            (true, true) => return Err("ambiguous plane conversion contact".into()),
        };
        prior.particles[i].states[0] = state;
        selected.insert(point, state);
    }
    if changed.is_empty() {
        return Ok(());
    }
    for &key in old.keys() {
        let Some(product) = rules
            .lookup(prior, key)
            .filter(|p| p.contact_change.is_some() && p.can_bind())
        else {
            continue;
        };
        let [a, b] = product.order(prior, key);
        let (catalyst, point) = if product.kinds[0] == 0 {
            (b, a)
        } else {
            (a, b)
        };
        let i = prior.slot(point.particle);
        if changed.get(&i).copied() == product.contact_change.map(|c| c.target)
            && (distance(prior.position(point), prior.position(catalyst)) / product.radius - 1.)
                .abs()
                <= 1e-7
        {
            changed.remove(&i);
            frozen[i] = true;
            for j in prior.members(prior.slot(catalyst.particle)) {
                frozen[j] = true;
            }
        }
    }
    if !changed.is_empty() {
        return Err("missing plane conversion contact".into());
    }
    Ok(())
}

// Stock serial encounter lists describe the free species before the
// selected contact. A soluble conversion can leave the old pair in this
// list even though the saved site now carries the product state. Require
// the declared endpoints, target and accepted contact pose. Survival is
// checked below against the source channel before the record is retired.
fn prior_bulk_conversions(prior: &mut Simulation<'_>, old: &History, source: &Model) -> Result<()> {
    let Some(rules) = source.assembly.as_ref().filter(|a| !a.local) else {
        return Ok(());
    };
    if !rules.products.iter().any(|p| p.contact_change.is_some()) {
        return Ok(());
    }
    let mut changes = BTreeMap::new();
    for (&key, &[r, w, survival]) in old {
        let current = rules.lookup(prior, key);
        if current.is_some_and(|p| !p.contact_change.is_some_and(|c| c.reversible)) {
            continue;
        }
        for product in &rules.products {
            let Some(change) = product.contact_change else {
                continue;
            };
            let ends = product.order(prior, key);
            let i = change.side;
            let states = ends.map(|e| &prior.particles[prior.slot(e.particle)]);
            if ends.map(|e| e.site) != product.sites
                || states.map(|p| p.kind) != product.kinds
                || states[i].states[ends[i].site] != change.target
                || states[1 - i].states[ends[1 - i].site] != product.states[1 - i].unwrap_or(0)
                || !product.can_bind()
            {
                continue;
            }
            let [a, b] = ends.map(|e| prior.position(e));
            if (distance(a, b) / product.radius - 1.).abs() > 1e-7 {
                continue;
            }
            if let Some(active) = current {
                // A conjugate is a valid rule on the saved state, but the
                // encounter occurred before the conversion. Require both a
                // product pose and the survival of the other direction.
                if !change.reversible || product.line != active.line {
                    continue;
                }
                let d = prior.encounter_mobility(key)?;
                let compatible = |p: &crate::site_rules::Product| {
                    prior
                        .history_kernel(p, key, d, p.base_rate())
                        .ok()
                        .and_then(|k| k.weighted(r, w).ok())
                        .is_some_and(|e| {
                            pairs::compatible_survival(false, e.probability(), survival)
                        })
                };
                if !compatible(product)
                    || compatible(active) && product.base_rate() != active.base_rate()
                {
                    continue;
                }
            }
            let origin = product.states[i].ok_or("missing contact source state")?;
            if changes
                .insert(ends[i], origin)
                .is_some_and(|old| old != origin)
            {
                return Err("ambiguous soluble conversion origin".into());
            }
        }
    }
    for (end, state) in changes {
        let slot = prior.slot(end.particle);
        prior.particles[slot].states[end.site] = state;
    }
    Ok(())
}

fn recover_contacts(
    sim: &mut Simulation<'_>,
    old: &History,
    slots: &[Slot],
    source: &Model,
) -> Result<()> {
    let mut recovered = crate::assembly::History::default();
    let mut prior = sim.clone();
    let mut frozen = vec![false; sim.population()];
    for (i, slot) in slots.iter().enumerate() {
        if slot.capture {
            prior.sites.attached[i] = false;
            for j in sim.members(i) {
                frozen[j] = true;
            }
        }
    }
    let mut keep = vec![];
    for &(a, b) in &sim.complexes.dynamic_bonds {
        if old.contains_key(&[a, b]) {
            for i in sim.members(sim.slot(a.particle)) {
                frozen[i] = true;
            }
        } else {
            keep.push((a, b));
        }
    }
    prior_compartment_types(&mut prior, old, slots, source)?;
    prior.complexes = Complexes::build(sim.model, &prior.particles, keep)?;
    prior_plane_conversions(sim, &mut prior, old, source, &mut frozen)?;
    prior_bulk_conversions(&mut prior, old, source)?;
    for (&key @ [a, b], &[r, w, survival]) in old {
        if sim.iteration == 0
            || r < 0.
            || w <= 0.
            // Planar C++ quadrature can yield a small excess over one.
            // compatible_survival checks the bound and the reconstructed
            // probability below, including the stricter bulk and loop cases.
            || !survival.is_finite()
            || key
                .iter()
                .any(|e| e.site >= slots[sim.slot(e.particle)].peers.len())
            || prior.partner(a).is_some()
            || prior.partner(b).is_some()
        {
            return Err("invalid assembly contact values".into());
        }
        let p = source
            .assembly
            .as_ref()
            .unwrap()
            .lookup(&prior, key)
            .ok_or("invalid assembly encounter sites")?;
        // Contacts predate any joins in the saved step. Evaluate both
        // occupancy masks before selecting the original encounter kernel.
        let rate = p.rate(&prior, key);
        let same = prior.complexes.owner(a.particle) == prior.complexes.owner(b.particle);
        if same {
            // A serial re-export can omit the consumed contact. A
            // surviving diffusive record may now belong to two ends
            // of the same chain. Distinguish it from a loop trial.
            if r <= p.loop_cutoff * (1. + 1e-8)
                && w == 1.
                && rate.is_some_and(|r| pairs::compatible_survival(false, r.close, survival))
            {
                continue;
            }
        }
        let planar = key
            .iter()
            .all(|e| prior.anchors(&prior.members(prior.slot(e.particle))) > 0);
        let d = prior.encounter_mobility(key)?;
        let recover = |(mobility, on)| {
            let event = prior
                .history_kernel(p, key, mobility, on)
                .ok()?
                .weighted(r, w)
                .ok()?;
            pairs::compatible_survival(planar, event.probability(), survival)
                .then_some((mobility, event))
        };
        // A native re-export omits the consumed contact. Validate an
        // older free-body kernel against the serial survival scalar.
        let (d, event) = rate
            .filter(|r| !same && r.on > 0.)
            .and_then(|r| recover((d, r.on)))
            .or_else(|| {
                prior
                    .join_candidates(p, key)?
                    .into_iter()
                    .filter(|&(_, on)| on > 0.)
                    .find_map(recover)
            })
            // The consumed plane contact may be absent on re-export.
            // Require the old bulk kernel to reproduce the stored survival.
            .or_else(|| recover((prior.prior_plane_mobility(key)?, rate?.on)))
            .or_else(|| {
                if !(0. ..=1.).contains(&survival) {
                    return None;
                }
                let rule = source.assembly.as_ref()?;
                prior
                    .plane_step_event(rule, p, key, d, [r, w, 1. - survival])
                    .map(|e| (d, e))
            })
            .ok_or("invalid assembly encounter survival")?;
        if p.contact_change.is_some()
            && (!p.can_bind()
                || (!source.state_plane()
                    && source.assembly.as_ref().unwrap().lookup(sim, key).is_none()))
        {
            continue;
        }
        if key.iter().any(|e| {
            let i = sim.slot(e.particle);
            prior.particles[i].kind != slots[i].kind
                || (source.state_plane() && prior.particles[i].states != sim.particles[i].states)
        }) {
            continue;
        }
        if !key.iter().any(|e| frozen[sim.slot(e.particle)])
            || sim.before_join(key, d)
            || sim.before_plane_capture(key, d)
        {
            sim.check_rigid_channel(source.fingerprint, key, d)?;
            recovered.insert(key, (d, event));
        }
    }
    sim.sites.prior_rates = (!recovered.is_empty() && source.fingerprint != sim.model.fingerprint)
        .then_some(source.fingerprint);
    sim.sites.history = recovered;
    Ok(())
}

// A paused on-rate does not encode the earlier reflecting offset. Recover
// the actual bound coordinate for this particle and site, never a rate.
// Use the same slot and carrier readers as the subsequent full import.
pub(crate) fn archived_anchors(
    model: &Model,
    text: &str,
    iteration: u64,
) -> Result<BTreeMap<(u64, usize), f64>> {
    let mut saved = BTreeMap::new();
    // The two-source geometry has permanently inactive membrane
    // channels. No earlier capture pose is possible and the input copy
    // counts do not include later births. The full import below reads
    // every live slot using the archived population and reaction order.
    if iteration == 0
        || model.two_sources()
        || !model.reservoir().is_some_and(|p| p.has_parked_contacts())
    {
        return Ok(saved);
    }
    let section = text.split('#').nth(4).ok_or("missing serial positions")?;
    let mut rows = Rows(section.lines());
    rows.expect("All Molecules and coordinates")?;
    let [n, _] = rows.fields()?;
    let n = index(n)?.checked_sub(1).ok_or("missing carrier")?;
    carrier(&mut rows, model)?;
    let mut history = History::new();
    let mut i = 0;
    for (kind, t) in model.templates.iter().enumerate().skip(1) {
        for _ in 0..t.copies {
            let (p, slot) = particle(&mut rows, model, i, kind, n, iteration, &mut history)?;
            for site in slot.anchors {
                saved.insert((p.id.0, site), p.center[2] + p.offsets[site][2]);
            }
            i += 1;
        }
    }
    rows.expect("0")?;
    rows.finish()?;
    Ok(saved)
}

pub(super) fn import<'a, 'b>(
    model: &'a Model,
    iteration: u64,
    rng: Rng,
    parameter: impl Fn(&str) -> Result<&'b str>,
    last: Vec<usize>,
    [templates, rules, mut molecules, components, mut observations, counters, lists]: [Rows<'_>; 7],
) -> Result<Simulation<'a>> {
    let record = model.serial_assembly_rule()?;
    let a = model.assembly.as_ref().unwrap();
    let surface = a.reservoir.is_some();
    let (initial, initial_units) = model
        .templates
        .iter()
        .filter(|t| !t.implicit)
        .try_fold((0usize, 0usize), |(n, u), t| {
            Some((
                n.checked_add(t.copies)?,
                u.checked_add(t.copies.checked_mul(1 + t.sites.len())?)?,
            ))
        })
        .ok_or("assembly population overflow")?;
    // numComplexs and the template declaration retain their initial
    // values after creation. Unit, slot and live template counts grow.
    let raw = parameter("implicitLipidsParams")?;
    let marker = if model.compartment.is_some() {
        parameter("rMaxLimit")
            .unwrap_or_default()
            .split_once(" BR1 ")
            .map(|(_, tail)| (raw, tail))
    } else {
        raw.split_once(" BR1 ")
    };
    let (raw, contact_source) = if let Some((geometry, tail)) = marker {
        if model.body_rate_sources().next().is_none() {
            return Err("unexpected BR1 writer".into());
        }
        let [_, source] = Rows(tail.lines()).fields()?;
        (
            geometry,
            Some(
                source
                    .parse::<u64>()
                    .map_err(|_| "invalid BR1 contact source")?,
            ),
        )
    } else {
        (raw, None)
    };
    let (raw, added_at) = if let Some((geometry, tail)) = raw.split_once(" SA1 ") {
        let parent = model
            .last_rod_parent()
            .ok_or("unexpected SA1 addition clock")?;
        let [writer, step] = Rows(tail.lines()).fields()?;
        let at = step.parse::<u64>().map_err(|_| "invalid SA1 clock")?;
        if writer.parse::<u64>().ok() != Some(model.fingerprint)
            || at > iteration
            || at > parent.last_iteration()
        {
            return Err("incompatible SA1 writer or addition step".into());
        }
        (geometry, at)
    } else if model.last_rod_parent().is_some() {
        return Err("surface addition requires SA1 metadata or the original parent".into());
    } else {
        (raw, 0)
    };
    let variable = if model.compartment.is_some() {
        let cutoff = parameter("rMaxLimit").unwrap_or_default();
        let ids = cutoff.split_once(" BR1 ").map_or(cutoff, |(ids, _)| ids);
        ids.split_once(" RX1 ").map(|(_, tail)| (raw, tail))
    } else {
        raw.split_once(" RX1 ")
    };
    let (raw, metadata) = if let Some((geometry, tail)) = variable {
        if !model.bulk_population() {
            return Err("unexpected RX1 extension".into());
        }
        (geometry, Some(tail))
    } else {
        (raw, None)
    };
    let units = index(parameter("numTotalUnits")?)?;
    let n = if model.two_sources() {
        let counts = Rows(templates.0.clone()).indices()?;
        if counts.len() != 3
            || counts[0] != 1
            || counts[1..].iter().any(|&c| c > i32::MAX as usize)
            || counts[1..]
                .iter()
                .zip(&model.templates[1..])
                .map(|(&n, t)| n * (1 + t.sites.len()))
                .sum::<usize>()
                != units
        {
            return Err("invalid two-source population".into());
        }
        counts[1] + counts[2]
    } else if model.bulk_edit_kinds().is_some_and(|(a, b)| {
        model.compartment.is_some()
            || a != b
            || model.rules.removal.len() > 1
            || model.rules.sources.len() > 1
    }) {
        // The number of units alone cannot distinguish replacement of
        // a longer molecule from several births of a shorter template.
        let counts = Rows(templates.0.clone()).indices()?;
        if counts.len() != model.templates.len()
            || units > i32::MAX as usize
            || counts
                .iter()
                .zip(&model.templates)
                .try_fold(0usize, |sum, (&live, t)| {
                    sum.checked_add(live.checked_mul(1 + t.sites.len())?)
                })
                != Some(units)
        {
            return Err("invalid C++ source and sink counts".into());
        }
        let history = || std::iter::once(model).chain(model.body_rate_sources());
        for (kind, (&live, t)) in counts.iter().zip(&model.templates).enumerate() {
            let may_grow = history().any(|m| {
                m.rules.target_sources.contains(&kind)
                    || m.compartment
                        .as_ref()
                        .is_some_and(|c| c.destination(kind).is_some_and(|other| c.active(other)))
                    || m.rules
                        .sources
                        .iter()
                        .any(|(pat, mean)| pat.kind == kind && *mean > 0.)
            });
            let may_shrink = history().any(|m| {
                m.rules.target_sinks.contains(&kind)
                    || m.compartment.as_ref().is_some_and(|c| c.active(kind))
                    || m.rules
                        .removal
                        .iter()
                        .any(|(pat, p)| pat.kind == kind && *p > 0.)
            });
            if (iteration == 0 && live != t.copies)
                || (live > t.copies && !may_grow)
                || (live < t.copies && !may_shrink)
            {
                return Err("unreachable C++ source and sink counts".into());
            }
            let replacements = iteration > u64::from(t.copies == 0) && may_grow && may_shrink;
            if metadata.is_none() && (live < t.copies || replacements) {
                return Err("body removal requires RX1 to recover retired particle IDs".into());
            }
        }
        counts.iter().sum()
    } else if model.changing_assembly() {
        // Fixed partners can have different site counts. Only the
        // selected body's contribution changes with the population.
        let edited = &model.templates[model
            .bulk_edit_kinds()
            .map_or(usize::from(surface), |(kind, _)| kind)];
        let width = 1 + edited.sites.len();
        let fixed = initial - edited.copies;
        let fixed_units = initial_units - width * edited.copies;
        let changing_units = units
            .checked_sub(fixed_units)
            .ok_or("missing fixed assembly partners")?;
        let n = fixed
            .checked_add(changing_units / width)
            .ok_or("invalid live assembly population")?;
        // An earlier rate stage can have grown the population even when
        // creation is off at the cut. Removal and creation need not be
        // active at the same time to hide retired IDs (#239).
        let mut births = model.has_independent_sources();
        let mut losses = model.rules.removal.iter().any(|(_, chance)| *chance > 0.);
        for prior in model.body_rate_sources() {
            births |= prior.has_independent_sources();
            losses |= prior.rules.removal.iter().any(|(_, chance)| *chance > 0.);
        }
        // An initially empty system has no candidates until step two.
        let replacements = iteration > u64::from(edited.copies == 0) && births && losses;
        if model.bulk_population() && metadata.is_none() && (n < initial || replacements) {
            return Err("body removal requires RX1 to recover retired particle IDs".into());
        }
        if units > i32::MAX as usize
            || !changing_units.is_multiple_of(width)
            || (n == 0 && metadata.is_none())
            || (model.multi_anchor() && n < initial)
            || (n != initial && (iteration == 0 || (n > initial && !births)))
        {
            return Err("invalid live assembly population".into());
        }
        n
    } else {
        // A passage conserves the body count but can change the site count.
        // template() checks these live counts again against the actual slots.
        let expected = if model.compartment.is_some() {
            let counts = Rows(templates.0.clone()).indices()?;
            if counts.len() != model.templates.len() || counts.iter().any(|&live| live > initial) {
                return Err("inconsistent C++ compartment counts".into());
            }
            counts
                .iter()
                .zip(&model.templates)
                .try_fold(0usize, |sum, (&live, t)| {
                    sum.checked_add(live.checked_mul(1 + t.sites.len())?)
                })
        } else {
            Some(initial_units)
        };
        if expected != Some(units) {
            return Err("inconsistent C++ assembly unit count".into());
        }
        initial
    };
    let count = n + usize::from(surface);
    let geometry = if let Some((geometry, extension)) = raw.split_once(" TX1 ") {
        let c = model
            .compartment
            .as_ref()
            .ok_or("unexpected TX1 metadata")?;
        let parts: Vec<_> = extension.split_whitespace().collect();
        let [d, rho, n, records @ ..] = parts.as_slice() else {
            return Err("incomplete TX1 compartment metadata".into());
        };
        if index(n)? != 2 * c.transfers.len()
            || records.len() != 6 * c.transfers.len()
            || finite(d)? != c.diffusion
            || finite(rho)? != c.density
        {
            return Err("mismatched TX1 compartment metadata".into());
        }
        for (fields, transfer) in records.as_chunks::<6>().0.iter().zip(&c.transfers) {
            let names = transfer.site_names(&model.templates);
            for (side, direction) in fields.as_chunks::<3>().0.iter().enumerate() {
                if direction[..2] != [names[side], names[side ^ 1]]
                    || finite(direction[2])? != transfer.contact
                {
                    return Err("mismatched TX1 compartment metadata".into());
                }
            }
        }
        geometry
    } else {
        if model
            .compartment
            .as_ref()
            .is_some_and(|c| c.transfers.len() > 1)
        {
            return Err("multiple compartment transfers require TX1 metadata".into());
        }
        raw
    };
    let [enabled, flat, boxed, sphere, r, compartment, cr] = Rows(geometry.lines()).fields()?;
    if index(enabled)? != usize::from(surface)
        || flat != "0"
        || if let Some(radius) = model.sphere_radius() {
            [boxed, sphere] != ["0", "1"] || !close(finite(r)?, radius)
        } else {
            [boxed, sphere] != ["1", "0"] || finite(r)? != 0.
        }
        || index(compartment)? != usize::from(model.compartment.is_some())
        || !close(
            finite(cr)?,
            model.compartment.as_ref().map_or(0., |c| c.radius),
        )
        || !model.serial_total_matches(index(parameter("numTotalSpecies")?)?)
        || index(parameter("numTotalSpecies")?)? != index(Rows(rules.0.clone()).fields::<6>()?[5])?
        || index(parameter("numComplexs")?)? != initial
        || parameter("clusterOverlapCheck")? != if model.cluster_overlap { "1" } else { "0" }
        || !close(
            finite(parameter("ifaceOverlapSepLimit")?)?,
            model.serial_assembly_separation(),
        )
        || !close(finite(parameter("scaleMaxDisplace")?)?, a.max_move)
    {
        return Err("inconsistent C++ assembly parameters".into());
    }
    if model.explicit_plane() || model.compartment.is_some() {
        let [id, capacity, states, free, proteins, area] =
            Rows(parameter("membrane")?.lines()).fields()?;
        if [id, capacity, states, free, proteins] != ["-1", "0", "0", "0", "0"]
            || !parameter("implicitLipidStates")?.is_empty()
            || !close(finite(area)?, model.size[0] * model.size[1])
        {
            return Err("unexpected implicit reservoir on explicit plane or compartment".into());
        }
    }
    if last.len() != model.templates.len() || last.iter().any(|&v| v as u64 > iteration) {
        return Err("invalid assembly transition times".into());
    }
    model.check_assembly_records(rules, &record)?;
    molecules.expect(&format!("{count} {count}"))?;
    let dummy = surface
        .then(|| carrier(&mut molecules, model))
        .transpose()?;
    let mut particles = vec![];
    let mut slots = vec![];
    let mut old = History::new();
    for (ty, t) in model
        .templates
        .iter()
        .enumerate()
        .skip(usize::from(surface))
    {
        let live = if (model.two_sources() && ty != 1) || (model.bulk_population() && ty != 0) {
            0
        } else if model.changing_assembly() {
            n
        } else {
            t.copies
        };
        for _ in 0..live {
            let (p, slot) = particle(
                &mut molecules,
                model,
                particles.len(),
                ty,
                n,
                iteration,
                &mut old,
            )?;
            particles.push(p);
            slots.push(slot);
        }
    }
    molecules.expect("0")?;
    molecules.finish()?;
    let complexes = Complexes::build(model, &particles, links(lists, &slots, model)?)?;
    let mut transitions = Transitions::new(model, n);
    for (entry, time) in transitions.0.iter_mut().zip(last) {
        if let Some(table) = entry {
            table.last = time as u64;
        } else if time != 0 {
            return Err("unexpected assembly transition time".into());
        }
    }
    let monomers = template(templates, model, &slots, &mut transitions)?;
    let mut sites = SiteState {
        added_at,
        order: slots.iter().map(|s| s.order.clone()).collect(),
        sizes: vec![0; model.event_bins()],
        transitions,
        ..Default::default()
    };
    // Each non-closing edge reduced the component count by one.
    let joins: usize = complexes.groups.iter().map(|g| g.len() - 1).sum();
    let loops = complexes.len() - joins;
    let anchors: usize = slots.iter().map(|s| s.anchors.len()).sum();
    if surface {
        sites.attached = slots.iter().map(|s| !s.anchors.is_empty()).collect();
        if model.multi_anchor() {
            sites.anchor_sites = slots.iter().map(|s| s.anchors.clone()).collect();
        }
        let [id, capacity, states, free, proteins, area] =
            Rows(parameter("membrane")?.lines()).fields()?;
        let counts = parameter("implicitLipidStates")?
            .split_whitespace()
            .map(index)
            .collect::<Result<Vec<_>>>()?;
        let expected = if model.lipid_network() {
            model.templates[0].sites[0].states.len()
        } else {
            1
        };
        if [id, free, proteins] != ["0", "0", "0"]
            || index(states)? != expected
            || counts.len() != expected
            || index(capacity)? != model.templates[0].copies
            || !close(
                finite(area)?,
                model
                    .sphere_radius()
                    .map_or(model.size[0] * model.size[1], |r| {
                        4. * std::f64::consts::PI * r * r
                    }),
            )
            || counts.iter().try_fold(anchors, |n, &m| n.checked_add(m))
                != Some(model.templates[0].copies)
        {
            return Err("inconsistent assembly surface capacity".into());
        }
        if model.lipid_network() {
            sites.free_lipids = counts;
            sites.lipid_products = slots.iter().map(|s| s.lipid_product).collect();
        }
    }
    let associations = pairs::counters(
        counters,
        iteration,
        if model.bulk_population() {
            i32::MAX as u64
        } else if surface {
            n as u64
        } else {
            (n / 2) as u64
        },
        joins as u64,
        [false; 3],
        pairs::Counters::Assembly(&mut sites, loops, model),
    )?;
    if !surface || model.surface_network() {
        // Bin one joins a monomer to a larger component. Subsequent
        // bins classify the smaller of the two components, by tens from 10.
        // Carrier captures can supply one monomer in the mixed
        // row or attach to a component already on the plane.
        let stride = model.event_stride();
        for (index, &count) in sites.sizes.iter().enumerate() {
            let bin = index % stride;
            let minimum = match (index / stride, bin) {
                (1, 0) => 1,
                (2, 0) if model.multi_anchor() => 1,
                (1 | 2, 1) | (_, 0) => 2,
                (_, 1) => 3,
                (_, 2..=9) => bin * 2,
                _ => (bin - 9) * 20,
            };
            if count > 0 && n < minimum && !model.bulk_population() {
                return Err("assembly event exceeds fixed population".into());
            }
        }
    }
    // Cumulative events include earlier rates and the single-type surface
    // that may have preceded the first assembly. A permanent final table
    // does not undo releases that already happened.
    let stages = std::iter::successors(Some(model), |m| m.before_add.as_deref());
    let allowed = |release: bool| {
        stages.clone().any(|stage| {
            stage
                .implicit
                .as_ref()
                .is_some_and(|s| s.serial_rates[usize::from(release)] > 0.)
                || stage.assembly.as_ref().is_some_and(|rules| {
                    rules
                        .products
                        .iter()
                        .any(|p| if release { p.off > 0. } else { p.can_bind() })
                })
        })
    };
    // An inputless cut can start *after* a rate change. For example,
    // park4 contains four real anchors and four prior associations with
    // every current on-rate zero. Require each such event to be accounted
    // for by a validated live bond at that cut. Never infer earlier rates.
    let saved_bonds = iteration > 0
        && associations.total == (joins + anchors) as u64
        && stages
            .clone()
            .any(|stage| stage.archive_step == Some(iteration));
    if associations.total > i32::MAX as u64
        || (associations.total != (joins + anchors) as u64 && !allowed(true))
        || (associations.total > 0 && !allowed(false) && !saved_bonds)
    {
        return Err("impossible cumulative assembly count".into());
    }
    let mut sim = Simulation {
        model,
        iteration,
        next_id: n as u64,
        particles,
        sites,
        associations,
        rng,
        removal_order: vec![],
        complexes,
        history: Default::default(),
        time_origin: None,
        bond_changes: vec![],
    };
    let observed = sim.serial_assembly_observables();
    observations.expect(&observed.len().to_string())?;
    let mut switches = model.initial_switches();
    for (label, count) in observed {
        let [saved, value] = observations.fields()?;
        if saved != label {
            return Err("mismatched assembly observable label".into());
        }
        if let Some(switch) = switches.get_mut(label) {
            // A shared name also includes currently live bonds.
            let total = value
                .parse::<i64>()
                .map_err(|_| "invalid assembly observable")?;
            *switch = i64::try_from(i128::from(total) - count)
                .map_err(|_| "invalid assembly observable")?;
        } else if index(value)? as i128 != count {
            return Err("mismatched assembly observable count".into());
        }
    }
    observations.finish()?;
    sim.sites.switches = switches;
    if let Some(c) =
        dummy.filter(|_| model.assembly_rod_sphere().is_some() || model.planar_rod_carrier())
    {
        c.validate_assembly(model, iteration == 0)?;
        sim.sites.carrier = Some(c);
    }
    groups(components, &mut sim, &slots, dummy.map(|p| p.center))?;
    if model.rod_assembly() && model.sphere_radius().is_none() && contact_source.is_none() {
        correct_planar_spans(&mut sim)?;
    }
    restore_history(&mut sim, old, &slots, contact_source)?;
    if let Some(tail) = metadata {
        restore_ids(&mut sim, tail)?;
    } else if model.rigid_batch_count() > 0 {
        return Err("rigid additions after turnover require RX1 ID ranges".into());
    }
    if iteration > 0 {
        sim.sites.monomers = monomers.into_iter().map(|i| sim.particles[i].id).collect();
    } else if !model.rules.body_sinks.is_empty()
        && !monomers
            .iter()
            .copied()
            .eq((0..n).filter(|&i| model.ordered_body_sink(sim.particles[i].kind)))
    {
        return Err("unexpected initial sampling order".into());
    }
    if !sim.sites.switches.is_empty() {
        sim.validate_restored_counts()?;
    }
    sim.validate_sites(a)?;
    Ok(sim)
}

// The original box writer can save hypot(sigma, old height difference)
// after leveling two independently attached rods (#183). Verify the raw
// group first. Only correct a level pair with a possible old capture height.
fn correct_planar_spans(sim: &mut Simulation<'_>) -> Result<()> {
    let model = sim.model;
    let rules = model.assembly.as_ref().unwrap();
    let plane = rules.reservoir.as_ref().unwrap();
    let lipid = model.templates[0].sites[0].offset[2];
    for (a, b) in sim.links().collect::<Vec<_>>() {
        let [i, j] = [a, b].map(|e| sim.slot(e.particle));
        if !sim.sites.attached[i] || !sim.sites.attached[j] {
            continue;
        }
        let product = rules.lookup(sim, [a, b]).ok_or("unknown rod link")?;
        let radius = product.radius;
        let [x, y] = [a, b].map(|e| sim.position(e));
        let span = distance(x, y);
        if span <= radius * (1. + 1e-7) {
            continue;
        }
        let gap = ((span - radius) * (span + radius)).sqrt();
        let possible = |index: usize| {
            let p = &sim.particles[index];
            let z = p.center[2] + p.offsets[plane.site(p.kind)][2] + model.size[2] / 2.;
            let shift = plane.shift(sim, &[index]);
            sim.valid_anchor(index)
                && [z - gap, z + gap]
                    .into_iter()
                    .any(|h| crate::reservoir::valid_height(h, shift, lipid))
        };
        if (x[2] - y[2]).abs() > 1e-7 || gap > 0.010002 || !(possible(i) || possible(j)) {
            return Err("invalid planar rod bond length".into());
        }
        // Restore sigma without displacing the measured mass center.
        let [mi, mj] = [i, j].map(|s| model.templates[sim.particles[s].kind].mass);
        for k in 0..3 {
            let delta = (y[k] - x[k]) * ((span - radius) / span) / (mi + mj);
            sim.particles[i].center[k] += mj * delta;
            sim.particles[j].center[k] -= mi * delta;
        }
    }
    Ok(())
}

// Both RX1 and unambiguous legacy point imports start with slot-based
// endpoints. Rebuild bonds and both encounter tables after assigning IDs.
pub(super) fn remap_endpoints(sim: &mut Simulation<'_>) -> Result<()> {
    // A serial deletion can move the last survivor into a lower slot.
    // Restore the stable ID order before rebuilding the graph, retaining
    // the writer's slot-to-ID map for the saved bonds and histories.
    let mut order = Vec::new();
    if sim.model.rules.pair.is_some() && !sim.particles.is_sorted_by_key(|p| p.id) {
        let n = sim.population();
        let mut sorted = (0..n).collect::<Vec<_>>();
        sorted.sort_unstable_by_key(|&i| sim.particles[i].id);
        order.resize(n, 0);
        for (slot, &serial) in sorted.iter().enumerate() {
            order[serial] = slot;
        }
        for table in sim.sites.transitions.0.iter_mut().flatten() {
            table.clocks = sorted.iter().map(|&i| table.clocks[i]).collect();
        }
        sim.particles.sort_unstable_by_key(|p| p.id);
    }
    if sim.particles.windows(2).any(|p| p[0].id == p[1].id) {
        return Err("duplicate restored particle ID".into());
    }
    let id = |i: ParticleId| {
        let rank = i.0 as usize;
        sim.particles[order.get(rank).copied().unwrap_or(rank)].id
    };
    let remap = |e: Endpoint| Endpoint {
        particle: id(e.particle),
        site: e.site,
    };
    sim.complexes = Complexes::build(
        sim.model,
        &sim.particles,
        sim.complexes
            .dynamic_bonds
            .iter()
            .map(|&(a, b)| (remap(a), remap(b))),
    )?;
    sim.sites.history = std::mem::take(&mut sim.sites.history)
        .into_iter()
        .map(|(k, v)| (k.map(remap), v))
        .collect();
    sim.history = std::mem::take(&mut sim.history)
        .into_iter()
        .map(|((a, b), v)| {
            let (a, b) = (id(a), id(b));
            ((a.min(b), a.max(b)), v)
        })
        .collect();
    if sim.model.serial_point_deletions() {
        sim.sites.point_slots.restore(order)?;
    }
    Ok(())
}

pub(super) fn restore_ids(sim: &mut Simulation<'_>, tail: &str) -> Result<()> {
    let bad = "invalid RX1 live ID or release metadata";
    let (hash, body) = tail.split_once(' ').ok_or(bad)?;
    if hash.parse::<u64>().ok() != Some(crate::checksum(body.as_bytes())) {
        return Err(bad.into());
    }
    let batches = sim.model.rigid_batch_count();
    let body = if let Some((ids, starts)) = body.split_once(" RA1 ") {
        let issued = starts
            .split_whitespace()
            .map(str::parse::<u64>)
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|_| bad)?;
        if batches == 0 || issued.len() != batches {
            return Err("unexpected RX1 rigid addition ranges".into());
        }
        sim.sites.batch_starts = issued;
        ids
    } else if batches != 0 {
        return Err("missing RX1 rigid addition ranges".into());
    } else {
        body
    };
    let (body, order) = if let Some((ids, order)) = body.split_once(" RO1 ") {
        if !sim.model.independent_serial_ids() {
            return Err(bad.into());
        }
        (ids, Some(order))
    } else {
        (body, None)
    };
    let mut fields = body.split_whitespace();
    let mut next = || fields.next().and_then(|s| s.parse::<u64>().ok()).ok_or(bad);
    if next()? != sim.iteration {
        return Err(bad.into());
    }
    sim.next_id = next()?;
    let initial = sim
        .model
        .templates
        .iter()
        .map(|t| t.copies as u64)
        .sum::<u64>();
    let pop = sim.model.rules.pair.as_ref().map(|r| &r.population);
    let independent = sim.model.independent_serial_ids();
    if next()? != sim.population() as u64
        || (sim.next_id < initial && (!independent || sim.iteration == 0))
        || (sim.next_id > sim.population() as u64
            && (sim.iteration == 0
                || (sim.model.rules.removal.is_empty() && pop.is_none_or(|p| p.deaths.is_empty()))))
        || (sim.next_id > initial
            && (sim.iteration == 0
                || (sim.model.rules.sources.is_empty()
                    && !sim.model.rules.parents.active()
                    && pop.is_none_or(|p| !p.has_births()))))
    {
        return Err(bad.into());
    }
    if independent {
        // Swap-removal preserves survivor identities in arbitrary slot order.
        // A legacy import may have started a new ID sequence at a lower count.
        let mut seen = std::collections::BTreeSet::new();
        for p in &mut sim.particles {
            let id = next()?;
            if id >= sim.next_id || !seen.insert(id) {
                return Err(bad.into());
            }
            p.id = ParticleId(id);
        }
        if next()? != 0 || fields.next().is_some() {
            return Err(bad.into());
        }
        if let Some(order) = order {
            sim.restore_removal_order(Rows(order.lines()).indices()?)?;
        }
        return Ok(());
    }
    let mut last = None;
    for p in &mut sim.particles {
        let id = next()?;
        if id >= sim.next_id
            || (!sim.model.serial_point_deletions() && last.is_some_and(|prev| prev >= id))
        {
            return Err(bad.into());
        }
        last = Some(id);
        p.id = ParticleId(id);
    }
    remap_endpoints(sim)?;
    let count = next()?;
    if (pop.is_some() && count > 0) || count > sim.population() as u64 / 2 {
        return Err(bad.into());
    }
    for _ in 0..count {
        let (a, x, b, y) = (next()?, next()?, next()?, next()?);
        let has_site = |id, site| {
            crate::turnover::point_slot(&sim.particles, ParticleId(id))
                .is_some_and(|i| site < sim.particles[i].states.len() as u64)
        };
        if !has_site(a, x)
            || !has_site(b, y)
            || sim
                .sites
                .released
                .insert([ParticleId(a), ParticleId(b)], [x as usize, y as usize])
                .is_some()
        {
            return Err(bad.into());
        }
    }
    if fields.next().is_some() {
        return Err(bad.into());
    }
    Ok(())
}
