//! Two rigid binders share a carrier. An optional linear body contacts
//! each binder through one or more sites, without consuming a carrier.
use super::{validate_adapter, Assembly, Product, Reaction, Result, Template, Vec3};
use crate::angles::{validate_axis, validate_pose};

pub(super) fn compile(
    rows: Vec<Reaction>,
    templates: &[Template],
    dt: f64,
    size: Vec3,
    separation: f64,
    max_move: f64,
) -> Result<Assembly> {
    let carrier = &templates[0];
    let target = templates.len() - 1;
    let adapter = target - 1;
    let first = adapter - 1;
    let linear = first == 2;
    if !carrier.implicit
        || carrier.check_overlap
        || carrier.sites.len() != 1
        || carrier.sites[0].offset[2] <= 0.
        || carrier.sites[0].offset != [0., 0., carrier.sites[0].offset[2]]
        || carrier.d[0] <= 0.
        || carrier.d != [carrier.d[0], carrier.d[0], 0.]
        || carrier.dr != [0., 0., carrier.dr[2]]
        || max_move <= 0.
        || templates.iter().any(|t| {
            t.mass <= 0. || t.transitions.is_some() || t.sites.iter().any(|s| !s.states.is_empty())
        })
    {
        return Err("expected a planar carrier with stateless partners".into());
    }
    let offsets = |k: usize| {
        templates[k]
            .sites
            .iter()
            .map(|s| s.offset)
            .collect::<Vec<_>>()
    };
    for (k, t) in templates.iter().enumerate().skip(1) {
        if t.implicit
            || t.planar
            || !(3..=64).contains(&t.sites.len())
            || t.d[0] <= carrier.d[0]
            || t.d != [t.d[0]; 3]
            || t.dr != [t.dr[0]; 3]
        {
            return Err("invalid rigid surface partner".into());
        }
        if linear && k == 1 {
            validate_axis(t, &offsets(k))?;
        } else {
            validate_pose(t, &offsets(k))?;
        }
    }
    let mut products = Vec::new();
    for row in rows {
        let line = row.line;
        let p = Product::compile(row, templates, dt, true, &products)
            .map_err(|e| format!("reaction line {line}: {e}"))?;
        if let Some(prior) = products.iter_mut().find(|q| q.matches(p.kinds, p.sites)) {
            if p.kinds != [adapter, target] && p.kinds != [target; 2] {
                return Err("unexpected duplicate surface product".into());
            }
            let reverse = prior.sites != p.sites;
            let fallback = p.kinds[0] == adapter;
            prior
                .merge(p, reverse, fallback)
                .map_err(|e| format!("reaction line {line}: {e}"))?;
        } else {
            products.push(p);
        }
    }
    let one = |kinds: [usize; 2]| -> Result<&Product> {
        let mut rows = products.iter().filter(|p| p.kinds == kinds);
        let p = rows.next().ok_or("missing surface network product")?;
        if rows.next().is_some() || !p.can_bind() || p.rates.len() != 1 {
            return Err("expected one active surface network product".into());
        }
        Ok(p)
    };
    let anchor = one([first, 0])?;
    let second = one([adapter, 0])?;
    for p in [anchor, second] {
        let t = &templates[p.kinds[0]];
        let arm = t.sites[p.sites[0]].offset;
        if arm[2] >= 0.
            || arm != [0., 0., arm[2]]
            || t.sites.iter().any(|s| s.offset[2] < arm[2])
            || p.angles.theta == [Some(0.); 2]
        {
            return Err("expected two downward surface anchors".into());
        }
    }
    validate_adapter(second, &offsets(adapter), &products, &templates[target])?;
    let pair = one([first; 2])?;
    let bridge = one([adapter, first])?;
    let arm = products
        .iter()
        .find(|p| p.kinds == [adapter, target])
        .ok_or("missing adapter arm")?
        .sites[0];
    let a = [anchor.sites[0], pair.sites[0], bridge.sites[1]];
    let b = [second.sites[0], bridge.sites[0], arm];
    let distinct =
        |sites: [usize; 3]| sites[0] != sites[1] && sites[0] != sites[2] && sites[1] != sites[2];
    if !pair.symmetric() || !distinct(a) || !distinct(b) {
        return Err("overlapping binder site roles".into());
    }
    let mut count = 14;
    if linear {
        let self_pair = one([1; 2])?;
        let link = one([1, first])?;
        if !self_pair.symmetric()
            || a.contains(&link.sites[1])
            || self_pair.sites[0] == link.sites[0]
        {
            return Err("invalid linear partner sites".into());
        }
        let mut choices = 0;
        let mut site = None;
        for p in products.iter().filter(|p| p.kinds == [1, adapter]) {
            if !p.can_bind()
                || b.contains(&p.sites[1])
                || [self_pair.sites[0], link.sites[0]].contains(&p.sites[0])
                || site.replace(p.sites[1]).is_some_and(|s| s != p.sites[1])
            {
                return Err("invalid competing axial sites".into());
            }
            choices += 1;
        }
        if !matches!(choices, 1 | 4) {
            return Err("missing axial target choices".into());
        }
        count += 2 + choices;
    }
    if products.len() != count {
        return Err("unrecognized dual-binder product".into());
    }
    Ok(Assembly {
        local: true,
        reservoir: Some(crate::reservoir::Reservoir::new(
            templates, dt, size, &products, false,
        )?),
        radius: products.iter().map(|p| p.radius).fold(0., f64::max),
        loop_cutoff: products.iter().map(|p| p.loop_cutoff).fold(0., f64::max),
        separation,
        max_move,
        products,
    })
}
