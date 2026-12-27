//! Serial checkpoints for one soluble type sharing a finite implicit surface.
//! Slot zero is the C++ carrier. It is never a native particle.
use super::binary::close;
use super::{body, finite, index, pairs, Model, Particle, Result, Rng, Rows, Simulation, Vec3};
use crate::{
    angles::rod::Carrier, implicit::Surface, input::Template, spatial::distance, ParticleId,
};

impl Surface {
    pub(crate) fn serial_partners(
        &self,
        kind: usize,
        site: usize,
        state: usize,
    ) -> Option<Vec<usize>> {
        let (offset, active) = self
            .change
            .as_ref()
            .map_or((1, 0), |c| (c.initial.len(), c.source));
        let target = self
            .change
            .as_ref()
            .filter(|c| c.reverse.is_some())
            .map(|c| c.target);
        match (kind, site) {
            (0, 0) if active == state || target == Some(state) => Some(vec![self.site + offset]),
            (1, i) if i == self.site => {
                let mut states = vec![active];
                states.extend(target);
                states.sort_unstable();
                Some(states)
            }
            _ => None,
        }
    }

    // Use the original intrinsic rates, including the angles before
    // reducing them to the special cases used by the motion kernel.
    pub(crate) fn serial_rules(&self, model: &Model) -> String {
        let mut endpoints = [
            (1, self.site, self.site + model.assembly_offset(1)),
            (0, 0, self.change.as_ref().map_or(0, |c| c.source)),
        ];
        if self.lipid_first {
            endpoints.swap(0, 1);
        }
        super::binary::Rule {
            contact_change: self
                .change
                .as_ref()
                .map(|c| crate::site_rules::ContactChange {
                    side: usize::from(!self.lipid_first),
                    target: c.target,
                    reverse: false,
                    reversible: c.reverse.is_some(),
                }),
            cpp_plane_order: false,
            endpoints,
            label: &self.product,
            observable: self.change.as_ref().and_then(|c| c.label.as_deref()),
            radius: self.radius,
            length: self.surface_length,
            rates: vec![super::binary::Rate {
                values: self.serial_rates,
                auxiliary: Default::default(),
            }],
            angles: self.serial_angles,
            normals: [[0., 0., 1.]; 2],
            range: 1.1,
            exclude_bound: false,
            cooperation: 1.,
        }
        .text(model)
    }

    pub(crate) fn mobility(&self, templates: &[Template]) -> (Vec3, Vec3) {
        let rotation = std::array::from_fn(|i| {
            let a = templates[0].dr[i];
            let b = templates[1].dr[i];
            if a == 0. || b == 0. {
                0.
            } else {
                (a.cbrt().recip() + b.cbrt().recip()).powi(-3)
            }
        });
        ([self.diffusion, self.diffusion, 0.], rotation)
    }
}

fn templates(mut rows: Rows<'_>, model: &Model) -> Result<()> {
    let n = model.templates[1].copies;
    rows.expect(&format!("2 1 {n}"))?;
    if rows
        .indices()?
        .into_iter()
        .ne(model.templates.iter().flat_map(|t| {
            t.sites
                .iter()
                .enumerate()
                .flat_map(|(i, s)| std::iter::repeat_n(i, s.states.len().max(1)))
        }))
        || index(rows.row()?)? != model.serial_species_count()
    {
        return Err("invalid implicit site numbering".into());
    }
    for (k, t) in model.templates.iter().enumerate() {
        rows.expect(&format!("{k} {}", t.name))?;
        let [copies, mass, radius] = rows.fields()?;
        let (rod, point) = t.serial_shape();
        let flag = u8::from(k == 0);
        if index(copies)? != t.copies
            || !close(finite(mass)?, t.mass)
            || !close(finite(radius)?, t.serial_radius())
        {
            return Err("invalid implicit template dimensions".into());
        }
        rows.expect(&format!(
            "{flag} {flag} {} {} 0 0 500 0 0 0 -1",
            u8::from(rod),
            u8::from(point)
        ))?;
        if rows.vector()? != [0.; 3] || rows.vector()? != t.d || rows.vector()? != t.dr {
            return Err("invalid implicit template mobility".into());
        }
        rows.expect(&format!("1 {}", 1 - k))?;
        body::template(&mut rows, model, k, model.assembly_offset(k))?;
        let pool = rows.indices()?;
        if (k == 0 && !pool.is_empty()) || (k == 1 && pool.into_iter().ne(1..=n)) {
            return Err("invalid implicit monomer list".into());
        }
    }
    rows.finish()
}

// Implicit encounters are resampled on every update. Validate the single
// possible carrier contact but never reuse it as a soluble pair history.
fn history(rows: &mut Rows<'_>, site: Option<usize>) -> Result<()> {
    let peers = rows.indices()?;
    if peers.is_empty() {
        for _ in 0..5 {
            rows.expect("0")?;
        }
        return Ok(());
    }
    if peers != [0]
        || rows.indices()? != [site.ok_or("carrier cannot have a history")?]
        || rows.indices()? != [0]
    {
        return Err("invalid implicit history endpoints".into());
    }
    let mut scalar = || -> Result<f64> {
        let [n, x] = rows.fields()?;
        if n != "1" {
            return Err("invalid implicit history length".into());
        }
        finite(x)
    };
    if scalar()? != 1. || !(0. ..=1.).contains(&scalar()?) || scalar()? < 0. {
        return Err("invalid implicit encounter values".into());
    }
    Ok(())
}

fn particle(
    rows: &mut Rows<'_>,
    model: &Model,
    plane: &Surface,
    slot: usize,
) -> Result<(Particle, bool)> {
    let kind = usize::from(slot != 0);
    let t = &model.templates[kind];
    let [id, empty, group, ty, cell] = rows.fields()?;
    let [mass, lipid, implicit, links, promoter, deleted] = rows.fields()?;
    let marker = if slot == 0 { "1" } else { "0" };
    if index(id)? != slot
        || empty != "0"
        || index(group)? != slot
        || index(ty)? != kind
        || cell.parse::<i32>().is_err()
        || !close(finite(mass)?, t.mass)
        || lipid != marker
        || implicit != marker
        || promoter != "0"
        || deleted != "0"
    {
        return Err("invalid implicit particle identity".into());
    }
    let attached = match links {
        "0" => false,
        "1" if slot != 0 => true,
        _ => return Err("invalid number of surface links".into()),
    };
    let center = rows.vector()?;
    let bound = |i: usize| attached && i == plane.site;
    let mut free = rows.indices()?;
    free.sort_unstable();
    if free
        .into_iter()
        .ne((0..t.sites.len()).filter(|&i| !bound(i)))
        || rows
            .indices()?
            .into_iter()
            .ne(attached.then_some(plane.site))
        || rows.indices()?.into_iter().ne(attached.then_some(0))
        || index(rows.row()?)? != t.sites.len()
    {
        return Err("invalid implicit site lists".into());
    }
    let mut offsets = Vec::new();
    for (j, site) in t.sites.iter().enumerate() {
        let abs = if bound(j) {
            model.serial_species_count()
        } else {
            model.assembly_offset(kind) + j
        };
        let label = site.states.first().map_or("\0", String::as_str);
        rows.expect(&format!(
            "{abs} {j} {kind} 0 {label} {}",
            u8::from(bound(j))
        ))?;
        let pos = rows.vector()?;
        offsets.push(std::array::from_fn(|k| pos[k] - center[k]));
        if bound(j) {
            rows.expect("0 0 0")?;
        }
    }
    history(rows, (slot != 0).then_some(plane.site))?;
    let p = Particle {
        id: ParticleId(slot.saturating_sub(1) as u64),
        kind,
        center,
        offsets,
        states: vec![0; t.sites.len()],
    };
    if slot != 0 && !p.inside(model.size) {
        return Err("implicit body outside box".into());
    }
    Ok((p, attached))
}

// Earlier Rust writers copied the template mobility into the carrier
// complex. C++ rounds both lateral axes together when updating it.
pub(super) fn carrier_mobility(t: &Template, actual: Vec3) -> bool {
    [t.d, crate::angles::rod::carrier_diffusion(t)]
        .iter()
        .any(|expected| actual.into_iter().zip(*expected).all(|(a, b)| close(a, b)))
}

fn group(
    rows: &mut Rows<'_>,
    model: &Model,
    plane: &Surface,
    slot: usize,
    p: &Particle,
    bound: bool,
) -> Result<()> {
    let t = &model.templates[p.kind];
    let [id, empty, radius, mass] = rows.fields()?;
    if index(id)? != slot
        || empty != "0"
        || !close(finite(mass)?, t.mass)
        || (finite(radius)? - t.serial_radius()).abs() > 1e-8 * t.serial_radius().max(1.)
    {
        return Err("invalid implicit group identity or dimensions".into());
    }
    rows.expect(&format!(
        "{} 0 {}",
        u8::from(bound),
        u8::from(bound || slot == 0)
    ))?;
    rows.expect("0")?;
    let center = rows.vector()?;
    // The spherical dummy complex can retain the previous projection
    // after its molecule has moved. Only the molecule pose is propagated.
    if !(slot == 0 && plane.sphere.is_some()) && distance(center, p.center) > 1e-8 {
        return Err("implicit group center mismatch".into());
    }
    let (d, dr) = if bound {
        plane.mobility(&model.templates)
    } else {
        (t.d, t.dr)
    };
    let actual = rows.vector()?;
    let valid = if slot == 0 {
        carrier_mobility(t, actual)
    } else {
        actual.into_iter().zip(d).all(|(a, b)| close(a, b))
    };
    if !valid
        || rows
            .vector()?
            .into_iter()
            .zip(dr)
            .any(|(a, b)| !close(a, b))
    {
        return Err("implicit group mobility mismatch".into());
    }
    rows.expect(&format!("1 {slot}"))?;
    rows.expect(if slot == 0 { "2 1 0" } else { "2 0 1" })?;
    rows.expect("2 0 0")
}

pub(super) fn import<'a, 'b>(
    model: &'a Model,
    plane: &Surface,
    iteration: u64,
    rng: Rng,
    parameter: impl Fn(&str) -> Result<&'b str>,
    [template, rules, mut molecules, mut groups, observables, counters, mut lists]: [Rows<'_>; 7],
) -> Result<Simulation<'a>> {
    let n = model.templates[1].copies;
    let count = n.checked_add(1).ok_or("implicit slot count overflow")?;
    let units = n
        .checked_mul(1 + model.templates[1].sites.len())
        .ok_or("implicit unit count overflow")?;
    let species = model.serial_species_count() + usize::from(plane.change.is_none());
    let [carrier, capacity, states, free, proteins, area] =
        Rows(parameter("membrane")?.lines()).fields()?;
    let mut geometry = parameter("implicitLipidsParams")?;
    if let Some((fields, marker)) = geometry.split_once(" BR1 ") {
        let [writer, source] = Rows(marker.lines()).fields()?;
        if model.before_add.is_none() || writer != model.fingerprint.to_string() || source != writer
        {
            return Err("invalid implicit BR1 source".into());
        }
        geometry = fields;
    }
    let [enabled, flat, boxed, sphere, r, compartment, cr] = Rows(geometry.lines()).fields()?;
    if index(parameter("numComplexs")?)? != n
        || index(parameter("numTotalUnits")?)? != units
        || index(parameter("numTotalSpecies")?)? != species
        || index(capacity)? != plane.capacity
        || [carrier, free, proteins] != ["0", "0", "0"]
        || index(states)? != model.assembly_offset(1)
        || !close(finite(area)?, plane.area)
        || [enabled, flat, compartment] != ["1", "0", "0"]
        || finite(cr)? != 0.
        || [boxed, sphere]
            != if plane.sphere.is_some() {
                ["0", "1"]
            } else {
                ["1", "0"]
            }
        || finite(r)? != model.sphere_radius().unwrap_or(0.)
    {
        return Err("incompatible implicit surface parameters".into());
    }
    let remaining = parameter("implicitLipidStates")?
        .split_whitespace()
        .map(index)
        .collect::<Result<Vec<_>>>()?;
    templates(template, model)?;
    super::binary::check(rules, &plane.serial_rules(model))?;
    for rows in [&mut molecules, &mut groups] {
        rows.expect(&format!("{count} {count}"))?;
    }
    let (dummy, _) = particle(&mut molecules, model, plane, 0)?;
    group(&mut groups, model, plane, 0, &dummy, false)?;
    let mut sites = crate::assembly::SiteState::default();
    let carrier = Carrier {
        center: dummy.center,
        site: std::array::from_fn(|k| dummy.center[k] + dummy.offsets[0][k]),
    };
    if let Some(s) = &plane.sphere {
        carrier.validate(s, iteration == 0)?;
    } else if !close(dummy.center[2], -0.5 * model.size[2])
        || distance(dummy.offsets[0], model.templates[0].sites[0].offset) > 1e-8
    {
        return Err("invalid planar carrier pose".into());
    }
    if model.single_fixed_rod() {
        sites.carrier = Some(carrier);
    }
    let mut particles = Vec::new();
    for slot in 1..=n {
        let (mut p, bound) = particle(&mut molecules, model, plane, slot)?;
        group(&mut groups, model, plane, slot, &p, bound)?;
        // The serial bend leaves a sub-micro-nm residual on the
        // flat wall. Verify the stored group before canonicalizing it.
        if bound && plane.sphere.is_none() && plane.staged.is_none() {
            let error = |s: &Surface| (p.center[2] - s.height).abs();
            if let Some(saved) = model
                .single_surfaces()
                .filter(|s| s.serial_rates[0] > 0. && error(s) <= 1e-7)
                .min_by(|a, b| error(a).total_cmp(&error(b)))
            {
                p.center[2] = saved.height;
            }
        }
        particles.push(p);
        sites.attached.push(bound);
    }
    let occupied = sites.attached.iter().filter(|&&v| v).count();
    let mut labels = observables;
    if let Some(change) = &plane.change {
        let extent = remaining
            .get(change.source)
            .and_then(|n| i64::try_from(change.initial[change.source] as i128 - *n as i128).ok())
            .ok_or("missing implicit source population")?;
        if occupied != 0 || !change.valid_extent(extent) || remaining != change.populations(extent)
        {
            return Err("inconsistent implicit lipid state populations".into());
        }
        sites.lipid_conversions = extent;
    } else if remaining.len() != 1 || remaining[0].checked_add(occupied) != Some(plane.capacity) {
        return Err("inconsistent free surface capacity".into());
    }
    if let Some(name) = plane.change.as_ref().and_then(|c| c.label.as_deref()) {
        labels.expect("1")?;
        labels.expect(&format!("{name} {}", sites.lipid_conversions))?;
    } else {
        labels.expect("0")?;
    }
    labels.finish()?;
    for mut rows in [molecules, groups] {
        rows.expect("0")?;
        rows.finish()?;
    }
    if index(lists.row()?)? != species {
        return Err("implicit species list mismatch".into());
    }
    for _ in 0..species {
        lists.expect("0")?;
        lists.expect("")?;
    }
    lists.finish()?;
    let associations = pairs::counters(
        counters,
        iteration,
        n.min(plane.capacity) as u64,
        occupied as u64,
        [false, true, false],
        pairs::Counters::Surface,
    )?;
    let sim = Simulation {
        model,
        iteration,
        next_id: n as u64,
        particles,
        sites,
        associations,
        rng,
        removal_order: Vec::new(),
        complexes: Default::default(),
        history: Default::default(),
        time_origin: None,
        bond_changes: Vec::new(),
    };
    sim.validate_implicit(plane)?;
    Ok(sim)
}
