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
    pub local: bool,
    pub reservoir: Option<crate::reservoir::Reservoir>,
    pub products: Vec<Product>,
    pub radius: f64,
    pub loop_cutoff: f64,
    pub separation: f64,
    pub max_move: f64,
}
#[derive(Debug)]
pub(crate) struct Product {
    pub label: String,
    pub planar: std::sync::OnceLock<Result<std::sync::Arc<crate::plane::Plane>>>,
    pub observable: Option<String>,
    pub kinds: [usize; 2],
    pub sites: [usize; 2],
    pub radius: f64,
    pub angles: AssociationAngles,
    pub surface_length: f64,
    pub release: f64,
    pub off: f64,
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
    fn compile(row: Reaction, templates: &[Template], dt: f64, local: bool) -> Result<Self> {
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
        let wide = templates[kinds[0]].sites.len() > 2;
        if (wide || local) && (req1.is_some() || req2.is_some()) {
            return Err("auxiliary occupancy requires two-site templates".into());
        }
        let symmetric = sites[0] == sites[1] && kinds[0] == kinds[1];
        if sites[0] == sites[1] && !wide && !local {
            return Err("expected complementary site indices".into());
        }
        let mut fields = row.fields;
        let observable = fields.remove("observelabel");
        if observable
            .as_ref()
            .is_some_and(|v| v.is_empty() || v.contains(','))
        {
            return Err("invalid observable label".into());
        }
        let at_center = (0..2).any(|i| templates[kinds[i]].sites[sites[i]].offset == [0.; 3]);
        if at_center {
            if !symmetric
                || nonnegative(
                    fields
                        .get("onrate3dka")
                        .ok_or("center requires an intrinsic rate")?,
                )? != 0.
            {
                return Err("center sites only support zero-rate exclusion".into());
            }
            for (key, value) in [
                ("sigma", "1"),
                ("norm1", "[0,0,1]"),
                ("norm2", "[0,0,1]"),
                ("assocangles", "[nan,nan,nan,nan,nan]"),
                ("loopcoopfactor", "1"),
            ] {
                fields.entry(key.into()).or_insert_with(|| value.into());
            }
        }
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
        if local {
            let target = if templates[kinds[1]].planar || templates[kinds[1]].implicit {
                PI
            } else {
                0.
            };
            if angles
                .theta
                .iter()
                .any(|v| v.is_none_or(|a| (a - PI / 2.).abs() > 1e-7))
                || angles.phi != [None; 2]
                || angles.omega != Some(target)
                || normals != [[0., 0., 1.]; 2]
            {
                return Err("unsupported membrane network angles".into());
            }
        } else {
            angles.validate_template(&templates[kinds[0]], sites)?;
        }
        let radius = nonnegative(&take(&mut fields, "sigma")?)?;
        let mixed = local && (templates[kinds[1]].planar || templates[kinds[1]].implicit);
        let diffusion = if mixed {
            templates[kinds[0]].d[0] + 2. * templates[kinds[1]].d[0] / 3.
        } else {
            templates[kinds[0]].d[0] + templates[kinds[1]].d[0]
        };
        let surface_length = crate::reaction::surface_length(&mut fields, radius)?;
        let (on, off) = if let Some(v) = fields.remove("onrate3dmacro") {
            // For interchangeable reactants and for capture from a half-space,
            // the serial solver doubles the macro rate before conversion.
            // The loop kernel uses the intrinsic rate per orientation.
            let factor = if mixed || symmetric { 2. } else { 1. };
            let macro_on = nonnegative(&v)?;
            let paired = local || fields.contains_key("offratemacro");
            let macro_off = if paired {
                nonnegative(&take(&mut fields, "offratemacro")?)?
            } else {
                0.
            };
            let scaled = if macro_on <= 1e-15 {
                0.
            } else {
                factor * macro_on
            };
            let (on, off) = intrinsic_rates(scaled, macro_off, radius, diffusion)?;
            let release = if paired {
                off
            } else {
                nonnegative(&take(&mut fields, "offratekb")?)?
            };
            (on / factor, release)
        } else {
            (
                nonnegative(&take(&mut fields, "onrate3dka")?)?,
                nonnegative(&take(&mut fields, "offratekb")?)?,
            )
        };
        if local && on > 0. {
            let rate = on / surface_length;
            if rate == 0. || !rate.is_finite() {
                return Err("unrepresentable surface rate".into());
            }
        }
        let range = fields
            .remove("bindradsamecom")
            .map(|v| nonnegative(&v))
            .transpose()?
            .unwrap_or(1.1);
        let coop = if local {
            1.
        } else {
            // ParsedRxn inherits ForwardRxn's unit cooperation default.
            fields
                .remove("loopcoopfactor")
                .map(|value| nonnegative(&value))
                .transpose()?
                .unwrap_or(1.)
        };
        remaining(&fields)?;
        let encounter_rate = if symmetric { 2. * on } else { on };
        PairKernel3D::new(diffusion, dt, radius, encounter_rate)?;
        let mean = 0.602 * on * dt * coop;
        if !mean.is_finite() || range < 1. || !(range * radius).is_finite() {
            return Err("invalid loop parameters".into());
        }
        let close = -(-mean).exp_m1();
        let rates = vec![Rate {
            required: [req1, req2],
            on: encounter_rate,
            close,
        }];
        Ok(Self {
            planar: Default::default(),
            observable,
            label: format!("{label1}.{label2}"),
            kinds,
            sites,
            radius,
            angles,
            surface_length,
            off,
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
        if self.observable != next.observable
            || self.radius != next.radius
            || self.surface_length != next.surface_length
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

    #[cfg(test)]
    pub(crate) fn rates_for_test(&mut self, on: f64) {
        self.rates[0].on = on;
    }
    pub fn base_rate(&self) -> f64 {
        self.rates[0].on
    }
    pub fn can_bind(&self) -> bool {
        self.rates.iter().any(|rate| rate.on > 0.)
    }

    pub fn rate(&self, sim: &Simulation<'_>, key: Key) -> Option<&Rate> {
        if self.rates.len() == 1 && self.rates[0].required == [None; 2] {
            return self.rates.first();
        }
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
    pub fn localization(
        rows: Vec<Reaction>,
        templates: &[Template],
        dt: f64,
        size: Vec3,
        spherical: bool,
    ) -> Result<Self> {
        let [first, second, third] = templates else {
            return Err("membrane localization requires two rods and one surface".into());
        };
        let (a, b, m, ia, ib, im) = if first.implicit {
            (second, third, first, 1, 2, 0)
        } else {
            (first, second, third, 0, 1, 2)
        };
        if a.d != b.d
            || a.d != [a.d[0]; 3]
            || a.d[0] < m.d[0]
            || (m.implicit && a.d[0] == m.d[0])
            || a.implicit
            || b.implicit
            || !(m.planar || m.implicit)
            || m.sites.len() != 1
            || !m.sites[0].states.is_empty()
            || m.sites[0].offset[2] <= 0.
            || m.sites[0].offset != [0., 0., m.sites[0].offset[2]]
            || m.d[0] <= 0.
            || m.d != [m.d[0], m.d[0], 0.]
            || m.dr != [0.; 3]
            || rows.len() != 3
            || [a, b].iter().any(|t| {
                t.sites.len() != 2
                    || t.dr != [0.; 3]
                    || t.planar
                    || t.mass <= 0.
                    || t.sites[0].offset[2] <= 0.
                    || t.sites[0].offset != [0., 0., t.sites[0].offset[2]]
                    || t.sites[1].offset != t.sites[0].offset.map(|x| -x)
                    || t.sites.iter().any(|s| !s.states.is_empty())
            })
            || a.sites[0].offset != b.sites[0].offset
            || m.mass <= 0.
        {
            return Err(
                "expected identical nonrotating rods and compatible surface mobility".into(),
            );
        }
        let products = rows
            .into_iter()
            .map(|row| Product::compile(row, templates, dt, true))
            .collect::<Result<Vec<_>>>()?;
        for (product, (kinds, sites)) in
            products
                .iter()
                .zip([([ia, ib], [0, 0]), ([ia, im], [1, 0]), ([ib, im], [1, 0])])
        {
            if product.kinds != kinds
                || product.sites != sites
                || product.radius != products[0].radius
            {
                return Err("expected soluble pair then two attachments with equal radii".into());
            }
        }
        let radius = products[0].radius;
        Ok(Self {
            local: true,
            reservoir: if m.implicit {
                Some(crate::reservoir::Reservoir::new(
                    templates, dt, size, &products, spherical,
                )?)
            } else {
                None
            },
            products,
            radius,
            loop_cutoff: radius,
            separation: 0.,
            max_move: 100.,
        })
    }

    pub fn compile(
        rows: Vec<Reaction>,
        templates: &[Template],
        dt: f64,
        separation: f64,
        max_move: f64,
    ) -> Result<Self> {
        let base = templates.first().ok_or("missing two-site template")?;
        if base.sites.len() > 2 && templates.len() != 1 {
            return Err("multi-site reactions require a single type".into());
        }
        if rows.is_empty() || max_move <= 0. {
            return Err("expected a reversible site rule and positive displacement scale".into());
        }
        for t in templates {
            if t.planar
                || t.mass <= 0.
                || !(2..=64).contains(&t.sites.len())
                || t.sites.len() != base.sites.len()
                || t.sites
                    .iter()
                    .any(|s| !s.states.is_empty() || (t.sites.len() == 2 && s.offset == [0.; 3]))
                || t.d[0] <= 0.
                || t.d != [t.d[0]; 3]
                || t.dr != [t.dr[0]; 3]
            {
                return Err("expected isotropic 3D bodies with 2 to 64 stateless sites".into());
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
        if base.sites.len() > 2 {
            crate::angles::validate_pose(
                base,
                &base.sites.iter().map(|s| s.offset).collect::<Vec<_>>(),
            )?;
        }
        let mut products: Vec<Product> = vec![];
        let (mut radius, mut loop_cutoff) = (0f64, 0f64);
        for row in rows {
            let line = row.line;
            let product = Product::compile(row, templates, dt, false)
                .map_err(|e| format!("reaction line {line}: {e}"))?;
            radius = radius.max(product.radius);
            loop_cutoff = loop_cutoff.max(product.loop_cutoff);
            let mut reversed = product.kinds;
            reversed.reverse();
            if let Some(p) = products.iter_mut().find(|p| {
                (p.sites == product.sites && p.kinds == product.kinds)
                    || (p.sites == [product.sites[1], product.sites[0]] && p.kinds == reversed)
            }) {
                let reverse = p.sites != product.sites;
                p.merge(product, reverse)?;
            } else {
                products.push(product);
            }
        }
        Ok(Self {
            local: false,
            reservoir: None,
            products,
            radius,
            loop_cutoff,
            separation,
            max_move,
        })
    }
    pub fn index(&self, sim: &Simulation<'_>, key: Key) -> Option<usize> {
        let end = |e: crate::Endpoint| {
            Some((
                sim.particles.get(usize::try_from(e.particle.0).ok()?)?.kind,
                e.site,
            ))
        };
        let a = end(key[0])?;
        let b = end(key[1])?;
        self.products.iter().position(|p| {
            let pair = [(p.kinds[0], p.sites[0]), (p.kinds[1], p.sites[1])];
            pair == [a, b] || pair == [b, a]
        })
    }
    pub fn lookup(&self, sim: &Simulation<'_>, key: Key) -> Option<&Product> {
        self.index(sim, key).map(|i| &self.products[i])
    }
}
