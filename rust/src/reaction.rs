//! Compile site and state names to indices once, before initializing particles.
use crate::{
    input::{nonnegative, remaining, Reaction, Template},
    Result,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Pattern {
    pub kind: usize,
    pub site: usize,
    pub state: Option<usize>,
}
impl Pattern {
    fn parse(text: &str, templates: &[Template]) -> Result<Self> {
        let (name, site) = text
            .strip_suffix(')')
            .and_then(|s| s.split_once('('))
            .ok_or_else(|| format!("expected Name(site), got {text}"))?;
        let kind = templates
            .iter()
            .position(|t| t.name == name)
            .ok_or_else(|| format!("unknown molecule {name}"))?;
        let (site, state) = site
            .split_once('~')
            .map_or((site, None), |(a, b)| (a, Some(b)));
        let sites = &templates[kind].sites;
        let site = sites
            .iter()
            .position(|s| s.name == site)
            .ok_or_else(|| format!("unknown site {name}({site})"))?;
        let state = state
            .map(|s| {
                sites[site]
                    .states
                    .iter()
                    .position(|x| x == s)
                    .ok_or_else(|| format!("unknown state {s}"))
            })
            .transpose()?;
        Ok(Self { kind, site, state })
    }
}
#[derive(Default, Debug)]
pub(crate) struct Rules {
    pub pair: Option<PairRule>,
    pub sources: Vec<(Pattern, f64)>,
    pub removal: Vec<(Pattern, f64)>,
    pub changes: Vec<(Pattern, usize, f64)>,
}
fn probability(rate: f64, dt: f64) -> f64 {
    -(-rate * dt * 1e-6).exp_m1()
}

impl Rules {
    pub fn compile(
        rows: Vec<Reaction>,
        templates: &[Template],
        dt: f64,
        volume: f64,
    ) -> Result<Self> {
        let mut rules = Self::default();
        if rows.len() == 1
            && rows[0].expression.contains("<->")
            && (rows[0].fields.contains_key("onrate3dka")
                || rows[0].fields.contains_key("onrate3dmacro"))
        {
            let row = rows.into_iter().next().unwrap();
            let line = row.line;
            rules.pair = Some(
                PairRule::compile(row, templates, dt)
                    .map_err(|e| format!("reaction line {line}: {e}"))?,
            );
            return Ok(rules);
        }
        for row in rows {
            let line = row.line;
            rules
                .add(row, templates, dt, volume)
                .map_err(|e| format!("reaction line {line}: {e}"))?;
        }
        Ok(rules)
    }
    fn add(&mut self, row: Reaction, templates: &[Template], dt: f64, volume: f64) -> Result<()> {
        let expr = row.expression;
        if expr.contains(['+', '!', '.', ',', '<']) {
            return Err(format!("unsupported reaction {expr}"));
        }
        let (left, right) = expr
            .split_once("->")
            .ok_or_else(|| format!("unsupported reaction {expr}"))?;
        let mut fields = row.fields;
        let rate = nonnegative(
            &fields
                .remove("rate")
                .or_else(|| fields.remove("onrate3dka"))
                .ok_or("missing rate")?,
        )?;
        let p = probability(rate, dt);
        if left.eq_ignore_ascii_case("NULL") {
            let to = Pattern::parse(right, templates)?;
            if let Some(s) = fields.remove("sigma") {
                nonnegative(&s)?;
            }
            let mean = 0.6022 * volume * rate * dt * 1e-6;
            if !mean.is_finite() || mean > 1e7 {
                return Err("excessive source intensity per step".into());
            }
            self.sources.push((to, mean));
        } else {
            let from = Pattern::parse(left, templates)?;
            if right.eq_ignore_ascii_case("NULL") {
                self.removal.push((from, p));
            } else {
                let to = Pattern::parse(right, templates)?;
                if from.kind != to.kind
                    || from.site != to.site
                    || from.state.is_none()
                    || from == to
                {
                    return Err(format!("expected a state change, got {expr}"));
                }
                if self.changes.iter().any(|(a, _, _)| *a == from) {
                    return Err(format!("competing state changes for {left}"));
                }
                self.changes
                    .push((from, to.state.ok_or("missing product state")?, p));
            }
        }
        remaining(&fields)
    }
}

#[derive(Debug)]
pub(crate) struct PairRule {
    pub kinds: [usize; 2],
    pub kernel: crate::PairKernel3D,
    pub off: f64,
    pub product: String,
}

impl PairRule {
    pub fn compatible(&self, a: usize, b: usize) -> bool {
        self.kinds == [a, b] || self.kinds == [b, a]
    }

    fn compile(row: Reaction, templates: &[Template], dt: f64) -> Result<Self> {
        let invalid = || format!("unsupported reaction {}", row.expression);
        let (left, product) = row.expression.split_once("<->").ok_or_else(invalid)?;
        let (a, b) = left.split_once('+').ok_or_else(invalid)?;
        if !(1..=2).contains(&templates.len())
            || templates.iter().any(|t| {
                t.sites.len() != 1
                    || !t.sites[0].states.is_empty()
                    || t.sites[0].offset != [0.; 3]
                    || t.d[0] <= 0.
                    || t.d != [t.d[0]; 3]
                    || t.dr != [0.; 3]
                    || t.mass <= 0.
            })
        {
            return Err(
                "expected one or two isotropic single-site point types without states or rotation"
                    .into(),
            );
        }
        let bound = |s: &str| s.replace(')', "!1)");
        let kinds = [
            Pattern::parse(a, templates)?.kind,
            Pattern::parse(b, templates)?.kind,
        ];
        let symmetric = kinds[0] == kinds[1];
        if symmetric != (templates.len() == 1) || product != format!("{}.{}", bound(a), bound(b)) {
            return Err(invalid());
        }
        let mut fields = row.fields;
        for (key, expected) in [
            ("norm1", "[0,0,1]"),
            ("norm2", "[0,0,1]"),
            ("assocangles", "[nan,nan,nan,nan,nan]"),
        ] {
            if let Some(v) = fields.remove(key) {
                if !v
                    .split_whitespace()
                    .collect::<String>()
                    .eq_ignore_ascii_case(expected)
                {
                    return Err(format!("unsupported pair orientation {key}"));
                }
            }
        }
        // One site per particle precludes any intra-component association.
        if let Some(v) = fields.remove("bindradsamecom") {
            nonnegative(&v)?;
        }
        let macro_rates = fields.contains_key("onrate3dmacro");
        let mut number =
            |key: &str| nonnegative(&fields.remove(key).ok_or_else(|| format!("missing {key}"))?);
        let sigma = number("sigma")?;
        let diffusion = templates[kinds[0]].d[0] + templates[kinds[1]].d[0];
        // Symmetric reactions double the intrinsic rate in the radial kernel.
        // Applying the factor before the macro conversion cancels the half
        // in the C++ parser and gives the same release rate.
        let factor = if symmetric { 2. } else { 1. };
        let (rate, release) = if macro_rates {
            let on = number("onrate3dmacro")?;
            let effective = if on <= 1e-15 { 0. } else { on * factor };
            intrinsic_rates(effective, number("offratemacro")?, sigma, diffusion)?
        } else {
            (factor * number("onrate3dka")?, number("offratekb")?)
        };
        remaining(&fields)?;
        let off = probability(release, dt);
        let kernel = crate::PairKernel3D::new(diffusion, dt, sigma, rate)?;
        Ok(Self {
            kinds,
            kernel,
            off,
            product: product.to_string(),
        })
    }
}

// Effective rates for isotropic 3D point pairs. The forward and reverse conversion
// constants differ in src/parser/parse_reaction.cpp at 8159fc9.
fn intrinsic_rates(on: f64, off: f64, sigma: f64, diffusion: f64) -> Result<(f64, f64)> {
    if on <= 1e-15 {
        return Ok((0., off));
    }
    let kd = 4. * std::f64::consts::PI * sigma * diffusion;
    let effective = on / 0.602214076;
    if effective >= kd {
        return Err("onRate3DMacro must be below the 3D diffusion limit".into());
    }
    let rate = (effective.recip() - kd.recip()).recip();
    let release = off * rate * 0.602214706 / on;
    if !rate.is_finite() || rate <= 0. || !release.is_finite() || (off > 0. && release == 0.) {
        return Err("unrepresentable converted 3D rates".into());
    }
    Ok((rate, release))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cpp_macro_rates() {
        // DATA/restart.dat in the serial macro fixture, rate rows 102 and 128.
        let (rate, off) = intrinsic_rates(300., 50., 2., 40.).unwrap();
        assert!((rate - 987.4964590634643).abs() < 1e-12);
        assert!((off - 99.11414829515753).abs() < 1e-12);
        assert_eq!(intrinsic_rates(1e-15, 25., 2., 40.).unwrap(), (0., 25.));
        assert!(intrinsic_rates(606., 25., 2., 40.).is_err());
        assert!(intrinsic_rates(300., f64::MAX, 2., 40.).is_err());
    }
}
