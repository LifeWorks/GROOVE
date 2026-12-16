//! One explicit planar species, a rotating adapter and a soluble body.
use super::{Assembly, Product, Reaction, Result, Template};

pub(super) fn compile(rows: Vec<Reaction>, t: &[Template], dt: f64) -> Result<Assembly> {
    let [plane, rod, body] = t else {
        return Err("missing explicit surface type".into());
    };
    if !plane.planar
        || rod.sites.len() != 2
        || body.sites.len() != 6
        || t.iter().any(|t| {
            t.mass <= 0.
                || t.transitions.is_some()
                || t.implicit
                || t.sites.iter().any(|s| !s.states.is_empty())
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
    for row in rows {
        let line = row.line;
        let p = Product::compile(row, t, dt, true, &products)
            .map_err(|e| format!("reaction line {line}: {e}"))?;
        if !p.can_bind()
            || p.rates[0].required != [Default::default(); 2]
            || products.iter().any(|q| q.matches(p.kinds, p.sites))
        {
            return Err("expected distinct active explicit surface reactions".into());
        }
        let [a, b] = p.sites;
        match p.kinds {
            [0, 1] if anchor.is_none() => anchor = Some(b),
            [1, 2] if arm.is_none_or(|s| s == a) => {
                arm = Some(a);
                tips |= 1 << b;
            }
            [2, 2] => legs |= (1 << a) | (1 << b),
            _ => return Err("invalid explicit surface network".into()),
        }
        products.push(p);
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
    Ok(Assembly {
        local: true,
        reservoir: None,
        radius: products.iter().map(|p| p.radius).fold(0., f64::max),
        loop_cutoff: products.iter().map(|p| p.loop_cutoff).fold(0., f64::max),
        products,
        separation: 0.1,
        max_move: 100.,
    })
}
