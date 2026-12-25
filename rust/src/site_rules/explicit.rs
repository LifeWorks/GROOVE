//! Explicit planar points, rotating adapters and soluble bodies.
//! Additional catalysts each use one site to switch a free planar point
//! and the other to bind the same adapter.
use super::{Assembly, Product, Reaction, Result, Template};
use crate::reaction::Pattern;

fn conversion(row: &mut Reaction, t: &[Template]) -> Result<usize> {
    let bad = "expected a single irreversible state change at the free plane site";
    let (left, right) = row.expression.split_once("->").ok_or(bad)?;
    let (a, b) = left.split_once('+').ok_or(bad)?;
    let (c, d) = right.split_once('+').ok_or(bad)?;
    // Preserve the declared order for angles, normals and serial records.
    let x = Pattern::parse(a, t)?;
    let y = Pattern::parse(b, t)?;
    let (catalyst, before, after, unchanged) = if x.kind == 0 {
        (y, x, Pattern::parse(c, t)?, b == d)
    } else {
        (x, y, Pattern::parse(d, t)?, a == c)
    };
    let target = after.state.ok_or(bad)?;
    if !unchanged
        || catalyst.kind < 3
        || before.kind != 0
        || after.kind != 0
        || before.state.is_none_or(|s| s == target)
        || before.site != after.site
        || !row.fields.contains_key("onrate3dka")
        || row.fields.insert("offratekb".into(), "0".into()).is_some()
    {
        return Err(bad.into());
    }
    // Reuse the encounter geometry compiler. A transient encounter never
    // enters the stored bond graph or the list of bound species.
    let bound = |s: &str| format!("{}!1)", s.trim_end_matches(')'));
    row.expression = format!("{left}<->{}.{}", bound(a), bound(b));
    Ok(target)
}

pub(super) fn compile(rows: Vec<Reaction>, t: &[Template], dt: f64) -> Result<Assembly> {
    let [plane, rod, body, extra @ ..] = t else {
        return Err("missing explicit surface type".into());
    };
    let stateful = !extra.is_empty();
    if !plane.planar
        || (stateful && plane.sites[0].states.len() < 2)
        || (!stateful && !plane.sites[0].states.is_empty())
        || rod.sites.len() != 2 + usize::from(stateful)
        || body.sites.len() != 6
        || t.iter().any(|t| {
            t.mass <= 0.
                || t.transitions.is_some()
                || t.implicit
                || (!t.planar && t.sites.iter().any(|s| !s.states.is_empty()))
        })
        || t[1..]
            .iter()
            .any(|t| t.planar || t.d[0] <= 0. || t.d != [t.d[0]; 3] || t.dr != [t.dr[0]; 3])
    {
        return Err("expected a planar point, rotating rod and six-site partner".into());
    }
    let offsets: Vec<_> = body.sites.iter().map(|s| s.offset).collect();
    crate::angles::validate_pose(body, &offsets)?;
    let mut products: Vec<Product> = Vec::new();
    let mut arm = None;
    let mut anchor = None;
    let (mut tips, mut legs) = (0u64, 0u64);
    let mut catalysts = vec![(None, None); extra.len()];
    if stateful {
        crate::angles::validate_pose(rod, &rod.sites.iter().map(|s| s.offset).collect::<Vec<_>>())?;
        if extra.iter().any(|enzyme| {
            enzyme.sites.len() != 2
                || enzyme.sites[0].offset == [0.; 3]
                || enzyme.sites[0].offset != enzyme.sites[1].offset.map(|x| -x)
        }) {
            return Err("expected opposed switching sites".into());
        }
    }
    for mut row in rows {
        let line = row.line;
        let switch = stateful && !row.expression.contains("<->");
        let target = switch.then(|| conversion(&mut row, t)).transpose()?;
        let mut p = Product::compile(row, t, dt, true, &products)
            .map_err(|e| format!("reaction line {line}: {e}"))?;
        p.plane_target = target;
        // A zero on-rate suspends this reaction. Keep the product
        // position so existing bonds can still dissociate after an edit.
        // Rules with a common catalyst are disjoint when the free
        // plane site has different source states. Require a unique
        // action for each source even if the endpoint order changes.
        if !p.rates[0].unconditional()
            || products
                .iter()
                .any(|q| q.matches_states(p.kinds, p.sites, p.states))
        {
            return Err("expected distinct explicit surface reactions".into());
        }
        let [a, b] = p.sites;
        match p.kinds {
            [0, 1] if anchor.is_none_or(|site| site == b) => anchor = Some(b),
            [1, 2] if arm.is_none_or(|s| s == a) => {
                arm = Some(a);
                tips |= 1 << b;
            }
            [k, 0] if k >= 3 && switch && catalysts[k - 3].0.is_none_or(|s| s == a) => {
                catalysts[k - 3].0 = Some(a);
            }
            [0, k] if k >= 3 && switch && catalysts[k - 3].0.is_none_or(|s| s == b) => {
                catalysts[k - 3].0 = Some(b);
            }
            [k, 1] if k >= 3 && catalysts[k - 3].1.is_none() => {
                catalysts[k - 3].1 = Some([a, b]);
            }
            [2, 2] => legs |= (1 << a) | (1 << b),
            _ => return Err("invalid explicit surface network".into()),
        }
        products.push(p);
    }
    for (enzyme, (source, link)) in extra.iter().zip(catalysts) {
        let [end, adapter] = link.ok_or_else(|| {
            if extra.len() == 1 {
                "missing fourth-type bond".to_string()
            } else {
                format!("missing catalyst bond for {}", enzyme.name)
            }
        })?;
        if source.is_none()
            || source == Some(end)
            || arm == Some(adapter)
            || anchor == Some(adapter)
        {
            return Err("switch and bond sites must be separate".into());
        }
    }
    // Count the soluble contacts separately. Each state of the free
    // point may have its own attachment to the same adapter site.
    // The soluble network has three tips, six leg pairs and one bond
    // per catalyst. An anchor remains required below.
    if products.iter().filter(|p| !p.kinds.contains(&0)).count() != 9 + extra.len() {
        return Err("incomplete explicit surface network".into());
    }
    let base = rod.sites[anchor.ok_or("missing planar anchor")?].offset;
    if base[2] >= 0.
        || base != [0., 0., base[2]]
        || rod.sites[arm.ok_or("missing rod contacts")?].offset != base.map(|x| -x)
        || tips.count_ones() != 3
        || legs.count_ones() != 3
        || tips & legs != 0
    {
        return Err("expected opposed rod sites and distinct sets of three partner sites".into());
    }
    let assembly = Assembly {
        local: true,
        reservoir: None,
        radius: products.iter().map(|p| p.radius).fold(0., f64::max),
        loop_cutoff: products.iter().map(|p| p.loop_cutoff).fold(0., f64::max),
        products,
        separation: 0.1,
        max_move: 100.,
    };
    if stateful {
        assembly.plane_predecessors(plane)?;
    }
    Ok(assembly)
}

impl Template {
    /// The planar template comes first and retains its initial particle IDs.
    /// An initial state is a starting point, never a conversion event.
    pub(crate) fn initial_plane_state(&self, mut id: u64) -> Result<usize> {
        for (copies, states) in &self.groups {
            if id < *copies as u64 {
                return Ok(states[0]);
            }
            id -= *copies as u64;
        }
        Err("missing initial plane point".into())
    }
}

impl Assembly {
    /// The same catalyst can still be opposite the site after a change.
    /// Its last encounter was evaluated on the edge into the current state.
    pub(crate) fn preceding_plane_step(&self, current: &Product) -> Option<&Product> {
        current.plane_target?;
        let side = usize::from(current.kinds[0] != 0);
        let source = current.states[side]?;
        self.products.iter().find(|p| {
            p.plane_target == Some(source)
                && p.matches(current.kinds, current.sites)
                && p.can_bind()
        })
    }

    /// A point can leave an intermediate state by any of several paths.
    /// Its current state must determine which earlier states it visited,
    /// including where the earlier conversion had no observed label.
    pub(crate) fn plane_predecessors(&self, plane: &Template) -> Result<Vec<Option<usize>>> {
        let states = plane.sites[0].states.len();
        let mut parents = vec![None; states];
        for product in &self.products {
            if let Some(target) = product.plane_target {
                let side = usize::from(product.kinds[0] != 0);
                let start = product.states[side].ok_or("missing plane conversion state")?;
                if parents[target]
                    .replace(start)
                    .is_some_and(|old| old != start)
                {
                    return Err("ambiguous plane conversion history".into());
                }
            }
        }
        let mut reachable = vec![false; states];
        // The first state is the implicit origin only if it has no
        // incoming conversion. It may itself be an intermediate or sink.
        reachable[0] = parents[0].is_none();
        // A separately populated substrate can start a disjoint chain.
        // A populated intermediate still needs its parent for other IDs.
        for (copies, state) in &plane.groups {
            if *copies > 0 && parents[state[0]].is_none() {
                reachable[state[0]] = true;
            }
        }
        for start in 0..states {
            if parents[start].is_none() || reachable[start] {
                continue;
            }
            let mut path = Vec::new();
            let mut current = start;
            while !reachable[current] {
                if path.len() == states {
                    return Err("cyclic plane conversion history".into());
                }
                path.push(current);
                current = parents[current].ok_or("unreachable plane conversion substrate")?;
            }
            for state in path {
                reachable[state] = true;
            }
        }
        Ok(parents)
    }
}
