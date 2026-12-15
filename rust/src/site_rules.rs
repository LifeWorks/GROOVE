//! Compile the two binding endpoints and optional constraints on the
//! other site. Reverse rates are attached to the product population.
use crate::{
    assembly::Key,
    input::{finite, nonnegative, remaining, take, Fields, Reaction, Template, Vec3},
    reaction::{intrinsic_rates, Pattern},
    AssociationAngles, PairKernel3D, Result, Simulation,
};
use std::f64::consts::PI;

#[derive(Debug)]
pub(crate) struct Assembly {
    pub products: Vec<Product>,
    pub radius: f64,
    pub loop_cutoff: f64,
    pub separation: f64,
    pub max_move: f64,
}
#[derive(Debug)]
pub(crate) struct Product {
    pub label: String,
    pub kinds: [usize; 2],
    pub sites: [usize; 2],
    pub radius: f64,
    pub angles: AssociationAngles,
    pub release: f64,
    pub loop_cutoff: f64,
    pub correction: f64,
    rates: Vec<Rate>,
}
#[derive(Debug)]
pub(crate) struct Rate {
    required: [Option<bool>; 2],
    pub on: f64,
    pub close: f64,
}
fn numbers<const N: usize>(s: &str) -> Result<[&str; N]> {
    s.strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or("missing square brackets")?
        .split(',')
        .map(str::trim)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| format!("expected {N} components"))
}

// The newly occupied site is the one carrying !1 in the product. Other
// sites must keep their original condition, either free or bound (!*).
fn parse_end(
    before: &str,
    after: &str,
    templates: &[Template],
) -> Result<(Pattern, Option<bool>, String)> {
    let (name, fields) = after
        .strip_suffix(')')
        .and_then(|s| s.split_once('('))
        .ok_or("invalid product")?;
    if after.matches("!1").count() != 1 || after.replace("!1", "") != before {
        return Err("expected a single new bond".into());
    }
    let mut target = None;
    let mut other = None;
    for site in fields.split(',') {
        if let Some(site) = site.strip_suffix("!1") {
            let label = format!("{name}({site})");
            target = Some((
                Pattern::parse(&label, templates)?,
                format!("{name}({site}!1)"),
            ));
        } else {
            if other.is_some() {
                return Err("duplicate site condition".into());
            }
            let id = site.strip_suffix("!*").unwrap_or(site);
            other = Some((
                Pattern::parse(&format!("{name}({id})"), templates)?,
                id != site,
            ));
        }
    }
    let (p, label) = target.ok_or("missing active site")?;
    if p.state.is_some() || other.is_some_and(|(s, _)| s.site == p.site || s.state.is_some()) {
        return Err("invalid auxiliary site".into());
    }
    Ok((p, other.map(|(_, bound)| bound), label))
}

impl Product {
    fn compile(row: Reaction, templates: &[Template], dt: f64) -> Result<Self> {
        let (left, product) = row
            .expression
            .split_once("<->")
            .ok_or("expected reversible binding")?;
        let (a, b) = left.split_once('+').ok_or("expected two reactants")?;
        let (c, d) = product.split_once('.').ok_or("expected a bound pair")?;
        let (x, req1, label1) = parse_end(a, c, templates)?;
        let (y, req2, label2) = parse_end(b, d, templates)?;
        let sites = [x.site, y.site];
        let kinds = [x.kind, y.kind];
        if sites[0] == sites[1] {
            return Err("expected complementary site indices".into());
        }
        let mut fields = row.fields;
        let normal = |fields: &mut Fields, key| -> Result<Vec3> {
            let raw = take(fields, key)?;
            let [x, y, z] = numbers(&raw)?;
            Ok([finite(x)?, finite(y)?, finite(z)?])
        };
        let normals = [normal(&mut fields, "norm1")?, normal(&mut fields, "norm2")?];
        let angle = |v: &str| -> Result<Option<f64>> {
            match v.to_ascii_lowercase().as_str() {
                "nan" => Ok(None),
                "m_pi" => Ok(Some(PI)),
                "-m_pi" => Ok(Some(-PI)),
                _ => Ok(Some(finite(v)?)),
            }
        };
        let raw = take(&mut fields, "assocangles")?;
        let [a, b, c, d, e] = numbers(&raw)?;
        let angles = AssociationAngles {
            theta: [angle(a)?, angle(b)?],
            phi: [angle(c)?, angle(d)?],
            omega: angle(e)?,
            normals,
        };
        angles.validate_template(&templates[kinds[0]], sites)?;
        let radius = nonnegative(&take(&mut fields, "sigma")?)?;
        let diffusion = templates[kinds[0]].d[0] + templates[kinds[1]].d[0];
        let on = if let Some(v) = fields.remove("onrate3dmacro") {
            intrinsic_rates(nonnegative(&v)?, 0., radius, diffusion)?.0
        } else {
            nonnegative(&take(&mut fields, "onrate3dka")?)?
        };
        let off = nonnegative(&take(&mut fields, "offratekb")?)?;
        let range = fields
            .remove("bindradsamecom")
            .map(|v| nonnegative(&v))
            .transpose()?
            .unwrap_or(1.1);
        let coop = nonnegative(&take(&mut fields, "loopcoopfactor")?)?;
        remaining(&fields)?;
        PairKernel3D::new(diffusion, dt, radius, on)?;
        let mean = 0.602 * on * dt * coop;
        if !mean.is_finite() || range < 1. || !(range * radius).is_finite() {
            return Err("invalid loop parameters".into());
        }
        let close = -(-mean).exp_m1();
        let rates = vec![Rate {
            required: [req1, req2],
            on,
            close,
        }];
        Ok(Self {
            label: format!("{label1}.{label2}"),
            kinds,
            sites,
            radius,
            angles,
            release: -(-off * dt * 1e-6).exp_m1(),
            loop_cutoff: range * radius,
            correction: if mean == 0. { 1. } else { close / mean },
            rates,
        })
    }

    fn merge(&mut self, mut next: Product, reverse: bool) -> Result<()> {
        let mut rate = next.rates.pop().unwrap();
        if reverse {
            rate.required.reverse();
            next.angles.theta.reverse();
            next.angles.phi.reverse();
            next.angles.normals.reverse();
        }
        if self.radius != next.radius
            || self.angles != next.angles
            || self.loop_cutoff != next.loop_cutoff
            || self.release != next.release
        {
            return Err("inconsistent geometry or release for one product".into());
        }
        for prev in &self.rates {
            let overlap = prev
                .required
                .into_iter()
                .zip(rate.required)
                .all(|(x, y)| x.is_none() || y.is_none() || x == y);
            if overlap
                && (prev.required == rate.required
                    || prev.on != rate.on
                    || prev.close != rate.close)
            {
                return Err("ambiguous site conditions".into());
            }
        }
        self.correction = self.correction.min(next.correction);
        self.rates.push(rate);
        Ok(())
    }

    pub fn rate(&self, sim: &Simulation<'_>, key: Key) -> Option<&Rate> {
        let ordered = self.order(key);
        let occupied = ordered.map(|mut e| {
            e.site ^= 1;
            sim.partner(e).is_some()
        });
        self.rates.iter().find(|r| {
            r.required
                .iter()
                .zip(occupied)
                .all(|(req, got)| req.is_none_or(|v| v == got))
        })
    }
    pub fn order(&self, [a, b]: Key) -> Key {
        if a.site == self.sites[0] {
            [a, b]
        } else {
            [b, a]
        }
    }
}

impl Assembly {
    pub fn compile(
        rows: Vec<Reaction>,
        templates: &[Template],
        dt: f64,
        separation: f64,
        max_move: f64,
    ) -> Result<Self> {
        let base = templates.first().ok_or("missing two-site template")?;
        if rows.is_empty() || max_move <= 0. {
            return Err("expected a reversible site rule and positive displacement scale".into());
        }
        for t in templates {
            if t.planar
                || t.mass <= 0.
                || t.sites.len() != 2
                || t.sites
                    .iter()
                    .any(|s| !s.states.is_empty() || s.offset == [0.; 3])
                || t.d[0] <= 0.
                || t.d != [t.d[0]; 3]
                || t.dr != [t.dr[0]; 3]
            {
                return Err("expected isotropic 3D bodies with two stateless sites".into());
            }
            if t.d != base.d
                || t.dr != base.dr
                || t.sites
                    .iter()
                    .zip(&base.sites)
                    .any(|(a, b)| a.offset != b.offset)
            {
                return Err(
                    "two-site types require identical template geometry and diffusion".into(),
                );
            }
        }
        let mut products: Vec<Product> = vec![];
        let (mut radius, mut loop_cutoff) = (0f64, 0f64);
        for row in rows {
            let line = row.line;
            let product = Product::compile(row, templates, dt)
                .map_err(|e| format!("reaction line {line}: {e}"))?;
            radius = radius.max(product.radius);
            loop_cutoff = loop_cutoff.max(product.loop_cutoff);
            let mut reversed = product.kinds;
            reversed.reverse();
            if let Some(p) = products.iter_mut().find(|p| {
                if p.sites == product.sites {
                    p.kinds == product.kinds
                } else {
                    p.kinds == reversed
                }
            }) {
                let reverse = p.sites != product.sites;
                p.merge(product, reverse)?;
            } else {
                products.push(product);
            }
        }
        Ok(Self {
            products,
            radius,
            loop_cutoff,
            separation,
            max_move,
        })
    }
    pub fn index(&self, sim: &Simulation<'_>, key: Key) -> Option<usize> {
        if key[0].site == key[1].site {
            return None;
        }
        let mut kinds = [0; 2];
        for e in key {
            let p = sim.particles.get(usize::try_from(e.particle.0).ok()?)?;
            *kinds.get_mut(e.site)? = p.kind;
        }
        self.products
            .iter()
            .position(|p| p.sites.map(|i| kinds[i]) == p.kinds)
    }
    pub fn lookup(&self, sim: &Simulation<'_>, key: Key) -> Option<&Product> {
        self.index(sim, key).map(|i| &self.products[i])
    }
}
