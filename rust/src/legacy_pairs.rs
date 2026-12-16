//! Serial 8159fc9 checkpoints for reversible point pairs in a box or sphere.
use super::{finite, index, Model, Particle, Result, Rng, Rows, Simulation};
use crate::{
    binding::History, complex::Complexes, events::Associations, input::nonnegative,
    reaction::PairRules, Endpoint, ParticleId,
};
use std::collections::{BTreeMap, BTreeSet};

impl Model {
    pub(crate) fn supports_serial_pairs(&self) -> bool {
        self.rules.pair.as_ref().is_some_and(|rules| {
            !rules.population.active()
                && rules.entries.iter().all(|r| r.coupling.is_none())
                && self
                    .templates
                    .iter()
                    .all(|t| !t.planar && !t.implicit && t.sites[0].states.is_empty())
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

// Forward records precede reverse records, but absolute IDs alternate.
// The product index also selects the dissociation sampling list.
fn reactions(mut rows: Rows<'_>, model: &Model, rules: &PairRules) -> Result<()> {
    let n = rules.entries.len();
    let types = model.templates.len();
    if rows
        .fields::<6>()?
        .map(index)
        .into_iter()
        .collect::<Result<Vec<_>>>()?
        != [2 * n, n, n, 0, 0, types + n]
    {
        return Err("C++ pair reaction count mismatch".into());
    }
    for back in [false, true] {
        for (i, rule) in rules.entries.iter().enumerate() {
            let product = types + i;
            let kinds = rule.reactants.map(|p| p.kind);
            let symmetric = if kinds[0] == kinds[1] { "1" } else { "0" };
            if back {
                rows.expect(&format!("{} {i}", 2 * i + 1))?;
            } else {
                let [abs, rel, _] = rows.fields()?;
                if index(abs)? != 2 * i || index(rel)? != i {
                    return Err("C++ pair rule order mismatch".into());
                }
            }
            if rows.fields()? != ["1", symmetric, "0", "0"] {
                return Err("unsupported C++ pair reaction flags".into());
            }
            if back {
                rows.expect("0")?;
                rows.expect(&i.to_string())?;
            } else {
                let [observed, label] = rows.fields()?;
                let [reversible, reverse, coupled, _, _] = rows.fields()?;
                if observed != "0"
                    || label != rule.product
                    || reversible != "1"
                    || index(reverse)? != i
                    || coupled != "0"
                {
                    return Err("C++ pair product mismatch".into());
                }
                nonnegative(rows.row()?)?; // derived surface length
                nonnegative(rows.row()?)?; // derived area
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
            rows.expect("0")?;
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
                for k in kinds {
                    let kind = index(rows.row()?)?;
                    let [name, abs, rel] = rows.fields()?;
                    if kind != k
                        || name != model.templates[k].sites[0].name
                        || index(abs)? != if bound { product } else { k }
                        || rel != "0"
                    {
                        return Err("C++ reaction site mismatch".into());
                    }
                    rows.expect(if bound { "\0 1" } else { "\0 0" })?;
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
    rows.finish()
}

struct Slot {
    group: usize,
    // Partner slot and relative reverse rule ID.
    bond: Option<(usize, usize)>,
}

#[derive(Default)]
struct Points {
    particles: Vec<Particle>,
    slots: Vec<Slot>,
    // Previous separation, weight, and survival probability.
    previous: BTreeMap<(usize, usize), [f64; 3]>,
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
            if i == j || j >= count || self.previous.insert((i.min(j), i.max(j)), record).is_some()
            {
                return Err("invalid C++ encounter partner".into());
            }
        }
        Ok(())
    }

    fn read(mut rows: Rows<'_>, model: &Model, counts: &[usize]) -> Result<Self> {
        let [slots, active] = rows.fields()?;
        let count = index(slots)?;
        if active != slots {
            return Err("empty C++ pair slots".into());
        }
        let mut points = Self::default();
        let mut actual = vec![0; counts.len()];
        for i in 0..count {
            let [id, empty, group, kind, _] = rows.fields()?;
            let group = index(group)?;
            let kind = index(kind)?;
            let t = model.templates.get(kind).ok_or("invalid C++ point type")?;
            let [mass, flags @ ..] = rows.fields::<6>()?;
            if index(id)? != i || empty != "0" || flags != ["0"; 5] || finite(mass)? != t.mass {
                return Err("invalid C++ point record".into());
            }
            let center = rows.vector()?;
            let free = rows.indices()?;
            let bound = rows.indices()?;
            let partners = rows.indices()?;
            rows.expect("1")?;
            let [abs, rel, ty, state, label, linked] = rows.fields()?;
            if rel != "0"
                || index(ty)? != kind
                || state != "0"
                || label != "\0"
                || rows.vector()? != center
            {
                return Err("invalid C++ point site".into());
            }
            let bond = match (
                linked,
                free.as_slice(),
                bound.as_slice(),
                partners.as_slice(),
            ) {
                ("0", [0], [], []) if index(abs)? == kind => None,
                ("1", [], [0], &[j]) => {
                    let [partner, site, rule] = rows.fields()?;
                    let rule = index(rule)?;
                    if j >= count
                        || j == i
                        || index(partner)? != j
                        || site != "0"
                        || index(abs)?.checked_sub(counts.len()) != Some(rule)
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
                offsets: vec![[0.; 3]],
                states: vec![0],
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
        Ok(points)
    }

    fn groups(&self, mut rows: Rows<'_>, types: usize) -> Result<()> {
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
            rows.expect("0 0 0")?;
            rows.expect("0")?;
            for _ in 0..3 {
                rows.vector()?;
            }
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
            if rows.indices()? != actual || rows.indices()?.len() != types {
                return Err("C++ complex composition mismatch".into());
            }
        }
        rows.expect("0")?;
        rows.finish()?;
        if seen.contains(&false) {
            return Err("missing C++ complex member".into());
        }
        Ok(())
    }

    fn bonds(&self, mut rows: Rows<'_>, model: &Model, rules: &PairRules) -> Result<Complexes> {
        let types = model.templates.len();
        let n = types + rules.entries.len();
        if index(rows.row()?)? != n {
            return Err("C++ bond list count mismatch".into());
        }
        let mut edges = Vec::new();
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
            for i in members {
                let (j, rule) = self
                    .slots
                    .get(i)
                    .and_then(|s| s.bond)
                    .ok_or("invalid C++ bond list entry")?;
                let (a, b) = (&self.particles[i], &self.particles[j]);
                if rule != species - types
                    || seen[i]
                    || seen[j]
                    || self.slots[j].bond != Some((i, rule))
                    || rules.index(a, b) != Some(rule)
                    || rules.entries[rule].reactants[0].kind != a.kind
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
        Complexes::build(model, &self.particles, edges)
    }

    fn history(&self, rules: &PairRules) -> Result<History> {
        let mut history = History::new();
        for (&(i, j), &[distance, weight, survival]) in &self.previous {
            let (a, b) = (&self.particles[i], &self.particles[j]);
            let entry = rules.lookup(a, b).ok_or("unknown C++ encounter pair")?;
            let event = entry.kernel.weighted(distance, weight)?;
            if !(0.0..=1.).contains(&survival)
                || (1. - event.probability() - survival).abs() > 1e-10
            {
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

fn counters(mut rows: Rows<'_>, iteration: u64, points: u64, bonds: u64) -> Result<Associations> {
    let [a, b, c, d, e, f, g, count, width] = rows.fields()?;
    let total = count
        .parse::<u64>()
        .map_err(|_| "invalid C++ association count")?;
    if [a, b, c, d, e, f, g] != ["0"; 7]
        || width != "20"
        || total < bonds
        || total > iteration.saturating_mul(points / 2)
    {
        return Err("invalid C++ association counters".into());
    }
    for first in [count, "0", "0"] {
        let mut expected = ["0"; 20];
        expected[0] = first;
        if rows.fields()? != expected {
            return Err("inconsistent C++ association histogram".into());
        }
    }
    rows.finish()?;
    Ok(Associations { since: 0, total })
}

pub(super) fn import<'a>(
    model: &'a Model,
    rules: &PairRules,
    iteration: u64,
    rng: Rng,
    counts: &[usize],
    [rxns, molecules, groups, mut observables, events, lists]: [Rows<'_>; 6],
) -> Result<Simulation<'a>> {
    // A serial restart can precede the rate change or have been written
    // under the updated model. Require a complete matching reaction list.
    let original = model.before_rates.as_ref().map(|base| &base.rules);
    let current = match reactions(Rows(rxns.0.clone()), model, rules) {
        Ok(()) => true,
        Err(e) => {
            let Some(before) = original else {
                return Err(e);
            };
            reactions(rxns, model, before)?;
            false
        }
    };
    let points = Points::read(molecules, model, counts)?;
    points.groups(groups, counts.len())?;
    observables.expect("0")?;
    observables.finish()?;
    let complexes = points.bonds(lists, model, rules)?;
    // An immediate export can contain the new rates and the preceding
    // step's survival data. All records must match one complete rate set.
    let history = match original {
        Some(before) if !current => points.history(before)?,
        Some(before) => points.history(rules).or_else(|_| points.history(before))?,
        None => points.history(rules)?,
    };
    let next_id = points.particles.len() as u64;
    let associations = counters(events, iteration, next_id, complexes.len() as u64)?;
    let sim = Simulation {
        model,
        iteration,
        rng,
        particles: points.particles,
        next_id,
        complexes,
        history,
        associations,
        sites: Default::default(),
        bond_changes: Vec::new(),
        removal_order: Vec::new(),
    };
    sim.validate_pairs()?;
    Ok(sim)
}
