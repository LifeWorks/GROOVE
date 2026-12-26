//! Explicit planar points, rotating adapters and soluble bodies.
//! Additional catalysts each use one site to switch a free planar point
//! and the other to bind the same adapter.
use super::{Assembly, Product, Reaction, Result, Template};
use crate::reaction::Pattern;
use std::collections::BTreeMap;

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
        || catalyst.kind < 2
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
    let [plane, rod, partners @ ..] = t else {
        return Err("missing explicit surface type".into());
    };
    // The six-site scaffold and its contacts are independent of the
    // catalyst's conversion and adapter bond. Its absence shifts the
    // enzyme declarations, not their site roles or reaction indices.
    let scaffold = partners.first().filter(|body| body.sites.len() == 6);
    let first_enzyme = 2 + usize::from(scaffold.is_some());
    let extra = &t[first_enzyme..];
    let stateful = !extra.is_empty();
    if !plane.planar
        || (stateful && plane.sites[0].states.len() < 2)
        || (!stateful && !plane.sites[0].states.is_empty())
        || rod.sites.len() != 2 + usize::from(stateful)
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
    if let Some(body) = scaffold {
        let offsets: Vec<_> = body.sites.iter().map(|s| s.offset).collect();
        crate::angles::validate_pose(body, &offsets)?;
    }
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
            [1, 2] if scaffold.is_some() && arm.is_none_or(|s| s == a) => {
                arm = Some(a);
                tips |= 1 << b;
            }
            [k, 0]
                if k >= first_enzyme
                    && switch
                    && catalysts[k - first_enzyme].0.is_none_or(|s| s == a) =>
            {
                catalysts[k - first_enzyme].0 = Some(a);
            }
            [0, k]
                if k >= first_enzyme
                    && switch
                    && catalysts[k - first_enzyme].0.is_none_or(|s| s == b) =>
            {
                catalysts[k - first_enzyme].0 = Some(b);
            }
            [k, 1] if k >= first_enzyme && catalysts[k - first_enzyme].1.is_none() => {
                catalysts[k - first_enzyme].1 = Some([a, b]);
            }
            [2, 2] if scaffold.is_some() => legs |= (1 << a) | (1 << b),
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
    // Check the participating sites, including any subset of the
    // original scaffold contacts. An unused template has no edges.
    let base = rod.sites[anchor.ok_or("missing planar anchor")?].offset;
    if base[2] >= 0.
        || base != [0., 0., base[2]]
        || arm.is_some_and(|i| rod.sites[i].offset != base.map(|x| -x))
        || tips.count_ones() > 3
        || legs.count_ones() > 3
        || tips & legs != 0
    {
        return Err("expected opposed rod sites and disjoint scaffold contacts".into());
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
        assembly.plane_paths(plane)?;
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

impl Product {
    fn plane_edge(&self) -> Option<(usize, usize)> {
        let target = self.plane_target?;
        let side = usize::from(self.kinds[0] != 0);
        Some((self.states[side]?, target))
    }
}

/// All writers retain the initial state of a plane point. Follow
/// predecessors on a shortest path, and keep the alternative where
/// the two paths meet. Each choice changes the same set of edge counts.
pub(crate) struct PlanePaths<'a> {
    previous: BTreeMap<(usize, usize), (usize, usize)>,
    // Source and number of steps needed for the alternative route.
    other: BTreeMap<(usize, usize), (usize, u64)>,
    pub(crate) edges: usize,
    pub(crate) removed: Vec<usize>,
    pub(crate) added: Vec<usize>,
    pub(crate) channels: Vec<(usize, Option<&'a str>)>,
}

impl PlanePaths<'_> {
    pub(crate) fn previous(&self, initial: usize, state: usize) -> Option<(usize, usize)> {
        self.previous.get(&(initial, state)).copied()
    }

    pub(crate) fn has_alternative(&self, initial: usize, state: usize) -> bool {
        self.other.contains_key(&(initial, state))
    }

    // A point at its own start may have just converted back. It can
    // only have done so after at least a full cycle of time steps.
    pub(crate) fn predecessors(
        &self,
        initial: usize,
        state: usize,
        elapsed: u64,
    ) -> [Option<usize>; 2] {
        if initial == state && elapsed < self.added.len() as u64 {
            return [None; 2];
        }
        let alt = self.other.get(&(initial, state)).filter(|p| p.1 <= elapsed);
        [self.previous(initial, state).map(|p| p.0), alt.map(|p| p.0)]
    }

    fn route(&self, initial: usize, (mut state, edge): (usize, usize)) -> Vec<usize> {
        let mut route = vec![edge];
        while state != initial {
            let (prev, e) = self.previous[&(initial, state)];
            route.push(e);
            state = prev;
        }
        route.reverse();
        route
    }

    fn reach(&mut self, origin: usize, target: usize, via: (usize, usize)) -> Result<()> {
        let key = (origin, target);
        let Some(other) = self.previous(origin, target) else {
            self.previous.insert(key, via);
            return Ok(());
        };
        if self.other.contains_key(&key) {
            return Err("more than two routes to a plane state".into());
        }
        let mut a = (self.route(origin, other), other);
        let mut b = (self.route(origin, via), via);
        // Canonical order also handles equal lengths and origins with
        // different prefixes that arrive at the same fork.
        if (a.0.len(), &a.0) > (b.0.len(), &b.0) {
            std::mem::swap(&mut a, &mut b);
        }
        let shared = a.0.iter().zip(&b.0).take_while(|(x, y)| x == y).count();
        let removed = &a.0[shared..];
        let added = &b.0[shared..];
        if self.added.is_empty() {
            self.removed = removed.to_vec();
            self.added = added.to_vec();
        } else if self.removed != removed || self.added != added {
            return Err("multiple independent plane conversion choices".into());
        }
        self.previous.insert(key, a.1);
        let (before, _) = b.1;
        self.other.insert(key, (before, b.0.len() as u64));
        Ok(())
    }
}

impl Assembly {
    /// The same catalyst can still be opposite the site after a change.
    /// A checkpoint must retain the probability if any such edge exists.
    pub(crate) fn preceding_plane_step(&self, current: &Product) -> Option<&Product> {
        self.plane_step_from(current, None)
    }

    pub(crate) fn plane_step_from(
        &self,
        current: &Product,
        from: Option<usize>,
    ) -> Option<&Product> {
        let (source, _) = current.plane_edge()?;
        self.products.iter().find(|p| {
            p.plane_edge()
                .is_some_and(|(start, end)| end == source && from.is_none_or(|f| f == start))
                && p.matches(current.kinds, current.sites)
                && p.can_bind()
        })
    }

    /// A particle can have multiple possible routes to different products.
    /// A single shared fork may rejoin at a later state. Multiple
    /// catalysts acting on one edge share a visit count.
    pub(crate) fn plane_paths(&self, plane: &Template) -> Result<PlanePaths<'_>> {
        let states = plane.sites[0].states.len();
        let mut outgoing = vec![BTreeMap::new(); states];
        let mut incoming = vec![0; states];
        let mut channels = Vec::new();
        let mut edges = 0;
        for product in &self.products {
            if product.plane_target.is_some() {
                let (start, target) = product
                    .plane_edge()
                    .ok_or("missing plane conversion state")?;
                let edge = outgoing[start].entry(target).or_insert_with(|| {
                    incoming[target] += 1;
                    edges += 1;
                    edges - 1
                });
                channels.push((*edge, product.observable.as_deref()));
            }
        }
        let mut origins = vec![false; states];
        // Keep the implicit substrate when the first state is a root.
        origins[0] = incoming[0] == 0;
        for (copies, state) in &plane.groups {
            if *copies != 0 {
                origins[state[0]] = true;
            }
        }
        let mut order = Vec::new();
        for (state, &count) in incoming.iter().enumerate() {
            if count == 0 {
                if !outgoing[state].is_empty() && !origins[state] {
                    return Err("unreachable plane conversion substrate".into());
                }
                order.push(state);
            }
        }
        let degrees = incoming.clone();
        let mut cursor = 0;
        while cursor < order.len() {
            for &target in outgoing[order[cursor]].keys() {
                incoming[target] -= 1;
                if incoming[target] == 0 {
                    order.push(target);
                }
            }
            cursor += 1;
        }
        // One isolated simple cycle has a unique predecessor at every
        // state. Its unknown total number of full turns is shared by
        // all edges and can be recovered (or bounded) from the labels.
        let mut cycle = Vec::new();
        if let Some(start) = incoming.iter().position(|&degree| degree != 0) {
            let mut state = start;
            loop {
                if degrees[state] != 1 || outgoing[state].len() != 1 {
                    return Err("branched plane conversion cycle".into());
                }
                let (&next, &edge) = outgoing[state].first_key_value().unwrap();
                cycle.push(edge);
                state = next;
                if state == start {
                    break;
                }
            }
            if cycle.len() + order.len() != states {
                return Err("multiple plane conversion cycles".into());
            }
            if !(0..states).any(|i| incoming[i] != 0 && origins[i]) {
                return Err("unreachable plane conversion substrate".into());
            }
        }
        let mut paths = PlanePaths {
            previous: BTreeMap::new(),
            other: BTreeMap::new(),
            edges,
            removed: Vec::new(),
            added: cycle,
            channels,
        };
        for (origin, enabled) in origins.into_iter().enumerate() {
            if !enabled {
                continue;
            }
            if incoming[origin] != 0 {
                let mut state = origin;
                for _ in &paths.added {
                    let (&next, &edge) = outgoing[state].first_key_value().unwrap();
                    paths.previous.insert((origin, next), (state, edge));
                    state = next;
                }
                continue;
            }
            for &start in &order {
                if start != origin && !paths.previous.contains_key(&(origin, start)) {
                    continue;
                }
                for (&target, &edge) in &outgoing[start] {
                    paths.reach(origin, target, (start, edge))?;
                }
            }
        }
        Ok(paths)
    }
}
