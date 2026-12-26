//! Shared geometry checks for unlinked rigid bodies in serial snapshots.
use super::{index, Rows};
use crate::{
    input::{Template, Vec3},
    Model, Result,
};

// The caller has checked the initial and live counts. A removal may
// move the tail into the gap. Without RX1, only assign IDs that are
// determined by the surviving types and the independent update order.
pub(super) fn restore_unmarked_ids(
    sim: &mut crate::Simulation<'_>,
    counts: &[usize],
) -> Result<()> {
    let model = sim.model;
    let bad = "ambiguous independent body history requires RX1";
    let mut ranges = Vec::with_capacity(counts.len());
    let mut initial = 0;
    let mut retired = 0;
    for (kind, (t, &live)) in model.templates.iter().zip(counts).enumerate() {
        let (creates, removes) = model.body_edits(kind, sim.iteration);
        // Newborns skip the rest of their creation step. Even an empty
        // type can hide earlier replacements after the first step.
        if creates && removes && (sim.iteration > 1 || (t.copies > 0 && live > 0)) {
            return Err(bad.into());
        }
        if live > 0 && live < t.copies {
            return Err(bad.into());
        }
        retired += t.copies.saturating_sub(live);
        ranges.push(initial..initial + t.copies);
        initial += t.copies;
    }
    let survivors = initial - retired;
    let born = sim.population().checked_sub(survivors).ok_or(bad)?;
    if born != 0 {
        // Without retirement births are appended. A single known
        // vacancy on step one receives the first birth, then the rest
        // are appended. Multiple gaps do not encode their visit order.
        if retired > 0 && (sim.iteration > 1 || retired > 1) {
            return Err(bad.into());
        }
        let mut next = initial as u64;
        for (i, p) in sim.particles.iter_mut().enumerate() {
            if !ranges[p.kind].contains(&i) {
                p.id = crate::ParticleId(next);
                next = next.checked_add(1).ok_or(bad)?;
            }
        }
        if next - initial as u64 != born as u64 {
            return Err(bad.into());
        }
        sim.next_id = next;
        return Ok(());
    }
    let mut displaced = vec![None; counts.len()];
    for (i, p) in sim.particles.iter().enumerate() {
        if !ranges[p.kind].contains(&i) && displaced[p.kind].replace(i).is_some() {
            return Err(bad.into());
        }
    }
    for (kind, slot) in displaced.into_iter().enumerate() {
        if let Some(slot) = slot {
            let origin = ranges[kind]
                .clone()
                .find(|&i| sim.particles.get(i).is_none_or(|p| p.kind != kind))
                .ok_or(bad)?;
            sim.particles[slot].id = crate::ParticleId(origin as u64);
        }
    }
    sim.next_id = initial as u64;
    Ok(())
}

impl Model {
    fn body_edits(&self, kind: usize, step: u64) -> (bool, bool) {
        let active = |rows: &[(crate::reaction::Pattern, f64)]| {
            rows.iter().any(|(p, rate)| p.kind == kind && *rate > 0.)
        };
        (
            step > 0 && (self.rules.target_sources.contains(&kind) || active(&self.rules.sources)),
            step > 0 && (self.rules.target_sinks.contains(&kind) || active(&self.rules.removal)),
        )
    }

    pub(crate) fn serial_bodies(&self) -> bool {
        self.templates
            .iter()
            .any(|t| t.sites.len() != 1 || t.sites[0].offset != [0.; 3])
    }

    // The absolute state indices start at the molecule type's first
    // interface. Coupled pair transitions carry no ancillary conditions.
    pub(crate) fn serial_switch_rates(
        &self,
        reaction: usize,
        base: usize,
        pair_rate: f64,
    ) -> Vec<(f64, Vec<String>)> {
        if self.rules.pair.is_some() {
            return vec![(pair_rate, Vec::new())];
        }
        self.rules.changes[reaction]
            .rates
            .iter()
            .map(|rate| {
                let conditions = rate
                    .conditions
                    .iter()
                    .map(|p| {
                        let template = &self.templates[p.kind];
                        let site = &template.sites[p.site];
                        let state = p.state.expect("explicit state condition");
                        let index = template.serial_site_base(base, p.site) + state;
                        format!(
                            "{} {} {} {} {} 0",
                            p.kind, site.name, index, p.site, site.states[state]
                        )
                    })
                    .collect();
                (rate.rate, conditions)
            })
            .collect()
    }

    // The template rows hold the declaration, but the leading count
    // table and total units describe the live bodies at the cut.
    pub(super) fn serial_body_counts(&self, counts: &[usize], step: u64) -> Result<(usize, usize)> {
        let mut initial = 0usize;
        let mut units = 0usize;
        for (kind, (t, &live)) in self.templates.iter().zip(counts).enumerate() {
            let (creates, removes) = self.body_edits(kind, step);
            if (live > t.copies && !creates) || (live < t.copies && !removes) {
                return Err("unreachable C++ independent body population".into());
            }
            initial = initial
                .checked_add(t.copies)
                .ok_or("invalid initial rigid count")?;
            units = live
                .checked_mul(1 + t.sites.len())
                .and_then(|n| units.checked_add(n))
                .ok_or("C++ rigid unit count overflow")?;
        }
        Ok((initial, units))
    }

    pub(crate) fn check_serial_bodies(&self) -> Result<()> {
        // Distinct targets or labels sharing a source cannot be represented
        // by one serial forward reaction. Grouped rates already share an ID.
        for (i, change) in self.rules.changes.iter().enumerate() {
            if self.rules.changes[..i]
                .iter()
                .any(|other| other.from == change.from)
            {
                return Err("different actions on one state require native checkpoints".into());
            }
        }
        if self.uses_dynamic_pairs()
            || self.rules.parents.active()
            || self.templates.iter().any(|t| {
                t.planar
                    || t.implicit
                    || t.sites.is_empty()
                    || t.sites
                        .iter()
                        .flat_map(|s| &s.states)
                        .any(|v| v.len() != 1 || !v.is_ascii())
            })
        {
            return Err(
                "C++ rigid exchange requires independent bodies with single-character labels"
                    .into(),
            );
        }
        Ok(())
    }
}

impl Template {
    pub(crate) fn serial_site_base(&self, base: usize, site: usize) -> usize {
        base + self.sites[..site]
            .iter()
            .map(|s| s.states.len().max(1))
            .sum::<usize>()
    }

    pub(crate) fn serial_radius(&self) -> f64 {
        self.sites
            .iter()
            .map(|s| crate::sphere::length(s.offset))
            .fold(0.0001, f64::max)
    }

    pub(crate) fn serial_shape(&self) -> (bool, bool) {
        if self.sites.iter().all(|s| s.offset == [0.; 3]) {
            return (false, true);
        }
        let local: Vec<_> = self.sites.iter().map(|s| s.offset).collect();
        (crate::angles::validate_axis(self, &local).is_ok(), false)
    }

    pub(crate) fn check_serial_shape(&self, offsets: &[Vec3]) -> Result<()> {
        if offsets.len() != self.sites.len() || offsets.iter().flatten().any(|x| !x.is_finite()) {
            return Err("invalid C++ rigid offsets".into());
        }
        match self.serial_shape() {
            (_, true) if offsets.iter().any(|&v| v != [0.; 3]) => {
                Err("C++ point sites must coincide with the center".into())
            }
            (_, true) => Ok(()),
            (true, _) => crate::angles::validate_axis(self, offsets),
            _ => crate::angles::validate_pose(self, offsets),
        }
    }
}

// Both serial writers print vectors with 20 fractional digits.
pub(super) fn written_coordinate(actual: f64, expected: f64) -> bool {
    actual == expected || format!("{expected:.20}").parse::<f64>() == Ok(actual)
}

pub(super) fn template(
    rows: &mut Rows<'_>,
    model: &Model,
    kind: usize,
    mut base: usize,
) -> Result<()> {
    let t = &model.templates[kind];
    let mut labeled = Vec::new();
    if index(rows.row()?)? != t.bonds.len() {
        return Err("C++ template bond count mismatch".into());
    }
    for [a, b] in &t.bonds {
        rows.expect(&format!("{a} {b}"))?;
    }
    if index(rows.row()?)? != t.sites.len() {
        return Err("C++ template site count mismatch".into());
    }
    for (i, site) in t.sites.iter().enumerate() {
        rows.expect(&format!("{i} {}", site.name))?;
        if rows
            .vector()?
            .into_iter()
            .zip(site.offset)
            .any(|(actual, expected)| !written_coordinate(actual, expected))
        {
            return Err("C++ template offset mismatch".into());
        }
        if !site.states.is_empty() {
            labeled.push(i);
        }
        rows.expect(&site.states.len().max(1).to_string())?;
        for j in 0..site.states.len().max(1) {
            let label = site.states.get(j).map_or("\0", String::as_str);
            rows.expect(&format!("{base} {label}"))?;
            base += 1;
            let (partners, indices) = if let Some(other) = model
                .implicit
                .as_ref()
                .and_then(|s| s.serial_partner(kind, i, j))
            {
                (vec![other], vec![0])
            } else {
                model.serial_assembly_site_lists(kind, i, j)
            };
            if rows.indices()? != partners || rows.indices()? != indices {
                return Err("C++ template site partners or reaction indices".into());
            }
            rows.expect("0")?;
            rows.expect(&model.serial_site_changes(kind, i, j))?;
        }
    }
    if rows.indices()? != labeled {
        return Err("invalid C++ stateful sites".into());
    }
    Ok(())
}

pub(super) fn sites(
    rows: &mut Rows<'_>,
    t: &Template,
    kind: usize,
    mut base: usize,
    center: Vec3,
) -> Result<(Vec<Vec3>, Vec<usize>)> {
    if rows.indices()?.into_iter().ne(0..t.sites.len()) {
        return Err("invalid C++ rigid free site list".into());
    }
    rows.expect("0")?;
    rows.expect("0")?;
    if index(rows.row()?)? != t.sites.len() {
        return Err("invalid C++ rigid site count".into());
    }
    let mut offsets = Vec::with_capacity(t.sites.len());
    let mut states = Vec::with_capacity(t.sites.len());
    for (i, site) in t.sites.iter().enumerate() {
        let [absolute, rel, ty, state, label, bound] = rows.fields()?;
        let state = index(state)?;
        if state >= site.states.len().max(1)
            || index(absolute)? != base + state
            || index(rel)? != i
            || index(ty)? != kind
            || bound != "0"
            || label != site.states.get(state).map_or("\0", String::as_str)
        {
            return Err("invalid or bound C++ rigid site".into());
        }
        states.push(state);
        base += site.states.len().max(1);
        let site = rows.vector()?;
        offsets.push(std::array::from_fn(|k| site[k] - center[k]));
    }
    t.check_serial_shape(&offsets)?;
    Ok((offsets, states))
}

pub(super) fn group(
    rows: &mut Rows<'_>,
    model: &Model,
    p: &super::Particle,
    slot: usize,
) -> Result<()> {
    let [group, empty, radius, mass] = rows.fields()?;
    let t = &model.templates[p.kind];
    if index(group)? != slot
        || empty != "0"
        || super::finite(mass)? != t.mass
        || (super::finite(radius)? - t.serial_radius()).abs() > 1e-10 * t.serial_radius().max(1.)
    {
        return Err("C++ singleton group mismatch".into());
    }
    let [first, second, surface] = rows.fields()?;
    if [first, second] != ["0", "0"] || surface != if t.planar { "1" } else { "0" } {
        return Err("independent complex surface mismatch".into());
    }
    rows.expect("0")?;
    // Serial recomputes center, reciprocal drag and a cube root/cube even
    // for a singleton. The particle and template fields are authoritative.
    let agrees = |a: Vec3, b: Vec3| {
        a.into_iter()
            .zip(b)
            .all(|(x, y)| (x - y).abs() <= 16. * f64::EPSILON * y.abs().max(1.))
    };
    if !agrees(rows.vector()?, p.center)
        || !agrees(rows.vector()?, t.d)
        || !agrees(rows.vector()?, t.dr)
    {
        return Err("invalid C++ singleton group center or mobility".into());
    }
    rows.expect(&format!("1 {slot}"))?;
    if rows
        .indices()?
        .into_iter()
        .ne((0..model.templates.len()).map(|k| usize::from(k == p.kind)))
        || rows.indices()?.len() != model.templates.len()
    {
        return Err("invalid C++ singleton group composition".into());
    }
    Ok(())
}

#[test]
fn nonplanar_serial_poses_require_a_proper_rotation() {
    let mut t = Model::load("tests/fixtures/rigid/box.inp")
        .unwrap()
        .templates
        .remove(0);
    t.sites.push(crate::input::Site {
        name: "z".into(),
        offset: [0., 0., 0.25],
        states: vec![],
    });
    let mut offsets: Vec<_> = t.sites.iter().map(|s| s.offset).collect();
    t.check_serial_shape(&offsets).unwrap();
    assert!(t.check_serial_shape(&offsets[..2]).is_err());
    offsets[2][2] *= -1.;
    assert!(t.check_serial_shape(&offsets).is_err());
    offsets[2][2] = f64::NAN;
    assert!(t.check_serial_shape(&offsets).is_err());
}
