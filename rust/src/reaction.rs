//! Compile site and state names to indices once, before initializing particles.
use crate::{
    input::{nonnegative, remaining, Fields, Reaction, Template},
    simulation::Particle,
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
    pub pair: Option<PairRules>,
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
        let reversible = |row: &Reaction| {
            row.expression.contains("<->")
                && (row.fields.contains_key("onrate3dka")
                    || row.fields.contains_key("onrate3dmacro"))
        };
        if rows.first().is_some_and(reversible) && (rows.iter().all(reversible) || rows.len() == 2)
        {
            let mut rows = rows;
            let change = if rows.len() == 2 && !reversible(&rows[1]) {
                rows.pop()
            } else {
                None
            };
            rules.pair = Some(PairRules::compile(rows, change, templates, dt)?);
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

/// A labeled state transition that can occur only on dissociation.
#[derive(Debug)]
pub(crate) struct Coupling {
    pub source: Pattern,
    pub target: usize,
    pub chance: f64,
}

impl Coupling {
    fn compile(
        mut row: Reaction,
        fields: &mut Fields,
        templates: &[Template],
        reactants: [Pattern; 2],
        release: &mut f64,
    ) -> Result<Self> {
        let label = fields
            .remove("coupledrxnlabel")
            .ok_or("missing coupledRxnLabel")?;
        if row.fields.remove("rxnlabel").as_ref() != Some(&label) {
            return Err(format!("no matching state change for {label}"));
        }
        if nonnegative(
            &row.fields
                .remove("rate")
                .ok_or("missing state-change rate")?,
        )? != 0.
        {
            return Err("coupled state change requires a zero independent rate".into());
        }
        remaining(&row.fields)?;
        let (from, to) = row
            .expression
            .split_once("->")
            .ok_or("missing state change")?;
        let source = Pattern::parse(from, templates)?;
        let product = Pattern::parse(to, templates)?;
        if !reactants.contains(&source)
            || source.kind != product.kind
            || source.site != product.site
            || source.state.is_none()
            || source == product
            || reactants[0].kind == reactants[1].kind
        {
            return Err("coupled transition must change one distinct reactant state".into());
        }
        let target = product.state.ok_or("missing coupled product state")?;
        let rate = nonnegative(&fields.remove("kcat").ok_or("missing kcat")?)?;
        *release += rate;
        if !release.is_finite() || *release <= 0. {
            return Err("invalid total release rate".into());
        }
        Ok(Self {
            source,
            target,
            chance: rate / *release,
        })
    }
}

// One site per point. An explicit state (index zero on stateless
// templates) makes the unordered lookup unambiguous even after restart.
type PairKey = [(usize, usize); 2];

fn canonical(mut key: PairKey) -> PairKey {
    if key[1] < key[0] {
        key.swap(0, 1);
    }
    key
}

#[derive(Debug)]
pub(crate) struct PairRules {
    pub entries: Vec<PairRule>,
    by_state: std::collections::BTreeMap<PairKey, usize>,
    pub max_radius: f64,
    pub cutoff: f64,
}

impl PairRules {
    fn compile(
        rows: Vec<Reaction>,
        mut change: Option<Reaction>,
        templates: &[Template],
        dt: f64,
    ) -> Result<Self> {
        if templates.iter().any(|t| {
            t.sites.len() != 1
                || t.sites[0].offset != [0.; 3]
                || t.d[0] <= 0.
                || t.d != [t.d[0]; 3]
                || t.dr != [0.; 3]
                || t.mass <= 0.
        }) {
            return Err("expected isotropic single-site point types without rotation".into());
        }
        let mut rules = Self {
            entries: Vec::new(),
            by_state: Default::default(),
            max_radius: 0.,
            cutoff: 0.,
        };
        for row in rows {
            let line = row.line;
            let rule = PairRule::compile(row, change.take(), templates, dt)
                .map_err(|e| format!("reaction line {line}: {e}"))?;
            let key = canonical(rule.reactants.map(|p| (p.kind, p.state.unwrap_or(0))));
            if rules.by_state.insert(key, rules.entries.len()).is_some() {
                return Err(format!("reaction line {line}: ambiguous point pair"));
            }
            rules.max_radius = rules.max_radius.max(rule.kernel.radius());
            rules.cutoff = rules.cutoff.max(rule.kernel.cutoff());
            rules.entries.push(rule);
        }
        Ok(rules)
    }

    pub fn index(&self, a: &Particle, b: &Particle) -> Option<usize> {
        let key = canonical([(a.kind, a.states[0]), (b.kind, b.states[0])]);
        self.by_state.get(&key).copied()
    }

    pub fn lookup(&self, a: &Particle, b: &Particle) -> Option<&PairRule> {
        self.index(a, b).map(|i| &self.entries[i])
    }
}

#[derive(Debug)]
pub(crate) struct PairRule {
    pub reactants: [Pattern; 2],
    pub coupling: Option<Coupling>,
    pub kernel: crate::PairKernel3D,
    pub off: f64,
    pub product: String,
}

impl PairRule {
    fn compile(
        row: Reaction,
        change: Option<Reaction>,
        templates: &[Template],
        dt: f64,
    ) -> Result<Self> {
        let invalid = || format!("unsupported reaction {}", row.expression);
        let (left, product) = row.expression.split_once("<->").ok_or_else(invalid)?;
        let (a, b) = left.split_once('+').ok_or_else(invalid)?;
        let bound = |s: &str| s.replace(')', "!1)");
        let reactants = [Pattern::parse(a, templates)?, Pattern::parse(b, templates)?];
        let kinds = reactants.map(|p| p.kind);
        for p in reactants {
            if !templates[p.kind].sites[p.site].states.is_empty() && p.state.is_none() {
                return Err("stateful point reactants require an explicit state".into());
            }
        }
        let symmetric = kinds[0] == kinds[1];
        if (symmetric && reactants[0] != reactants[1])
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
        let macro_rates = fields.contains_key("onrate3dmacro");
        let mut number =
            |key: &str| nonnegative(&fields.remove(key).ok_or_else(|| format!("missing {key}"))?);
        let sigma = number("sigma")?;
        let diffusion = templates[kinds[0]].d[0] + templates[kinds[1]].d[0];
        // Symmetric reactions double the intrinsic rate in the radial kernel.
        // Applying the factor before the macro conversion cancels the half
        // in the C++ parser and gives the same release rate.
        let factor = if symmetric { 2. } else { 1. };
        let (rate, mut release) = if macro_rates {
            let on = number("onrate3dmacro")?;
            let effective = if on <= 1e-15 { 0. } else { on * factor };
            intrinsic_rates(effective, number("offratemacro")?, sigma, diffusion)?
        } else {
            (factor * number("onrate3dka")?, number("offratekb")?)
        };
        let coupling = match change {
            Some(_) if macro_rates => return Err("coupling requires intrinsic rates".into()),
            Some(row) => Some(Coupling::compile(
                row,
                &mut fields,
                templates,
                reactants,
                &mut release,
            )?),
            None => None,
        };
        remaining(&fields)?;
        let off = probability(release, dt);
        let kernel = crate::PairKernel3D::new(diffusion, dt, sigma, rate)?;
        Ok(Self {
            reactants,
            coupling,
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
