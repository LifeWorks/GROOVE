//! Fixed two-site chains and rings from the serial writer.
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
            exclude_bound: p.exclude_bound,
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
    // Indexed by local site. The partner site is always the other one.
    peers: [Option<usize>; 2],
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
    let mut peers = rows.indices()?;
    if sites.len() != peers.len() || sites.len() + free.len() != 2 {
        return Err("inconsistent assembly occupancy".into());
    }
    // Loop closure can put the bound sites and bound partners in
    // different orders. The individual site records specify the mapping.
    let mut bound = [false; 2];
    for site in sites {
        if site >= 2 || std::mem::replace(&mut bound[site], true) {
            return Err("invalid assembly bound sites".into());
        }
    }
    let order = match free.as_slice() {
        [0, 1] | [1, 0] => free,
        [x] if *x < 2 && !bound[*x] => vec![0, 1],
        [] => vec![0, 1],
        _ => return Err("invalid assembly free list".into()),
    };
    rows.expect("2")?;
    let mut offsets = Vec::new();
    let mut occupied = [None; 2];
    for (s, is_bound) in bound.into_iter().enumerate() {
        let abs = if is_bound { 2 } else { s };
        rows.expect(&format!("{abs} {s} 0 0 \0 {}", u8::from(is_bound)))?;
        let site = rows.vector()?;
        offsets.push(std::array::from_fn(|k| site[k] - center[k]));
        if is_bound {
            let [peer, other, product] = rows.fields()?;
            let j = index(peer)?;
            if j == i || j >= t.copies || index(other)? != 1 - s || product != "0" {
                return Err("invalid assembly site partner".into());
            }
            let pos = peers
                .iter()
                .position(|&v| v == j)
                .ok_or("inconsistent assembly partner list")?;
            peers.swap_remove(pos);
            occupied[s] = Some(j);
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
            peers: occupied,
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
    let mut seen = vec![[false; 2]; slots.len()];
    let mut edges = Vec::new();
    let second = 1 - first;
    for id in rows.row()?.split_whitespace() {
        let i = index(id)?;
        let j = slots
            .get(i)
            .and_then(|s| s.peers[first])
            .ok_or("missing assembly bond")?;
        if seen[i][first]
            || seen[j][second]
            || slots[j].peers[second] != Some(i)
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
    if edges.len() != n
        || slots
            .iter()
            .zip(seen)
            .any(|(s, used)| used != s.peers.map(|x| x.is_some()))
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
        if index(id)? != group || deleted != "0" || len == 0 || len > slots.len() {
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
    // Contacts are measured before association. Remove newly formed
    // edges to recover the motion of the two original components.
    if old.is_empty() {
        return Ok(());
    }
    let mut prior = sim.clone();
    let mut frozen = vec![false; sim.population()];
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
    prior.complexes = Complexes::build(sim.model, &sim.particles, keep)?;
    for (key @ [a, b], [r, w, survival]) in old {
        if sim.iteration == 0
            || r < 0.
            || w <= 0.
            || !(0. ..=1.).contains(&survival)
            || prior.partner(a).is_some()
            || prior.partner(b).is_some()
        {
            return Err("invalid assembly contact values".into());
        }
        let same = prior.complexes.owner(a.particle) == prior.complexes.owner(b.particle);
        if same {
            // A serial re-export can omit the consumed contact. A
            // surviving diffusive record may now belong to two ends
            // of the same chain. Distinguish it from a loop trial.
            let rate = p.rate(&prior, key).ok_or("missing loop rate")?;
            if r <= p.loop_cutoff * (1. + 1e-8)
                && w == 1.
                && pairs::compatible_survival(false, rate.close, survival)
            {
                continue;
            }
        }
        let d = prior.encounter_mobility(key)?;
        let recover = |mobility| {
            let event = prior
                .site_kernel(p, key, mobility, p.base_rate())
                .ok()?
                .weighted(r, w)
                .ok()?;
            pairs::compatible_survival(false, event.probability(), survival)
                .then_some((mobility, event))
        };
        // A native re-export omits the consumed contact. Validate an
        // older free-body kernel against the serial survival scalar.
        let (d, event) = (!same)
            .then(|| recover(d))
            .flatten()
            .or_else(|| prior.prior_join_mobilities(key).find_map(recover))
            .ok_or("invalid assembly encounter survival")?;
        if !key.iter().any(|e| frozen[sim.slot(e.particle)]) || sim.before_join(key, d) {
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
    let mut sites = SiteState {
        order: slots.iter().map(|s| s.order.clone()).collect(),
        sizes: vec![0; model.event_bins()],
        transitions: crate::transitions::Transitions::new(model, n),
        ..Default::default()
    };
    // Each non-closing edge reduced the component count by one.
    let joins: usize = complexes.groups.iter().map(|g| g.len() - 1).sum();
    let loops = complexes.len() - joins;
    let associations = pairs::counters(
        counters,
        iteration,
        (n / 2) as u64,
        joins as u64,
        0,
        Some((&mut sites, loops)),
    )?;
    // Bin one joins a monomer to a larger component. Subsequent
    // bins classify the smaller of the two components, by tens from 10.
    for (bin, &count) in sites.sizes.iter().enumerate() {
        let minimum = match bin {
            0 => 2,
            1 => 3,
            2..=9 => bin * 2,
            _ => (bin - 9) * 20,
        };
        if count > 0 && n < minimum {
            return Err("assembly event exceeds fixed population".into());
        }
    }
    if associations.total > i32::MAX as u64
        || (product.off == 0. && associations.total != joins as u64)
        || (!product.can_bind() && associations.total > 0)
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
