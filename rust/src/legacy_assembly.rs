//! Fixed two-site chains and rings from the serial writer.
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

impl Model {
    // C++ sorts the partner species IDs but keeps the product indices
    // in declaration order. The two arrays are not parallel mappings.
    pub(crate) fn serial_assembly_site_lists(
        &self,
        kind: usize,
        site: usize,
    ) -> (Vec<usize>, Vec<usize>) {
        let mut partners = Vec::new();
        let mut indices = Vec::new();
        if let Some(a) = &self.assembly {
            for (id, p) in a.products.iter().enumerate() {
                if let Some(side) = (0..2).find(|&k| (p.kinds[k], p.sites[k]) == (kind, site)) {
                    partners.push(2 * p.kinds[side ^ 1] + p.sites[side ^ 1]);
                    indices.push(id);
                }
            }
        }
        partners.sort_unstable();
        (partners, indices)
    }

    pub(crate) fn serial_assembly_neighbors(&self, kind: usize) -> Vec<usize> {
        let mut partners: Vec<_> = (0..2)
            .flat_map(|i| self.serial_assembly_site_lists(kind, i).0)
            .map(|species| species / 2)
            .collect();
        partners.sort_unstable();
        partners.dedup();
        partners
    }

    pub(crate) fn serial_assembly_rule(&self) -> Result<String> {
        let a = self.assembly.as_ref().ok_or("missing assembly rules")?;
        let unsupported = "serial assembly exchange requires fixed two-site types with distinct reversible endpoints and one loop multiplier per product in a box";
        if a.local
            || a.reservoir.is_some()
            || self.sphere_radius().is_some()
            || self.compartment.is_some()
            || self.before_add.is_some()
            || self.changing_assembly()
            || self.cluster_overlap
            || self.templates.iter().any(|t| {
                t.sites.len() != 2
                    || t.copies == 0
                    || t.implicit
                    || t.planar
                    || t.sites.iter().any(|s| !s.states.is_empty())
            })
        {
            return Err(unsupported.into());
        }
        let mut rules = Vec::new();
        for p in &a.products {
            if p.observable.is_some()
                || p.converts
                || (p.kinds[0] == p.kinds[1] && p.sites[0] == p.sites[1])
            {
                return Err(unsupported.into());
            }
            let angles = p.angles;
            rules.push(binary::Rule {
                endpoints: [0, 1].map(|i| (p.kinds[i], p.sites[i], 2 * p.kinds[i] + p.sites[i])),
                label: &p.label,
                radius: p.radius,
                length: p.surface_length,
                rates: p
                    .two_site_rates()
                    .map(|(on, auxiliary)| binary::Rate {
                        values: [on, p.off],
                        auxiliary,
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

fn read_table(rows: &mut Rows<'_>, table: &mut Table, dt: f64) -> Result<()> {
    let limit = table.last.saturating_mul(table.clocks.len() as u64);
    for times in &mut table.lifetimes {
        let values = rows.list()?;
        if values.len() as u64 > limit {
            return Err("unreachable assembly lifetime count".into());
        }
        for value in values {
            times.push(Table::serial_steps(finite(value)?, dt, table.last)?);
        }
    }
    rows.expect("")?;
    for row in &mut table.matrix {
        let mut values = rows.row()?.split_whitespace();
        for cell in row {
            *cell = index(values.next().ok_or("short assembly transition row")?)? as u64;
            if *cell > limit.saturating_mul(3).min(i64::MAX as u64) {
                return Err("unreachable assembly transition count".into());
            }
        }
        if values.next().is_some() {
            return Err("long assembly transition row".into());
        }
    }
    rows.expect("")
}

fn template(mut rows: Rows<'_>, model: &Model, transitions: &mut Transitions) -> Result<()> {
    let count = model.serial_species_count();
    if rows
        .indices()?
        .into_iter()
        .ne(model.templates.iter().map(|t| t.copies))
        || rows.indices()?.into_iter().ne((0..count).map(|i| i % 2))
        || index(rows.row()?)? != count
    {
        return Err("C++ assembly template counts".into());
    }
    let mut start = 0usize;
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
            "0 0 {} {} {} {} {} 0 0 0 -1",
            u8::from(rod),
            u8::from(point),
            u8::from(t.check_overlap),
            u8::from(t.transitions.is_some()),
            t.transitions.unwrap_or(500)
        ))?;
        if rows.vector()? != [0.; 3] || rows.vector()? != t.d || rows.vector()? != t.dr {
            return Err("C++ assembly template mobility".into());
        }
        let mut partners = rows.indices()?;
        partners.sort_unstable();
        if partners != model.serial_assembly_neighbors(kind) {
            return Err("C++ assembly partner types".into());
        }
        body::template(&mut rows, model, kind, 2 * kind)?;
        let end = start
            .checked_add(t.copies)
            .ok_or("assembly population overflow")?;
        if rows.indices()?.into_iter().ne(start..end) {
            return Err("C++ assembly sampling list".into());
        }
        if let Some(table) = &mut transitions.0[kind] {
            read_table(&mut rows, table, model.dt)?;
        }
        start = end;
    }
    rows.finish()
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
    peers: [Option<Binding>; 2],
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
        if j == i || j >= n || own[k] > 1 || other[k] > 1 {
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
    ty: usize,
    n: usize,
    old: &mut History,
) -> Result<(Particle, Slot)> {
    let t = &model.templates[ty];
    let [slot, empty, group, kind, cell] = rows.fields()?;
    let [mass, a, b, c, d, e] = rows.fields()?;
    if index(slot)? != i
        || empty != "0"
        || index(kind)? != ty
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
        // At a shared site the occupied species selects the product.
        // Verify its ID again in the local link and the ordered bond list.
        let [species, local, kind, state, name, flag] = rows.fields()?;
        let abs = index(species)?;
        if index(local)? != s
            || index(kind)? != ty
            || state != "0"
            || name != "\0"
            || flag != if is_bound { "1" } else { "0" }
            || (!is_bound && abs != 2 * ty + s)
        {
            return Err("invalid assembly site record".into());
        }
        let site = rows.vector()?;
        offsets.push(std::array::from_fn(|k| site[k] - center[k]));
        if is_bound {
            let [peer, other, product] = rows.fields()?;
            let j = index(peer)?;
            let product = index(product)?;
            let site = index(other)?;
            if j == i
                || j >= n
                || site >= 2
                || abs.checked_sub(model.serial_species_count()) != Some(product)
            {
                return Err("invalid assembly site partner".into());
            }
            let pos = peers
                .iter()
                .position(|&v| v == j)
                .ok_or("inconsistent assembly partner list")?;
            peers.swap_remove(pos);
            occupied[s] = Some(Binding {
                peer: j,
                site,
                product,
            });
        }
    }
    contacts(rows, i, n, old)?;
    let p = Particle {
        id: ParticleId(i as u64),
        kind: ty,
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
            kind: ty,
            peers: occupied,
            order,
        },
    ))
}

fn links(mut rows: Rows<'_>, slots: &[Slot], model: &Model) -> Result<Vec<(Endpoint, Endpoint)>> {
    let products = &model.assembly.as_ref().unwrap().products;
    let base = model.serial_species_count();
    rows.expect(&(base + products.len()).to_string())?;
    for _ in 0..base {
        rows.expect("0")?;
        rows.expect("")?;
    }
    let mut seen = vec![[false; 2]; slots.len()];
    let mut edges = Vec::new();
    // The file carries a separate ordered dissociation list per product.
    for (id, product) in products.iter().enumerate() {
        let [first, second] = product.sites;
        let n = index(rows.row()?)?;
        let start = edges.len();
        for slot in rows.row()?.split_whitespace() {
            let i = index(slot)?;
            let binding = slots
                .get(i)
                .and_then(|s| s.peers[first])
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
        .any(|(s, used)| used != s.peers.map(|x| x.is_some()))
    {
        return Err("incomplete assembly binding list".into());
    }
    rows.finish()?;
    Ok(edges)
}

fn groups(mut rows: Rows<'_>, sim: &mut Simulation<'_>, slots: &[Slot]) -> Result<()> {
    let n = sim.complex_count();
    rows.expect(&format!("{n} {n}"))?;
    let mut seen = vec![false; slots.len()];
    let types = sim.model.templates.len();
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
        if members != sim.members(members[0])
            || !close(finite(mass)?, total)
            || distance(center, body.center) > 1e-8
            || (finite(radius)? - sim.component_radius(&members, body.center)).abs() > 1e-7
            || d.into_iter()
                .zip(body.d)
                .chain(dr.into_iter().zip(body.dr))
                .any(|(a, b)| !close(a, b))
        {
            return Err("inconsistent assembly component properties".into());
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

fn restore_history(sim: &mut Simulation<'_>, old: History) -> Result<()> {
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
        let p = sim
            .model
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
        let d = prior.encounter_mobility(key)?;
        let recover = |(mobility, on)| {
            let event = prior
                .site_kernel(p, key, mobility, on)
                .ok()?
                .weighted(r, w)
                .ok()?;
            pairs::compatible_survival(false, event.probability(), survival)
                .then_some((mobility, event))
        };
        // A native re-export omits the consumed contact. Validate an
        // older free-body kernel against the serial survival scalar.
        let (d, event) = rate
            .filter(|r| !same && r.on > 0.)
            .and_then(|r| recover((d, r.on)))
            .or_else(|| prior.prior_join_kernels(key).find_map(recover))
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
    last: Vec<usize>,
    [templates, rules, mut molecules, components, mut observations, counters, lists]: [Rows<'_>; 7],
) -> Result<Simulation<'a>> {
    let record = model.serial_assembly_rule()?;
    let a = model.assembly.as_ref().unwrap();
    let n = model
        .templates
        .iter()
        .try_fold(0usize, |sum, t| sum.checked_add(t.copies))
        .ok_or("assembly population overflow")?;
    let [enabled, flat, boxed, sphere, r, compartment, cr] =
        Rows(parameter("implicitLipidsParams")?.lines()).fields()?;
    if [enabled, flat, boxed, sphere, compartment] != ["0", "0", "1", "0", "0"]
        || finite(r)? != 0.
        || finite(cr)? != 0.
        || index(parameter("numTotalSpecies")?)? != model.serial_species_count() + a.products.len()
        || index(parameter("numComplexs")?)? != n
        || index(parameter("numTotalUnits")?)?
            != n.checked_mul(3).ok_or("too many assembly sites")?
        || parameter("clusterOverlapCheck")? != "0"
        || !close(finite(parameter("ifaceOverlapSepLimit")?)?, a.separation)
        || !close(finite(parameter("scaleMaxDisplace")?)?, a.max_move)
    {
        return Err("inconsistent C++ assembly parameters".into());
    }
    if last.len() != model.templates.len() || last.iter().any(|&v| v as u64 > iteration) {
        return Err("invalid assembly transition times".into());
    }
    binary::check(rules, &record)?;
    molecules.expect(&format!("{n} {n}"))?;
    let mut particles = vec![];
    let mut slots = vec![];
    let mut old = History::new();
    for (ty, t) in model.templates.iter().enumerate() {
        for _ in 0..t.copies {
            let (p, slot) = particle(&mut molecules, model, particles.len(), ty, n, &mut old)?;
            particles.push(p);
            slots.push(slot);
        }
    }
    molecules.expect("0")?;
    molecules.finish()?;
    observations.expect("0")?;
    observations.finish()?;
    let complexes = Complexes::build(model, &particles, links(lists, &slots, model)?)?;
    let mut transitions = Transitions::new(model, n);
    for (entry, time) in transitions.0.iter_mut().zip(last) {
        if let Some(table) = entry {
            table.last = time as u64;
        } else if time != 0 {
            return Err("unexpected assembly transition time".into());
        }
    }
    template(templates, model, &mut transitions)?;
    let mut sites = SiteState {
        order: slots.iter().map(|s| s.order.clone()).collect(),
        sizes: vec![0; model.event_bins()],
        transitions,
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
        || (a.products.iter().all(|p| p.off == 0.) && associations.total != joins as u64)
        || (!a.products.iter().any(|p| p.can_bind()) && associations.total > 0)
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
    groups(components, &mut sim, &slots)?;
    restore_history(&mut sim, old)?;
    sim.validate_sites(a)?;
    Ok(sim)
}
