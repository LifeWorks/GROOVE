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
            && rows[0].fields.contains_key("onrate3dka")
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
    pub kernel: crate::PairKernel3D,
    pub off: f64,
    pub product: String,
}

impl PairRule {
    fn compile(row: Reaction, templates: &[Template], dt: f64) -> Result<Self> {
        let invalid = || format!("unsupported reaction {}", row.expression);
        let (left, product) = row.expression.split_once("<->").ok_or_else(invalid)?;
        let (a, b) = left.split_once('+').ok_or_else(invalid)?;
        if templates.len() != 2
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
                "expected two isotropic single-site points without states or rotation".into(),
            );
        }
        let bound = |s: &str| s.replace(')', "!1)");
        if Pattern::parse(a, templates)?.kind == Pattern::parse(b, templates)?.kind
            || product != format!("{}.{}", bound(a), bound(b))
        {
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
        let mut number =
            |key: &str| nonnegative(&fields.remove(key).ok_or_else(|| format!("missing {key}"))?);
        let sigma = number("sigma")?;
        let rate = number("onrate3dka")?;
        let off = probability(number("offratekb")?, dt);
        remaining(&fields)?;
        let diffusion = templates[0].d[0] + templates[1].d[0];
        let kernel = crate::PairKernel3D::new(diffusion, dt, sigma, rate)?;
        Ok(Self {
            kernel,
            off,
            product: product.to_string(),
        })
    }
}
