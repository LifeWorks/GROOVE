//! Serial 8159fc9 checkpoints for point pairs in a box, on a plane or in a sphere.
use super::{finite, index, Model, Particle, Result, Rng, Rows, Simulation};
use crate::{
    binding::History,
    complex::Complexes,
    events::Associations,
    input::nonnegative,
    reaction::{Coupling, PairRules},
    transitions::Transitions,
    Endpoint, ParticleId,
};
use std::collections::{BTreeMap, BTreeSet};

impl Model {
    pub(crate) fn serial_lipids(&self) -> usize {
        self.templates
            .iter()
            .filter(|t| t.planar)
            .map(|t| t.copies)
            .sum()
    }
    pub(crate) fn supports_serial_pairs(&self) -> bool {
        self.rules.pair.as_ref().is_some_and(|rules| {
            rules.entries.iter().all(|r| {
                r.coupling.as_ref().is_none_or(|c| {
                    (matches!(c.action, crate::reaction::ReleaseAction::Change(_))
                        || rules
                            .population
                            .serial
                            .iter()
                            .any(|r| r.line == c.line && r.child.is_none()))
                        && !c.label.is_empty()
                        && !c.label.contains('#')
                        && !c.label.contains(char::is_whitespace)
                })
            }) && self.templates.iter().all(|t| {
                !t.implicit
                    && t.sites[0]
                        .states
                        .iter()
                        .all(|v| v.len() == 1 && v.is_ascii())
            })
        })
    }
}

pub(super) fn check_partners(rows: &mut Rows<'_>, rules: &PairRules, kind: usize) -> Result<()> {
    let partners = rows.indices()?;
    let mut expected = BTreeSet::new();
    for rule in &rules.entries {
        let [a, b] = rule.reactants.map(|p| p.kind);
        if a == kind {
            expected.insert(b);
        }
        if b == kind {
            expected.insert(a);
        }
    }
    if partners.len() != expected.len() || partners.into_iter().collect::<BTreeSet<_>>() != expected
    {
        return Err("C++ pair partner mismatch".into());
    }
    Ok(())
}

// A reverse switch is a runtime channel, not a second forward
// declaration. Both pair and unimolecular records share the forward IDs.
#[derive(Clone, Copy)]
pub(crate) enum PointForward<'a> {
    Pair(usize),
    Change(&'a Coupling),
}

impl PairRules {
    pub(crate) fn serial_forwards(&self) -> Vec<PointForward<'_>> {
        let mut entries: Vec<_> = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, r)| !r.reverse_switch)
            .map(|(i, _)| PointForward::Pair(i))
            .collect();
        if !self.free_changes.is_empty() {
            entries.extend(self.serial_changes().into_iter().map(PointForward::Change));
            entries.sort_by_key(|r| match r {
                PointForward::Pair(i) => self.entries[*i].line,
                PointForward::Change(c) => c.line,
            });
        }
        entries
    }

    // Forward IDs count every declaration. Only a reversible product
    // contributes to the separate reverse table and the release pool.
    pub(crate) fn reverse_count_before(&self, product: usize) -> usize {
        self.entries[..product]
            .iter()
            .filter(|p| p.reversible)
            .count()
    }

    pub(crate) fn serial_binding_absolute(&self, product: usize, forward: usize) -> usize {
        let line = self.entries[product].line;
        self.reverse_count_before(product)
            + forward
            + self
                .population
                .serial
                .partition_point(|row| row.line < line)
    }

    pub(super) fn serial_edit_absolute(&self, edit: usize) -> usize {
        let line = self.population.serial[edit].line;
        // The reverse of a conversion is a second active channel in
        // Rust, but only one back record in the serial declaration.
        edit + self
            .entries
            .iter()
            .filter(|p| !p.reverse_switch && p.line < line)
            .map(|p| 1 + usize::from(p.reversible))
            .sum::<usize>()
            + self.serial_changes().partition_point(|c| c.line < line)
    }
}

fn reactions(mut rows: Rows<'_>, model: &Model, rules: &PairRules) -> Result<()> {
    let n = rules.entries.len();
    let backs = rules.reverse_count_before(n);
    let forwards = rules.serial_forwards();
    let types = model.serial_species_count();
    let edits = rules.population.serial.len();
    let offsets = model.serial_state_offsets();
    if rows
        .fields::<6>()?
        .map(index)
        .into_iter()
        .collect::<Result<Vec<_>>>()?
        != [
            backs + forwards.len() + edits,
            forwards.len(),
            backs,
            edits,
            0,
            types + n,
        ]
    {
        return Err("C++ pair reaction count mismatch".into());
    }
    for back in [false, true] {
        for (rel, &record) in forwards.iter().enumerate() {
            let i = match record {
                PointForward::Pair(i) => i,
                PointForward::Change(c) => {
                    if !back {
                        read_state_change(&mut rows, model, &offsets, rules, c)?;
                    }
                    continue;
                }
            };
            let rule = &rules.entries[i];
            if back && !rule.reversible {
                continue;
            }
            let reverse_id = rules.reverse_count_before(i);
            let absolute = rules.serial_binding_absolute(i, rel);
            let product = types + i;
            let kinds = rule
                .reactants
                .map(|p| offsets[p.kind] + p.state.unwrap_or(0));
            let symmetric = if kinds[0] == kinds[1] { "1" } else { "0" };
            if back {
                rows.expect(&format!("{} {reverse_id}", absolute + 1))?;
            } else {
                let [abs, saved_rel, name] = rows.fields()?;
                if rule.label.as_ref().is_some_and(|l| l != name) {
                    return Err("C++ pair reaction label mismatch".into());
                }
                if index(abs)? != absolute || index(saved_rel)? != rel {
                    return Err("C++ pair rule order mismatch".into());
                }
            }
            if rows.fields()? != ["1", symmetric, "0", "0"] {
                return Err("unsupported C++ pair reaction flags".into());
            }
            if back {
                if let Some(name) = &rule.observable {
                    rows.expect(&format!("1 {name}"))?;
                } else {
                    rows.expect("0")?;
                }
                rows.expect(&rel.to_string())?;
            } else {
                let (observed, label) = if let Some(name) = &rule.observable {
                    let [flag, saved, product] = rows.fields()?;
                    (flag == "1" && saved == name, product)
                } else {
                    let [flag, product] = rows.fields()?;
                    (flag == "0", product)
                };
                let [reversible, reverse, coupled, _, _] = rows.fields()?;
                if !observed
                    || label != rule.product
                    || if rule.reversible {
                        reversible != "1" || index(reverse)? != reverse_id
                    } else {
                        reversible != "0" || reverse != "-1"
                    }
                    || coupled != "0"
                {
                    return Err("C++ pair product mismatch".into());
                }
                let length = nonnegative(rows.row()?)?;
                if rule.dimer_class(&model.templates) == 2
                    && (length - rule.surface_length).abs() > 1e-12 * rule.surface_length
                {
                    return Err("C++ surface conversion length mismatch".into());
                }
                let area = nonnegative(rows.row()?)?;
                if matches!(rule.kernel, crate::pair::Kernel::Fiber(_))
                    && (area - rule.capture_area).abs() > 1e-12 * rule.capture_area
                {
                    return Err("C++ fiber capture area mismatch".into());
                }
                let [radius, angles @ ..] = rows.fields::<6>()?;
                if finite(radius)? != rule.kernel.radius()
                    || angles.iter().any(|a| !a.eq_ignore_ascii_case("nan"))
                {
                    return Err("C++ pair geometry mismatch".into());
                }
                rows.vector()?;
                rows.vector()?;
                rows.expect("0")?;
            }
            if let Some(c) = &rule.coupling {
                let [active, abs, rel, kind, label, chance] = rows.fields()?;
                let (k, relative, class) = rules.serial_coupling(c)?;
                if active != "1"
                    || index(abs)? != k
                    || index(rel)? != relative
                    || index(kind)? != class
                    || label != c.label
                    || (finite(chance)? - c.chance).abs() > 1e-12 * c.chance
                {
                    return Err("C++ coupled transition mismatch".into());
                }
            } else {
                rows.expect("0")?;
            }
            for bound in [back, !back] {
                if bound {
                    if rows.indices()? != [product] {
                        return Err("C++ product index mismatch".into());
                    }
                } else if rows.indices()? != kinds {
                    return Err("C++ reactant index mismatch".into());
                }
            }
            for bound in [back, !back] {
                rows.expect("2")?;
                for (p, id) in rule.reactants.iter().zip(kinds) {
                    let k = p.kind;
                    let label = model.templates[k].sites[0]
                        .states
                        .get(p.state.unwrap_or(0))
                        .map_or("\0", String::as_str);
                    let kind = index(rows.row()?)?;
                    let [name, abs, rel] = rows.fields()?;
                    if kind != k
                        || name != model.templates[k].sites[0].name
                        || index(abs)? != if bound { product } else { id }
                        || rel != "0"
                    {
                        return Err("C++ reaction site mismatch".into());
                    }
                    rows.expect(&format!("{label} {}", usize::from(bound)))?;
                }
            }
            rows.expect("1")?;
            let rate = nonnegative(rows.row()?)?;
            let expected = rule.serial_rates[usize::from(back)];
            if (rate - expected).abs() > expected * 1e-12 {
                return Err("C++ pair rate mismatch".into());
            }
            rows.expect("2")?;
            rows.expect("0")?;
            rows.expect("0")?;
        }
    }
    super::binary::check(rows, &model.pair_edits(rules))
}

fn read_state_change(
    rows: &mut Rows<'_>,
    model: &Model,
    offsets: &[usize],
    rules: &PairRules,
    c: &Coupling,
) -> Result<()> {
    let crate::reaction::ReleaseAction::Change(to) = c.action else {
        return Err("unexpected coupled removal".into());
    };
    let (abs, rel, _) = rules.serial_coupling(c)?;
    read_transition(
        rows,
        model,
        (abs, rel, &c.label),
        offsets[c.source.kind],
        c.source,
        to,
        c.free_rate,
    )
}

pub(super) fn read_transition(
    rows: &mut Rows<'_>,
    model: &Model,
    (abs, rel, label): (usize, usize, &str),
    base: usize,
    source: crate::reaction::Pattern,
    to: usize,
    rate: f64,
) -> Result<()> {
    let kind = source.kind;
    let t = &model.templates[kind];
    let site = &t.sites[source.site];
    let rates = model.serial_switch_rates(rel, base, rate);
    let base = t.serial_site_base(base, source.site);
    let from = source.state.ok_or("missing transition state")?;
    rows.expect(&format!("{abs} {rel} {label}"))?;
    rows.expect("0 0 0 1")?;
    if let Some(name) = model.serial_change_observable(rel) {
        if rows.fields()? != ["1", name, "oneStates"] {
            return Err("C++ state action label mismatch".into());
        }
    } else if rows.fields()? != ["0", "oneStates"] {
        return Err("C++ state action mismatch".into());
    }
    let [rev, reverse, bind, _, _] = rows.fields()?;
    if [rev, reverse, bind] != ["0", "-1", "0"] {
        return Err("C++ state transition flags".into());
    }
    if finite(rows.row()?)? != -1. || finite(rows.row()?)? != -1. {
        return Err("C++ state change geometry".into());
    }
    let [radius, angles @ ..] = rows.fields::<6>()?;
    if finite(radius)? != 1. || !angles.iter().all(|a| a.eq_ignore_ascii_case("nan")) {
        return Err("C++ state change angles".into());
    }
    rows.vector()?;
    rows.vector()?;
    rows.expect("0")?;
    rows.expect("0")?;
    for state in [from, to] {
        rows.expect(&format!("1 {}", base + state))?;
    }
    for state in [from, to] {
        rows.expect("1")?;
        rows.expect(&kind.to_string())?;
        rows.expect(&format!("{} {} {}", site.name, base + state, source.site))?;
        rows.expect(&format!("{} 0", site.states[state]))?;
    }
    rows.expect(&rates.len().to_string())?;
    for (value, mut conditions) in rates {
        if (nonnegative(rows.row()?)? - value).abs() > 1e-12 * value {
            return Err("C++ state change rate mismatch".into());
        }
        rows.expect("1")?;
        rows.expect(&conditions.len().to_string())?;
        while !conditions.is_empty() {
            let line = rows.row()?;
            let matched = conditions
                .iter()
                .position(|s| s == line)
                .ok_or("C++ transition condition mismatch")?;
            conditions.swap_remove(matched);
        }
    }
    Ok(())
}

struct Slot {
    group: usize,
    // Partner slot and compiled channel, after resolving the reverse ID.
    bond: Option<(usize, usize)>,
}

#[derive(Default)]
struct Points {
    particles: Vec<Particle>,
    slots: Vec<Slot>,
    // Previous separation, weight, and survival probability.
    previous: BTreeMap<(usize, usize), [f64; 3]>,
}

fn fits_contact(rule: &crate::reaction::PairRule, [distance, weight, survival]: [f64; 3]) -> bool {
    let planar = matches!(rule.kernel, crate::pair::Kernel::Surface(_));
    rule.kernel
        .weighted(distance, weight)
        .is_ok_and(|event| compatible_survival(planar, event.probability(), survival))
}

impl Points {
    fn encounters(&mut self, rows: &mut Rows<'_>, i: usize, count: usize) -> Result<()> {
        let partners = rows.indices()?;
        let own = rows.indices()?;
        let other = rows.indices()?;
        let weights = rows.list()?;
        let survival = rows.list()?;
        let distances = rows.list()?;
        let n = partners.len();
        if [
            own.len(),
            other.len(),
            weights.len(),
            survival.len(),
            distances.len(),
        ] != [n; 5]
            || own.iter().chain(&other).any(|&x| x != 0)
        {
            return Err("inconsistent C++ encounter arrays".into());
        }
        for (k, j) in partners.into_iter().enumerate() {
            let record = [
                finite(distances[k])?,
                finite(weights[k])?,
                finite(survival[k])?,
            ];
            if i == j || j > count || self.previous.insert((i.min(j), i.max(j)), record).is_some() {
                return Err("invalid C++ encounter partner".into());
            }
        }
        Ok(())
    }

    // The first serial checkpoint after a deletion may give the old
    // tail index in an encounter, even though the particles and bonds
    // already use the compacted order (#261). Reconstruct that single
    // move only when the original ordering and survivor IDs are known.
    fn restore_encounter_tail(&mut self, model: &Model, first_stock_step: bool) -> Result<()> {
        let n = self.particles.len();
        if self.previous.keys().all(|&(_, j)| j < n) {
            return Ok(());
        }
        let bad = "invalid C++ encounter partner";
        if !first_stock_step
            || !model.serial_point_deletions()
            || model.before_add.is_some()
            || model.templates.iter().any(|t| t.copies > 1)
        {
            return Err(bad.into());
        }
        let mut initial: Vec<_> = model
            .templates
            .iter()
            .enumerate()
            .filter_map(|(kind, t)| (t.copies == 1).then_some(kind))
            .collect();
        if initial.len() != n + 1 {
            return Err(bad.into());
        }
        let gap = self
            .particles
            .iter()
            .zip(&initial)
            .position(|(p, &kind)| p.kind != kind)
            .ok_or(bad)?;
        let removed = initial.swap_remove(gap);
        let rules = model.rules.pair.as_ref().ok_or(bad)?;
        if !rules
            .population
            .deaths
            .iter()
            .any(|(p, _)| p.kind == removed)
            || !self.particles.iter().map(|p| p.kind).eq(initial)
        {
            return Err(bad.into());
        }
        for ((i, peer), record) in std::mem::take(&mut self.previous) {
            let j = if peer == n { gap } else { peer };
            if i == j || self.previous.insert((i.min(j), i.max(j)), record).is_some() {
                return Err(bad.into());
            }
        }
        Ok(())
    }

    fn read(
        mut rows: Rows<'_>,
        model: &Model,
        counts: &[usize],
        stock_step: Option<u64>,
    ) -> Result<Self> {
        let [slots, active] = rows.fields()?;
        let count = index(slots)?;
        if active != slots {
            return Err("empty C++ pair slots".into());
        }
        let mut points = Self::default();
        let offsets = model.serial_state_offsets();
        let species = model.serial_species_count();
        let rules = model.rules.pair.as_ref().expect("point model");
        let bindings: Vec<_> = rules.serial_bindings().collect();
        let original = model.templates.iter().map(|t| t.copies).sum::<usize>();
        let mut actual = vec![0; counts.len()];
        for i in 0..count {
            let [id, empty, group, kind, _] = rows.fields()?;
            let group = index(group)?;
            let kind = index(kind)?;
            let t = model.templates.get(kind).ok_or("invalid C++ point type")?;
            let [mass, flags @ ..] = rows.fields::<6>()?;
            if index(id)? != i
                || empty != "0"
                || flags[0] != if t.planar { "1" } else { "0" }
                || flags[1..] != ["0", "0", if t.fiber { "1" } else { "0" }, "0"]
                || finite(mass)? != t.mass
            {
                return Err("invalid C++ point record".into());
            }
            let center = rows.vector()?;
            let free = rows.indices()?;
            let bound = rows.indices()?;
            let partners = rows.indices()?;
            rows.expect("1")?;
            let [abs, rel, ty, state, label, linked] = rows.fields()?;
            let state = index(state)?;
            let labels = &t.sites[0].states;
            let position = rows.vector()?;
            let offset = t.sites[0].offset;
            // Original text stores both absolute coordinates. Repeated
            // translations can round the two x values independently.
            let agrees = (0..3).all(|axis| {
                let expected = center[axis] + offset[axis];
                position[axis] == expected
                    || (offset[axis] != 0.
                        && (position[axis] - expected).abs()
                            <= 32. * f64::EPSILON * expected.abs().max(center[axis].abs()).max(1.))
            });
            if rel != "0"
                || index(ty)? != kind
                || state >= labels.len().max(1)
                || label != labels.get(state).map_or("\0", String::as_str)
                || !agrees
            {
                return Err("invalid C++ point site".into());
            }
            let bond = match (
                linked,
                free.as_slice(),
                bound.as_slice(),
                partners.as_slice(),
            ) {
                ("0", [0], [], []) => {
                    let saved = index(abs)?;
                    // #105 leaves the template's default species index
                    // on a newly created site. Only accept an untagged
                    // append with an explicit matching product and both
                    // the correct state number and label (checked above).
                    if saved != offsets[kind] + state
                        && !(stock_step.is_some_and(|t| t > 0)
                            && saved == offsets[kind]
                            && i >= original
                            && model.before_add.is_none()
                            && rules.population.deaths.is_empty()
                            && rules.population.serial.iter().any(|row| {
                                row.child
                                    .is_some_and(|p| p.kind == kind && p.state == Some(state))
                            }))
                    {
                        return Err("invalid C++ site occupancy".into());
                    }
                    None
                }
                ("1", [], [0], &[j]) => {
                    let [partner, site, reverse] = rows.fields()?;
                    let (rule, expected) = index(abs)?
                        .checked_sub(species)
                        .and_then(|p| bindings.get(p))
                        .copied()
                        .ok_or("invalid C++ bond product")?;
                    if j >= count
                        || j == i
                        || index(partner)? != j
                        || site != "0"
                        || match expected {
                            Some(id) => index(reverse)? != id,
                            None => reverse != "-1",
                        }
                    {
                        return Err("invalid C++ bond partner or rule".into());
                    }
                    Some((j, rule))
                }
                _ => return Err("invalid C++ site occupancy".into()),
            };
            let particle = Particle {
                id: ParticleId(i as u64),
                kind,
                center,
                offsets: vec![offset],
                states: vec![state],
            };
            if model
                .sphere_radius()
                .is_some_and(|r| !crate::sphere::inside(&particle, r))
            {
                return Err("C++ pair point outside sphere".into());
            }
            if !particle.inside(model.size) {
                return Err("C++ point outside box".into());
            }
            points.particles.push(particle);
            points.slots.push(Slot { group, bond });
            actual[kind] += 1;
            points.encounters(&mut rows, i, count)?;
        }
        rows.expect("0")?;
        rows.finish()?;
        if actual != counts {
            return Err("C++ point count mismatch".into());
        }
        points.restore_encounter_tail(model, stock_step == Some(1))?;
        Ok(points)
    }

    fn groups(
        &self,
        mut rows: Rows<'_>,
        model: &Model,
        iteration: u64,
        transitions: &mut Transitions,
    ) -> Result<()> {
        let types = model.templates.len();
        for table in transitions.0.iter_mut().flatten() {
            table.clocks.resize(self.particles.len(), 0);
        }
        let [slots, active] = rows.fields()?;
        if slots != active {
            return Err("empty C++ complex slots".into());
        }
        let mut seen = vec![false; self.slots.len()];
        for g in 0..index(slots)? {
            let [id, empty, radius, mass] = rows.fields()?;
            if index(id)? != g
                || empty != "0"
                || nonnegative(radius)? == 0.
                || nonnegative(mass)? == 0.
            {
                return Err("invalid C++ complex".into());
            }
            let [first, second, surface] = rows.fields()?;
            let fiber = rows.row()?;
            let center = rows.vector()?;
            let d = rows.vector()?;
            let dr = rows.vector()?;
            let members = rows.indices()?;
            if !(1..=2).contains(&members.len()) {
                return Err("invalid C++ complex size".into());
            }
            let mut actual = vec![0; types];
            for &i in &members {
                let slot = self.slots.get(i).ok_or("invalid C++ complex member")?;
                if seen[i]
                    || slot.group != g
                    || slot.bond.map(|(j, _)| j) != members.iter().copied().find(|&j| j != i)
                {
                    return Err("C++ complex membership mismatch".into());
                }
                actual[self.particles[i].kind] += 1;
                seen[i] = true;
            }
            let planar = members
                .iter()
                .any(|&i| model.templates[self.particles[i].kind].planar);
            if [first, second] != ["0", "0"] || surface != if planar { "1" } else { "0" } {
                return Err("C++ complex surface flag mismatch".into());
            }
            let on_fiber = members
                .iter()
                .any(|&i| model.templates[self.particles[i].kind].fiber);
            if fiber != if on_fiber { "1" } else { "0" } {
                return Err("C++ complex fiber flag mismatch".into());
            }
            if planar || on_fiber {
                let body = crate::rigid::component(model, &self.particles, &members)?;
                let close = |a: [f64; 3], b: [f64; 3]| {
                    a.iter()
                        .zip(b)
                        .all(|(&x, y)| (x - y).abs() <= 1e-10 * y.abs().max(1.))
                };
                if !close(center, body.center) || !close(d, body.d) || !close(dr, body.dr) {
                    return Err("C++ constrained pair center or mobility mismatch".into());
                }
            }
            if rows.indices()? != actual {
                return Err("C++ complex composition mismatch".into());
            }
            let times = rows.indices()?;
            if times.len() != types || times.iter().any(|&step| step as u64 > iteration) {
                return Err("invalid C++ point component clock".into());
            }
            // A birth or a split can start a clock even for a type
            // absent from the component. Keep it for a later join.
            for (kind, (entry, time)) in transitions.0.iter_mut().zip(times).enumerate() {
                if let Some(table) = entry {
                    if actual[kind] > table.matrix.len() {
                        return Err("point component exceeds transition matrix".into());
                    }
                    for &i in &members {
                        table.clocks[i] = time as u64;
                    }
                }
            }
        }
        rows.expect("0")?;
        rows.finish()?;
        if seen.contains(&false) {
            return Err("missing C++ complex member".into());
        }
        Ok(())
    }

    fn bonds(
        &self,
        mut rows: Rows<'_>,
        model: &Model,
        rules: &PairRules,
        order: Option<&[usize]>,
    ) -> Result<Complexes> {
        let types = model.serial_species_count();
        let bindings: Vec<_> = rules.serial_bindings().collect();
        let n = types + bindings.len();
        if index(rows.row()?)? != n {
            return Err("C++ bond list count mismatch".into());
        }
        let mut edges = Vec::new();
        let mut pools = Vec::new();
        // C++ stores an irreversible bond on its two endpoints only.
        // Group the first reactants once, then validate reciprocity and
        // eligibility in the same pass used by the reversible pools.
        let mut permanent = vec![Vec::new(); rules.entries.len()];
        for (i, slot) in self.slots.iter().enumerate() {
            if let Some((j, channel)) = slot.bond {
                let rule = &rules.entries[channel];
                if !rule.reversible
                    && self.particles[i].matches(rule.reactants[0])
                    && (i < j || !self.particles[j].matches(rule.reactants[0]))
                {
                    permanent[channel].push(i);
                }
            }
        }
        let mut seen = vec![false; self.slots.len()];
        for species in 0..n {
            let size = index(rows.row()?)?;
            let members = rows
                .row()?
                .split_whitespace()
                .map(index)
                .collect::<Result<Vec<_>>>()?;
            if members.len() != size || (species < types && size != 0) {
                return Err("invalid C++ bond list size".into());
            }
            let members = if species >= types && bindings[species - types].1.is_none() {
                if size != 0 {
                    return Err("irreversible C++ product has a release pool".into());
                }
                std::mem::take(&mut permanent[bindings[species - types].0])
            } else {
                members
            };
            if species >= types && order.is_some() {
                pools.push(edges.len()..edges.len() + members.len());
            }
            for i in members {
                let (j, rule) = self
                    .slots
                    .get(i)
                    .and_then(|s| s.bond)
                    .ok_or("invalid C++ bond list entry")?;
                let (a, b) = (&self.particles[i], &self.particles[j]);
                if rule != bindings[species - types].0
                    || seen[i]
                    || seen[j]
                    || self.slots[j].bond != Some((i, rule))
                    || rules.index(a, b) != Some(rule)
                    || !a.matches(rules.entries[rule].reactants[0])
                {
                    return Err("inconsistent C++ bond list".into());
                }
                seen[i] = true;
                seen[j] = true;
                edges.push((Endpoint::new(i as u64, 0), Endpoint::new(j as u64, 0)));
            }
        }
        rows.finish()?;
        if self
            .slots
            .iter()
            .zip(seen)
            .any(|(s, found)| s.bond.is_some() != found)
        {
            return Err("incomplete C++ bond list".into());
        }
        if let Some(order) = order {
            if order.len() != edges.len() {
                return Err("PB1 length differs from occupied pools".into());
            }
            // The pools retain the serial sampler's within-product order.
            // Consume the next edge of each product in the saved sequence.
            edges = order
                .iter()
                .map(|&id| {
                    let index = pools
                        .get_mut(id)
                        .and_then(Iterator::next)
                        .ok_or("PB1 product absent from bond pools")?;
                    Ok(edges[index])
                })
                .collect::<Result<Vec<_>>>()?;
        }
        Complexes::build(model, &self.particles, edges)
    }

    // The original writer records encounters before resolving conversions.
    // Only infer the input state if the saved survival identifies a change
    // into the current state, distinct from any current-state encounter.
    fn converted_sites(&self, rules: &PairRules) -> BTreeMap<usize, Option<(usize, usize)>> {
        let mut changed = BTreeMap::new();
        for (&(i, j), &values) in &self.previous {
            if self.slots[i].bond.is_some() || self.slots[j].bond.is_some() {
                continue;
            }
            let (a, b) = (&self.particles[i], &self.particles[j]);
            if rules.lookup(a, b).is_some_and(|r| fits_contact(r, values)) {
                continue;
            }
            for r in &rules.entries {
                let Some(to) = r.state_product else { continue };
                let (site, catalyst) = if a.matches(to) {
                    (i, j)
                } else if b.matches(to) {
                    (j, i)
                } else {
                    continue;
                };
                let [first, second] = r.reactants;
                let (from, other) = if first.kind == to.kind {
                    (first, second)
                } else {
                    (second, first)
                };
                if !self.particles[catalyst].matches(other) || !fits_contact(r, values) {
                    continue;
                }
                if let Some(state) = from.state {
                    changed
                        .entry(site)
                        .and_modify(|e| *e = None)
                        .or_insert(Some((catalyst, state)));
                }
            }
        }
        changed
    }

    // An encounter with a third point can be retired only if both
    // the conversion and the old binding rule are independently supported.
    fn inactive_binding(
        &self,
        rules: &PairRules,
        converted: &BTreeMap<usize, Option<(usize, usize)>>,
        pair: (usize, usize),
        values: [f64; 3],
    ) -> bool {
        let (i, j) = pair;
        if rules
            .index(&self.particles[i], &self.particles[j])
            .is_some()
        {
            return false;
        }
        let (site, partner) = match (converted.contains_key(&i), converted.contains_key(&j)) {
            (true, false) => (i, j),
            (false, true) => (j, i),
            _ => return false,
        };
        let Some((witness, state)) = converted[&site] else {
            return false;
        };
        if witness == partner {
            return false;
        }
        let p = &self.particles[partner];
        rules
            .state_index((self.particles[site].kind, state), (p.kind, p.states[0]))
            .is_some_and(|k| {
                let old = &rules.entries[k];
                old.state_product.is_none() && fits_contact(old, values)
            })
    }

    fn history(&self, rules: &PairRules, sources: Option<&[usize]>) -> Result<History> {
        if sources.is_some_and(|s| s.len() != self.previous.len()) {
            return Err("PC1 contact list mismatch".into());
        }
        let converted =
            if sources.is_none() && rules.contact_switches() && rules.serial_products() > 0 {
                self.converted_sites(rules)
            } else {
                BTreeMap::new()
            };
        let mut history = History::new();
        for (k, (&(i, j), &[distance, weight, survival])) in self.previous.iter().enumerate() {
            let (a, b) = (&self.particles[i], &self.particles[j]);
            if rules.contact_switches() {
                if !converted.is_empty()
                    && self.inactive_binding(
                        rules,
                        &converted,
                        (i, j),
                        [distance, weight, survival],
                    )
                {
                    continue;
                }
                if let Some(event) = rules.contact_history(
                    a,
                    b,
                    [distance, weight, survival],
                    sources.map(|s| s[k]),
                    self.particles.len() == 2,
                )? {
                    // Stock files can retain pre-capture encounters for
                    // one step. A marked list describes live entries only.
                    if self.slots[i].bond.is_none() && self.slots[j].bond.is_none() {
                        history.insert((a.id, b.id), event);
                    } else if sources.is_some() {
                        return Err("unexpected PC1 history at a bound site".into());
                    }
                }
                continue;
            }
            let entry = rules.lookup(a, b).ok_or("unknown C++ encounter pair")?;
            // A serial capture retains the old encounter arrays for one
            // step. Validate 1 - threshold even when it is negative, but
            // only for the two reciprocal endpoints of that capture.
            if let crate::pair::Kernel::Surface(k) = &entry.kernel {
                if survival < 0.
                    && self.slots[i].bond.is_some_and(|(other, _)| other == j)
                    && self.slots[j].bond.is_some_and(|(other, _)| other == i)
                {
                    let threshold = k.threshold(distance, weight)?;
                    if threshold <= 1. || (1. - threshold - survival).abs() > PLANAR_TOLERANCE {
                        return Err("invalid C++ captured encounter threshold".into());
                    }
                    continue;
                }
            }
            let event = entry.kernel.weighted(distance, weight)?;
            // Recompute, never install the legacy probability. The
            // planar direct integral can be slightly negative at the
            // outer grid edge, even for an intact file (TESTING.md).
            let planar = matches!(entry.kernel, crate::pair::Kernel::Surface(_));
            if !compatible_survival(planar, event.probability(), survival) {
                return Err("invalid C++ encounter survival".into());
            }
            // Serial output retains pre-capture encounters until the next step.
            if self.slots[i].bond.is_none() && self.slots[j].bond.is_none() {
                history.insert((a.id, b.id), event);
            }
        }
        Ok(history)
    }
}

const PLANAR_TOLERANCE: f64 = 1e-4;

pub(super) fn compatible_survival(planar: bool, probability: f64, stored: f64) -> bool {
    let (maximum, tolerance) = if planar {
        (1. + 1e-6, PLANAR_TOLERANCE)
    } else {
        (1., 1e-10)
    };
    (0. ..=maximum).contains(&stored) && (1. - probability - stored).abs() <= tolerance
}

pub(super) enum Counters<'a> {
    Surface,
    Points(&'a mut [u64; 6]),
    Assembly(&'a mut crate::assembly::SiteState, usize, &'a Model),
}

pub(super) fn counters(
    mut rows: Rows<'_>,
    iteration: u64,
    max_per_step: u64,
    bonds: u64,
    classes: [bool; 3],
    target: Counters<'_>,
) -> Result<Associations> {
    let [a, b, c, d, e, f, g, count, width] = rows.fields()?;
    let total = count
        .parse::<u64>()
        .map_err(|_| "invalid C++ association count")?;
    // The serial text places the span counter after all displacement
    // counters. The native event table lists span before displacement.
    let is_assembly = matches!(target, Counters::Assembly(..));
    let plane_displacements = match &target {
        Counters::Points(_) => true,
        Counters::Assembly(_, _, m) => m.uses_localization(),
        Counters::Surface => false,
    };
    if let Counters::Assembly(state, loops, model) = target {
        let stride = model.event_stride();
        if index(a)? != loops {
            return Err("assembly loop count mismatch".into());
        }
        let values = &mut state.rejected;
        for (v, token) in values.iter_mut().zip([b, c, g, e, f, d]) {
            *v = token.parse().map_err(|_| "invalid C++ rejection count")?;
            if *v > i32::MAX as u64 {
                return Err("C++ rejection counter overflow".into());
            }
        }
        // Explicit rods use only nine of their twenty counters and have
        // no virtual attachment array. Their first join can still be mixed.
        let surface = model.uses_localization();
        let mut sum = 0u64;
        for row in 0..3 {
            for (col, token) in rows.fields::<20>()?.into_iter().enumerate() {
                let value = token
                    .parse::<u64>()
                    .map_err(|_| "invalid assembly event count")?;
                if col >= stride || row * stride + col >= state.sizes.len() {
                    if value != 0 {
                        return Err("unexpected assembly event class".into());
                    }
                    continue;
                }
                state.sizes[row * stride + col] = value;
                sum = sum.checked_add(value).ok_or("assembly count overflow")?;
            }
        }
        if sum != total || (!surface && total > 0 && state.sizes[0] == 0) {
            return Err("inconsistent assembly event bins".into());
        }
    } else if let Counters::Points(rejected) = target {
        if [a, g] != ["0"; 2] {
            return Err("unexpected C++ point loop or span count".into());
        }
        for (v, token) in rejected.iter_mut().zip([b, c, g, e, f, d]) {
            *v = token.parse().map_err(|_| "invalid C++ rejection count")?;
            if *v > i32::MAX as u64 {
                return Err("C++ rejection counter overflow".into());
            }
        }
    } else if [a, b, c, e, g] != ["0"; 5] {
        return Err("unexpected C++ rejection count".into());
    }
    if (!plane_displacements && [d, f] != ["0"; 2])
        || width != "20"
        || total < bonds
        || total > iteration.saturating_mul(max_per_step)
    {
        return Err("invalid C++ association counters".into());
    }
    let result = if is_assembly {
        Associations {
            total,
            ..Default::default()
        }
    } else {
        let mut dimers = [0; 3];
        for bin in &mut dimers {
            let values = rows.fields::<20>()?;
            *bin = values[0]
                .parse()
                .map_err(|_| "invalid C++ association histogram")?;
            if values[1..] != ["0"; 19] {
                return Err("inconsistent C++ association histogram".into());
            }
        }
        Associations::restore_points(0, total, classes, Some(dimers))
            .map_err(|_| "inconsistent C++ association histogram")?
    };
    rows.finish()?;
    Ok(result)
}

// If every old copy of a nonbinding product is removed before creation,
// a sole surviving product must be the last birth. Separate creation
// counters then identify both its ID and the next allocation, even after
// repeated reuse of the same slot by the original serial writer.
fn restore_counted_product(sim: &mut Simulation<'_>, rules: &PairRules) -> Result<bool> {
    let pop = &rules.population;
    let [(sink, 1.0)] = pop.deaths.as_slice() else {
        return Ok(false);
    };
    let child = sink.kind;
    if sim.iteration == 0
        || sim.model.before_add.is_some()
        || !pop.sources.is_empty()
        || pop.births.is_empty()
        || pop.births.iter().any(|b| b.child.kind != child)
        || rules
            .entries
            .iter()
            .any(|r| r.reactants.iter().any(|p| p.kind == child))
    {
        return Ok(false);
    }
    let live = sim.particles.iter().filter(|p| p.kind == child).count();
    if live > 1 || (live == 1 && sim.particles.last().unwrap().kind != child) {
        return Ok(false);
    }
    let mut labels = BTreeSet::new();
    for edit in pop.serial.iter().filter(|r| r.child.is_some()) {
        let Some(name) = &edit.observable else {
            return Ok(false);
        };
        labels.insert(name);
    }
    if pop
        .serial
        .iter()
        .any(|r| r.child.is_none() && r.observable.as_ref().is_some_and(|n| labels.contains(n)))
    {
        return Ok(false);
    }
    let base = sim.model.initial_switches();
    let made = labels
        .into_iter()
        .map(|n| i128::from(sim.sites.switches[n]) - i128::from(base[n]))
        .sum::<i128>();
    let initial = sim
        .model
        .templates
        .iter()
        .map(|t| t.copies as i128)
        .sum::<i128>();
    let retained = initial - sim.model.templates[child].copies as i128;
    if made < live as i128 || made > retained * i128::from(sim.iteration) {
        return Err("inconsistent cumulative point births".into());
    }
    sim.next_id = u64::try_from(initial + made).map_err(|_| "invalid point birth count")?;
    // Every other type kept its initial range, even when the removed
    // block was declared before those types.
    for point in &mut sim.particles {
        if point.kind == child {
            point.id = ParticleId(sim.next_id - 1);
        } else if point.kind > child {
            point.id.0 += sim.model.templates[child].copies as u64;
        }
    }
    super::assembly::remap_endpoints(sim)?;
    Ok(true)
}

// A stock file stores dense slots. After a deletion, using their count
// as the next ID can reissue an initial ID or assign it to the wrong type.
// Recover a unique mapping for single-copy survivors. A step-one creation
// cannot have disappeared yet because new points skip the rest of the step.
fn restore_initial_ids(sim: &mut Simulation<'_>, rules: &PairRules) -> Result<()> {
    if sim.iteration == 0 || rules.population.deaths.is_empty() || sim.model.before_add.is_some() {
        return Ok(());
    }
    let mut next = 0u64;
    let mut first = Vec::new();
    for t in &sim.model.templates {
        first.push(next);
        next = next
            .checked_add(t.copies as u64)
            .ok_or("invalid original population")?;
    }
    if sim.next_id >= next {
        return Ok(());
    }
    if !rules.population.sources.is_empty()
        || !rules.population.births.is_empty()
            && (sim.iteration != 1
                || rules
                    .population
                    .births
                    .iter()
                    .any(|b| sim.particles.iter().any(|p| p.kind == b.child.kind)))
    {
        return Err("dynamic point birth history requires RX1".into());
    }
    for p in &mut sim.particles {
        if sim.model.templates[p.kind].copies != 1 {
            return Err("ambiguous dynamic point identities require RX1".into());
        }
        p.id = ParticleId(first[p.kind]);
    }
    sim.next_id = next;
    super::assembly::remap_endpoints(sim)
}

pub(super) fn import<'a>(
    model: &'a Model,
    rules: &PairRules,
    iteration: u64,
    rng: Rng,
    (counts, mut transitions): (&[usize], Transitions),
    [rxns, molecules, groups, mut observables, events, lists]: [Rows<'_>; 6],
    (metadata, origin): (Option<&str>, super::contact::Origin),
) -> Result<Simulation<'a>> {
    // Only the writer and its predecessors can have produced the
    // last encounter. Preserve that order across an immediate save.
    let mut earlier = model
        .before_rates
        .iter()
        .flat_map(|p| p.iter())
        .map(|p| &p.rules);
    let (writer_id, written, source) = if rules.contact_switches() {
        origin.tables(model, &rxns)?
    } else {
        let mut written = rules;
        while let Err(error) = reactions(Rows(rxns.0.clone()), model, written) {
            written = earlier.next().ok_or(error)?;
        }
        (model.fingerprint, written, written)
    };
    let points = Points::read(
        molecules,
        model,
        counts,
        metadata.is_none().then_some(iteration),
    )?;
    points.groups(groups, model, iteration, &mut transitions)?;
    let complexes = points.bonds(lists, model, rules, origin.products.as_deref())?;
    // An immediate export can contain the new rates and the preceding
    // step's survival data. All records must match one complete rate set.
    let mut history = points.history(source, origin.channels.as_deref());
    if !rules.contact_switches() {
        for previous in earlier {
            if history.is_ok() {
                break;
            }
            history = points.history(previous, None);
        }
    }
    let history = history?;
    let next_id = points.particles.len() as u64;
    let mut rejected = [0; 6];
    let associations = counters(
        events,
        iteration,
        if rules.population.active() {
            i32::MAX as u64
        } else {
            next_id / 2
        },
        complexes.len() as u64,
        rules.dimer_classes,
        Counters::Points(&mut rejected),
    )?;
    let mut sim = Simulation {
        model,
        iteration,
        rng,
        particles: points.particles,
        next_id,
        complexes,
        history,
        associations,
        sites: crate::assembly::SiteState {
            rejected,
            transitions,
            ..Default::default()
        },
        time_origin: None,
        bond_changes: Vec::new(),
        removal_order: Vec::new(),
    };
    if rules.contact_switches() {
        sim.validate_point_history(written)?;
        sim.retire_disabled_contacts(Some(writer_id));
    }
    if let Some(tail) = metadata {
        super::assembly::restore_ids(&mut sim, tail)?;
    }
    let observed = sim.point_observables();
    let mut switches = model.initial_switches();
    let mut contacts = model.initial_contacts();
    let shared = switches
        .keys()
        .filter(|name| contacts.contains_key(*name))
        .count();
    let mut split = origin.shared.as_deref().unwrap_or_default().iter();
    if origin.subtotals.as_ref().is_some_and(|v| v.len() != shared) {
        return Err("--cpp-free-counts requires one row per shared label".into());
    }
    if split.len() != shared && origin.channels.is_some() {
        return Err("shared free and contact labels require PS1 counters".into());
    }
    let mut budget = u128::from(iteration) * u128::from(next_id / 2);
    observables.expect(&observed.len().to_string())?;
    for (name, bonds) in observed {
        if let Some(value) = contacts.get_mut(name) {
            let [label, saved] = observables.fields()?;
            if name != label {
                return Err("C++ contact label mismatch".into());
            }
            let combined = saved
                .parse::<i128>()
                .map_err(|_| "invalid contact observable")?;
            let mut net = combined.checked_sub(bonds);
            if let Some(free) = switches.get_mut(name) {
                let total = net.ok_or("invalid contact observable")?;
                let inferred = sim.shared_free_count(written, name, *free, total)?;
                let supplied = if let Some(values) = &origin.subtotals {
                    let &(expected, count) = values
                        .get(name)
                        .ok_or("missing shared label in --cpp-free-counts")?;
                    if expected != combined {
                        return Err("--cpp-free-counts total disagrees with the checkpoint".into());
                    }
                    Some(count)
                } else {
                    split.next().copied()
                };
                if let Some(saved) = supplied {
                    if inferred.is_some_and(|n| n != saved) {
                        return Err("free subtotal disagrees with the shared point count".into());
                    }
                    *free = saved;
                } else if iteration != 0 {
                    *free =
                        inferred.ok_or("shared free and contact labels require PS1 counters")?;
                }
                net = total.checked_sub(i128::from(*free));
            }
            *value = net
                .and_then(|v| v.try_into().ok())
                .ok_or("invalid contact observable")?;
            budget = budget
                .checked_sub(u128::from(value.unsigned_abs()))
                .ok_or("invalid contact observable count")?;
        } else if let Some(value) = switches.get_mut(name) {
            let [label, saved] = observables.fields()?;
            if name != label {
                return Err("C++ point edit label mismatch".into());
            }
            let combined = saved
                .parse::<i64>()
                .map_err(|_| "invalid point observable")?;
            *value = i64::try_from(i128::from(combined) - bonds)
                .map_err(|_| "invalid point observable")?;
        } else {
            observables.expect(&format!("{name} {bonds}"))?;
        }
    }
    observables.finish()?;
    model.validate_observations(&switches, iteration, sim.population(), sim.next_id)?;
    sim.sites.switches = switches;
    sim.sites.contact_counts = contacts;
    if metadata.is_none() {
        // Editing the removal probability at this step does not tell us
        // which earlier births survived. A new unit sink cannot make an
        // older, unmarked file identify its last surviving product.
        let pop = &rules.population;
        if iteration > 1
            && pop.has_births()
            && !pop.deaths.is_empty()
            && model
                .before_rates
                .iter()
                .flat_map(|p| p.iter())
                .any(|p| p.rules.population.deaths != pop.deaths)
        {
            return Err("changing point removal history requires RX1".into());
        }
        if !restore_counted_product(&mut sim, rules)? {
            restore_initial_ids(&mut sim, rules)?;
        }
    }
    sim.validate_pairs()?;
    // A recorded join or split can outlive the last particle of its
    // type. Bound the prior population by the original inventory plus
    // IDs issued for births. Only a product type can use those extra IDs.
    if model.point_transitions() {
        let initial: u64 = model.templates.iter().map(|t| t.copies as u64).sum();
        let births = sim.next_id.saturating_sub(initial);
        for (kind, entry) in sim.sites.transitions.0.iter().enumerate() {
            if let Some(table) = entry {
                let copies = if rules.population.deaths.iter().any(|(p, _)| p.kind == kind) {
                    model.templates[kind].copies as u64
                        + if rules.population.can_create(kind) {
                            births
                        } else {
                            0
                        }
                } else {
                    counts[kind] as u64
                };
                table.check_serial_history(copies.min(2), sim.next_id)?;
            }
        }
    }
    Ok(sim)
}

impl PairRules {
    pub(crate) fn serial_coupling(
        &self,
        c: &crate::reaction::Coupling,
    ) -> Result<(usize, usize, usize)> {
        if let Some(k) = self
            .population
            .serial
            .iter()
            .position(|r| r.line == c.line && r.child.is_none())
        {
            Ok((self.serial_edit_absolute(k), k, 4))
        } else {
            let k = self
                .serial_changes()
                .iter()
                .position(|p| p.line == c.line)
                .ok_or("missing coupled transition")?;
            let before = self.entries.partition_point(|p| p.line < c.line);
            let edits = self.population.serial.partition_point(|r| r.line < c.line);
            Ok((
                before + self.reverse_count_before(before) + k + edits,
                before + k,
                0,
            ))
        }
    }
}

impl Model {
    // Write free or bound parents twice for creation. The empty product
    // list represents destruction. C++ repeats bound sites as auxiliaries.
    pub(crate) fn pair_edits(&self, rules: &PairRules) -> String {
        let offsets = self.serial_state_offsets();
        let mut out = String::new();
        for (i, row) in rules.population.serial.iter().enumerate() {
            self.append_point_edit(&mut out, &offsets, (rules.serial_edit_absolute(i), i), row);
        }
        out
    }

    pub(super) fn append_point_edit(
        &self,
        out: &mut String,
        offsets: &[usize],
        (absolute, i): (usize, usize),
        row: &crate::reaction::EditRecord,
    ) {
        use std::fmt::Write;
        let bound = row.parents.len() == 2;
        let class = if row.parents.is_empty() {
            3
        } else if row.child.is_some() {
            5
        } else {
            4
        };
        let observed = row
            .observable
            .as_ref()
            .map_or_else(|| "0".to_owned(), |name| format!("1 {name}"));
        writeln!(
            out,
            "{} {i}\n{class} 0\n{observed}\n{:.20e}\n0\n0",
            absolute, row.radius
        )
        .unwrap();
        for product in [false, true] {
            if product && row.child.is_none() {
                out.push_str("0\n");
                continue;
            }
            writeln!(out, "{}", row.parents.len() + usize::from(product)).unwrap();
            for (k, pattern) in row
                .parents
                .iter()
                .chain(row.child.iter().filter(|_| product))
                .enumerate()
            {
                let kind = pattern.kind;
                let t = &self.templates[kind];
                let site = &t.sites[0];
                let label = pattern.state.map_or("\0", |s| site.states[s].as_str());
                writeln!(
                    out,
                    "{kind} {} 1\n{kind}\n{} {} 0\n{label} {}",
                    t.name,
                    site.name,
                    offsets[kind],
                    u8::from(bound && k < 2)
                )
                .unwrap();
            }
        }
        writeln!(out, "1\n{:.20e}\n{}", row.rate, row.parents.len()).unwrap();
        for parent in &row.parents {
            let kind = parent.kind;
            if bound {
                writeln!(
                    out,
                    "1\n{kind} {} {kind} 0 \0 1",
                    self.templates[kind].sites[0].name
                )
                .unwrap();
            } else {
                out.push_str("0\n");
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::compatible_survival;

    #[test]
    fn planar_import_tolerates_only_small_serial_tail_errors() {
        // Reference population steps 2 (IDs 119,1370) and 8 (377,910).
        for (expected, stored) in [
            (0.9999997240619692, 1.000000112946531),
            (0.9999998944469958, 0.9999289270700652),
        ] {
            assert!(compatible_survival(true, 1. - expected, stored));
            assert!(!compatible_survival(false, 1. - expected, stored));
        }
        for bad in [1.000002, 0.9998, -1e-10, f64::NAN, f64::INFINITY] {
            assert!(!compatible_survival(true, 0., bad));
        }
        assert!(!compatible_survival(true, 1., -1e-10));
    }
}
