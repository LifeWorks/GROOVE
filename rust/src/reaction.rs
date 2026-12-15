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
