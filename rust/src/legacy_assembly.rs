//! Fixed two-site monomers and dimers from the serial writer.
//! The binding list determines the draw order, independent of slot order.
use super::{
    binary::{self, close},
    body, finite, index, pairs, Model, Particle, Result, Rng, Rows, Simulation,
};
use crate::{
    assembly::{Key, SiteState},
    complex::Complexes,
    site_rules::Product,
    spatial::distance,
    Endpoint, ParticleId,
};
use std::collections::BTreeMap;

fn rule(model: &Model) -> Result<(&Product, binary::Rule<'_>)> {
    let a = model.assembly.as_ref().ok_or("missing assembly rules")?;
    let unsupported = "serial assembly exchange requires one fixed two-site species and one unconditional reversible product in a box";
    let ([t], [p]) = (model.templates.as_slice(), a.products.as_slice()) else {
        return Err(unsupported.into());
    };
    if a.local
        || a.reservoir.is_some()
        || model.sphere_radius().is_some()
        || model.compartment.is_some()
        || model.before_add.is_some()
        || model.changing_assembly()
        || model.records_transitions()
        || model.cluster_overlap
        || t.sites.len() != 2
        || t.copies == 0
        || t.implicit
        || t.planar
        || t.sites.iter().any(|s| !s.states.is_empty())
        || p.kinds != [0, 0]
        || p.sites[0] == p.sites[1]
        || p.observable.is_some()
        || p.converts
        || p.exclude_bound
    {
        return Err(unsupported.into());
    }
    let angles = p.angles;
    Ok((
        p,
        binary::Rule {
            endpoints: p.sites.map(|i| (0, i, i)),
            label: &p.label,
            radius: p.radius,
            length: p.surface_length,
            rates: [p.base_rate(), p.off],
            angles: [
                angles.theta[0],
                angles.theta[1],
                angles.phi[0],
                angles.phi[1],
                angles.omega,
            ],
            normals: angles.normals,
            range: p.loop_cutoff / p.radius,
            cooperation: p.serial_cooperation().ok_or(unsupported)?,
        },
    ))
}

fn template(mut rows: Rows<'_>, model: &Model) -> Result<()> {
    let t = &model.templates[0];
    rows.expect(&format!("1 {}", t.copies))?;
    rows.expect("2 0 1")?;
    rows.expect("2")?;
    rows.expect(&format!("0 {}", t.name))?;
    let [n, mass, r] = rows.fields()?;
    let (rod, point) = t.serial_shape();
    if index(n)? != t.copies
        || !close(finite(mass)?, t.mass)
        || !close(finite(r)?, t.serial_radius())
    {
        return Err("C++ assembly template dimensions".into());
    }
    rows.expect(&format!(
        "0 0 {} {} {} 0 500 0 0 0 -1",
        u8::from(rod),
        u8::from(point),
        u8::from(t.check_overlap)
    ))?;
    if rows.vector()? != [0.; 3] || rows.vector()? != t.d || rows.vector()? != t.dr {
        return Err("C++ assembly template mobility".into());
    }
    rows.expect("1 0")?;
    body::template(&mut rows, model, 0, 0)?;
    if rows.indices()?.into_iter().ne(0..t.copies) {
        return Err("C++ assembly sampling list".into());
    }
    rows.finish()
}

struct Slot {
    group: usize,
    // Local site and partner slot. The partner site is the other one.
    bond: Option<(usize, usize)>,
    order: Vec<usize>,
}

type History = BTreeMap<Key, [f64; 3]>;

fn contacts(rows: &mut Rows<'_>, i: usize, n: usize, old: &mut History) -> Result<()> {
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
    for (k, j) in peers.into_iter().enumerate() {
        if j == i || j >= n || own[k] > 1 || other[k] != 1 - own[k] {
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
    Ok(())
}

fn particle(
    rows: &mut Rows<'_>,
    model: &Model,
    i: usize,
    old: &mut History,
) -> Result<(Particle, Slot)> {
    let t = &model.templates[0];
    let [slot, empty, group, kind, cell] = rows.fields()?;
    let [mass, a, b, c, d, e] = rows.fields()?;
    if index(slot)? != i
        || empty != "0"
        || kind != "0"
        || cell.parse::<i32>().is_err()
        || !close(finite(mass)?, t.mass)
        || [a, b, c, d, e] != ["0"; 5]
    {
        return Err("invalid assembly slot".into());
    }
    let center = rows.vector()?;
    let free = rows.indices()?;
    let sites = rows.indices()?;
    let peers = rows.indices()?;
    let (bond, order) = match (free.as_slice(), sites.as_slice(), peers.as_slice()) {
        ([0, 1] | [1, 0], [], []) => (None, free),
        ([x], [y], [j]) if *y < 2 && *x == 1 - y && *j < t.copies && *j != i => {
            (Some((*y, *j)), vec![0, 1])
        }
        _ => return Err("expected free assembly slot or single bond".into()),
    };
    rows.expect("2")?;
    let mut offsets = Vec::new();
    for s in 0..2 {
        let partner = bond.filter(|(site, _)| s == *site);
        let abs = if partner.is_some() { 2 } else { s };
        rows.expect(&format!("{abs} {s} 0 0 \0 {}", u8::from(partner.is_some())))?;
        let site = rows.vector()?;
        offsets.push(std::array::from_fn(|k| site[k] - center[k]));
        if let Some((_, j)) = partner {
            rows.expect(&format!("{j} {} 0", 1 - s))?;
        }
    }
    contacts(rows, i, t.copies, old)?;
    let p = Particle {
        id: ParticleId(i as u64),
        kind: 0,
        center,
        offsets,
        states: vec![0, 0],
    };
    if !p.inside(model.size) {
        return Err("assembly pose outside box".into());
    }
    Ok((
        p,
        Slot {
            group: index(group)?,
            bond,
            order,
        },
    ))
}

fn links(mut rows: Rows<'_>, slots: &[Slot], first: usize) -> Result<Vec<(Endpoint, Endpoint)>> {
    rows.expect("3")?;
    for _ in 0..2 {
        rows.expect("0")?;
        rows.expect("")?;
    }
    let n = index(rows.row()?)?;
    let mut seen = vec![false; slots.len()];
    let mut edges = vec![];
    for id in rows.row()?.split_whitespace() {
        let i = index(id)?;
        let (site, j) = slots
            .get(i)
            .and_then(|s| s.bond)
            .ok_or("missing assembly bond")?;
        if seen[i]
            || seen[j]
            || site != first
            || slots[j].bond != Some((1 - site, i))
            || slots[i].group != slots[j].group
        {
            return Err("inconsistent reciprocal assembly bond".into());
        }
        seen[i] = true;
        seen[j] = true;
        edges.push((
            Endpoint::new(i as u64, site),
            Endpoint::new(j as u64, 1 - site),
        ));
    }
    if edges.len() != n
        || slots
            .iter()
            .zip(seen)
            .any(|(s, used)| used != s.bond.is_some())
    {
        return Err("incomplete assembly binding list".into());
    }
    rows.finish()?;
    Ok(edges)
}

fn groups(mut rows: Rows<'_>, sim: &Simulation<'_>, slots: &[Slot]) -> Result<()> {
    let n = sim.complex_count();
    rows.expect(&format!("{n} {n}"))?;
    let mut seen = vec![false; slots.len()];
    let t = &sim.model.templates[0];
    for group in 0..n {
        let [id, deleted, radius, mass] = rows.fields()?;
        rows.expect("0 0 0")?;
        rows.expect("0")?;
        let center = rows.vector()?;
        let d = rows.vector()?;
        let dr = rows.vector()?;
        let mut members = rows.indices()?;
        let len = members.len();
        if index(id)? != group || deleted != "0" || !(1..=2).contains(&len) {
            return Err("invalid assembly component header".into());
        }
        for &i in &members {
            if slots.get(i).is_none_or(|s| s.group != group) || seen[i] {
                return Err("invalid assembly component member".into());
            }
            seen[i] = true;
        }
        members.sort_unstable();
        let body = sim.component_body(&members)?;
        if members != sim.members(members[0])
            || !close(finite(mass)?, len as f64 * t.mass)
            || distance(center, body.center) > 1e-8
            || (finite(radius)? - sim.component_radius(&members, body.center)).abs() > 1e-7
            || d.into_iter()
                .zip(body.d)
                .chain(dr.into_iter().zip(body.dr))
                .any(|(a, b)| !close(a, b))
        {
            return Err("inconsistent assembly component properties".into());
        }
        rows.expect(&format!("1 {len}"))?;
        let [count, last] = rows.fields()?;
        if count != "1" || index(last)? as u64 > sim.iteration {
            return Err("invalid component clock".into());
        }
    }
    rows.expect("0")?;
    if seen.contains(&false) {
        return Err("missing assembly member".into());
    }
    rows.finish()
}

fn restore_history(sim: &mut Simulation<'_>, p: &Product, old: History) -> Result<()> {
    // A recorded encounter on the very bond that now exists marks a
    // capture in this frame. Such particles cannot retain any contacts.
    // An older dimer can still have a live encounter on its free site.
    let mut frozen = vec![false; sim.population()];
    for &[a, b] in old.keys() {
        if sim.partner(a) == Some(b) {
            frozen[sim.slot(a.particle)] = true;
            frozen[sim.slot(b.particle)] = true;
        }
    }
    for (key, [r, w, survival]) in old {
        if sim.iteration == 0 || r < 0. || w < 0. || !(0. ..=1.).contains(&survival) {
            return Err("invalid assembly contact values".into());
        }
        let consumed = key.iter().any(|e| frozen[sim.slot(e.particle)]);
        let d = if consumed {
            let t = &sim.model.templates[0];
            let mut relative = 0.;
            for e in key {
                let i = sim.slot(e.particle);
                // A newly attached particle was free at the start of
                // this step. Reconstruct its mobility before capture.
                let members = if frozen[i] { vec![i] } else { sim.members(i) };
                let body = sim.component_body(&members)?;
                let particle = &sim.particles[i];
                let pos = std::array::from_fn(|k| particle.center[k] + particle.offsets[e.site][k]);
                let length = if frozen[i] {
                    distance(t.sites[e.site].offset, [0.; 3])
                } else {
                    distance(body.center, pos)
                };
                relative += body.d[0]
                    + crate::assembly::rotational_diffusion(
                        length,
                        body.dr[0],
                        sim.model.dt,
                        false,
                    );
            }
            relative
        } else {
            sim.encounter_mobility(key)?
        };
        let event = sim.site_kernel(p, key, d, p.base_rate())?.weighted(r, w)?;
        if !pairs::compatible_survival(false, event.probability(), survival) {
            return Err("invalid assembly encounter survival".into());
        }
        if !consumed {
            sim.sites.history.insert(key, (d, event));
        }
    }
    Ok(())
}

pub(super) fn import<'a, 'b>(
    model: &'a Model,
    iteration: u64,
    rng: Rng,
    parameter: impl Fn(&str) -> Result<&'b str>,
    [templates, rules, mut molecules, components, mut observations, counters, lists]: [Rows<'_>; 7],
) -> Result<Simulation<'a>> {
    let (product, record) = rule(model)?;
    let a = model.assembly.as_ref().unwrap();
    let n = model.templates[0].copies;
    let [enabled, flat, boxed, sphere, r, compartment, cr] =
        Rows(parameter("implicitLipidsParams")?.lines()).fields()?;
    if [enabled, flat, boxed, sphere, compartment] != ["0", "0", "1", "0", "0"]
        || finite(r)? != 0.
        || finite(cr)? != 0.
        || index(parameter("numTotalSpecies")?)? != 3
        || index(parameter("numComplexs")?)? != n
        || index(parameter("numTotalUnits")?)?
            != n.checked_mul(3).ok_or("too many assembly sites")?
        || parameter("clusterOverlapCheck")? != "0"
        || !close(finite(parameter("ifaceOverlapSepLimit")?)?, a.separation)
        || !close(finite(parameter("scaleMaxDisplace")?)?, a.max_move)
    {
        return Err("inconsistent C++ assembly parameters".into());
    }
    template(templates, model)?;
    binary::check(rules, &record.text(model))?;
    molecules.expect(&format!("{n} {n}"))?;
    let mut particles = vec![];
    let mut slots = vec![];
    let mut old = History::new();
    for i in 0..n {
        let (p, slot) = particle(&mut molecules, model, i, &mut old)?;
        particles.push(p);
        slots.push(slot);
    }
    molecules.expect("0")?;
    molecules.finish()?;
    observations.expect("0")?;
    observations.finish()?;
    let complexes = Complexes::build(model, &particles, links(lists, &slots, product.sites[0])?)?;
    let mut rejected = [0; 4];
    let associations = pairs::counters(
        counters,
        iteration,
        (n / 2) as u64,
        complexes.len() as u64,
        0,
        Some(&mut rejected),
    )?;
    if associations.total > i32::MAX as u64
        || (product.off == 0. && associations.total != complexes.len() as u64)
        || (!product.can_bind() && associations.total > 0)
    {
        return Err("impossible cumulative assembly count".into());
    }
    let mut sites = SiteState {
        rejected,
        order: slots.iter().map(|s| s.order.clone()).collect(),
        sizes: vec![0; model.event_bins()],
        transitions: crate::transitions::Transitions::new(model, n),
        ..Default::default()
    };
    sites.sizes[0] = associations.total;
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
        bond_changes: vec![],
    };
    groups(components, &sim, &slots)?;
    restore_history(&mut sim, product, old)?;
    sim.validate_sites(a)?;
    Ok(sim)
}

impl Model {
    pub(crate) fn serial_assembly_rule(&self) -> Result<String> {
        rule(self).map(|(_, r)| r.text(self))
    }
}
