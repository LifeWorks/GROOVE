//! Compile site and state names to indices once, before initializing particles.
use crate::{
    input::{association_angles, nonnegative, normal, remaining, Fields, Reaction, Template},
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
    pub(crate) fn parse(text: &str, templates: &[Template]) -> Result<Self> {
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
    // Keep the original rates and declaration order for serial restart
    // export. Per-step probabilities cannot be inverted after saturation.
    pub population_rows: Vec<PopulationRow>,
    // Whole free body in template order. Omitted state labels on a
    // source select the initial state, on a sink they accept any state.
    pub body_births: std::collections::BTreeMap<usize, Vec<usize>>,
    // Removal rules draw in declaration order. Index the site mask by
    // template so it cannot be applied to a different body width.
    pub body_sinks: std::collections::BTreeMap<usize, Vec<Option<usize>>>,
    // Strong titration uses the initial number of copies as a free-monomer
    // target. Keep these declarations distinct from physical rates of zero.
    pub target_sources: std::collections::BTreeSet<usize>,
    pub target_sinks: std::collections::BTreeSet<usize>,
    pub pair: Option<PairRules>,
    // Parent-dependent births do not require a contact channel. Their
    // positions depend on the parent's pre-motion center.
    pub parents: PopulationRules,
    pub sources: Vec<(Pattern, f64)>,
    pub removal: Vec<(Pattern, f64)>,
    pub changes: Vec<StateChange>,
}
#[derive(Debug)]
pub(crate) struct StateChange {
    pub line: usize,
    pub label: Option<String>,
    pub observable: Option<String>,
    pub from: Pattern,
    pub to: usize,
    // The first declaration owns the serial reaction and observable IDs.
    pub rates: Vec<StateRate>,
}

#[derive(Debug)]
pub(crate) struct StateRate {
    pub conditions: Vec<Pattern>,
    pub rate: f64,
    pub probability: f64,
}

impl StateChange {
    // A rule can mention unchanged sites as conditions. Resolve the site
    // names on each side separately so product order has no significance.
    fn compile(
        left: &str,
        right: &str,
        templates: &[Template],
        rate: f64,
        dt: f64,
    ) -> Result<Self> {
        let parse = |text: &str| -> Result<Vec<Pattern>> {
            let (name, body) = text
                .strip_suffix(')')
                .and_then(|t| t.split_once('('))
                .ok_or("expected a molecule with explicit site states")?;
            let mut sites = body
                .split(',')
                .map(|s| {
                    let p = Pattern::parse(&format!("{name}({s})"), templates)?;
                    if p.state.is_none() {
                        return Err("missing state in state change".into());
                    }
                    Ok(p)
                })
                .collect::<Result<Vec<_>>>()?;
            sites.sort_unstable_by_key(|p| p.site);
            if sites.windows(2).any(|p| p[0].site == p[1].site) {
                return Err("duplicate site in state change".into());
            }
            Ok(sites)
        };
        let mut conditions = parse(left)?;
        let products = parse(right)?;
        if conditions.len() != products.len()
            || conditions
                .iter()
                .zip(&products)
                .any(|(a, b)| (a.kind, a.site) != (b.kind, b.site))
        {
            return Err("state change must preserve molecule type and sites".into());
        }
        let mut changed = conditions
            .iter()
            .zip(&products)
            .enumerate()
            .filter_map(|(i, (a, b))| (a != b).then_some(i));
        let index = changed.next().ok_or("expected a state change")?;
        if changed.next().is_some() {
            return Err("expected exactly one changed site".into());
        }
        let from = conditions.remove(index);
        Ok(Self {
            from,
            line: 0,
            label: None,
            observable: None,
            to: products[index].state.unwrap(),
            rates: vec![StateRate {
                conditions,
                rate,
                probability: probability(rate, dt),
            }],
        })
    }
}

impl StateRate {
    fn overlaps(&self, other: &Self) -> bool {
        !self.conditions.iter().any(|a| {
            other
                .conditions
                .iter()
                .any(|b| a.site == b.site && a.state != b.state)
        })
    }
}

#[derive(Debug)]
pub(crate) struct PopulationRow {
    pub line: usize,
    pub observable: Option<String>,
    pub kind: usize,
    pub state: Option<usize>,
    pub rate: f64,
    pub source_radius: Option<f64>,
}

fn source_mean(volume: f64, rate: f64, dt: f64) -> Result<f64> {
    let mean = 0.6022 * volume * rate * dt * 1e-6;
    if !mean.is_finite() || mean > 1e7 {
        return Err("excessive source intensity per step".into());
    }
    Ok(mean)
}

fn probability(rate: f64, dt: f64) -> f64 {
    -(-rate * dt * 1e-6).exp_m1()
}

fn take_observable(fields: &mut Fields, kind: &str) -> Result<Option<String>> {
    let value = fields.remove("observelabel");
    if value
        .as_deref()
        .is_some_and(|s| s.is_empty() || s.contains([',', '#']) || s.contains(char::is_whitespace))
    {
        return Err(format!("invalid {kind} observable label"));
    }
    Ok(value)
}

// rxnLabel names a declaration. Only coupledRxnLabel makes it an action
// on release, and only observeLabel requests a counter.
fn check_labels<'a>(rows: impl IntoIterator<Item = &'a Reaction>) -> Result<()> {
    let mut seen = std::collections::BTreeSet::new();
    for row in rows {
        if let Some(label) = row.fields.get("rxnlabel") {
            if label.is_empty() || label.contains(['#', ',']) || label.contains(char::is_whitespace)
            {
                return Err(format!(
                    "reaction line {}: invalid reaction label",
                    row.line
                ));
            }
            if !seen.insert(label) {
                return Err(format!(
                    "reaction line {}: duplicate reaction label",
                    row.line
                ));
            }
        }
    }
    Ok(())
}

impl Reaction {
    pub(crate) fn is_free_change(&self) -> bool {
        !self.expression.contains('+')
            && self.expression.split_once("->").is_some_and(|(from, to)| {
                !from.eq_ignore_ascii_case("NULL") && !to.eq_ignore_ascii_case("NULL")
            })
    }

    pub(crate) fn is_pair(&self) -> bool {
        self.expression
            .split_once("->")
            .is_some_and(|(left, right)| {
                left.ends_with('<')
                    || (left.contains('+') && (right.contains('+') || right.contains("!1)")))
            })
            && (self.fields.contains_key("onrate3dka") || self.fields.contains_key("onrate3dmacro"))
    }
}

impl Rules {
    pub(crate) fn compile_points(
        rows: Vec<Reaction>,
        templates: &[Template],
        dt: f64,
        volume: f64,
        optimized: bool,
    ) -> Result<Self> {
        if !rows.iter().any(Reaction::is_pair) {
            return Self::compile(rows, templates, dt, volume);
        }
        let (pairs, others) = rows.into_iter().partition(Reaction::is_pair);
        Ok(Self {
            pair: Some(PairRules::compile(
                pairs, others, templates, dt, volume, optimized,
            )?),
            ..Self::default()
        })
    }

    pub fn compile(
        rows: Vec<Reaction>,
        templates: &[Template],
        dt: f64,
        volume: f64,
    ) -> Result<Self> {
        Self::compile_with_wall(rows, templates, dt, volume, None)
    }

    pub(crate) fn compile_with_wall(
        rows: Vec<Reaction>,
        templates: &[Template],
        dt: f64,
        volume: f64,
        wall: Option<&crate::compartment::Compartment>,
    ) -> Result<Self> {
        let mut rules = Self::default();
        if rows.iter().any(Reaction::is_pair) {
            return Self::compile_points(rows, templates, dt, volume, false);
        }
        check_labels(&rows)?;
        for row in rows {
            let line = row.line;
            rules
                .add(row, templates, dt, volume, wall)
                .map_err(|e| format!("reaction line {line}: {e}"))?;
        }
        Ok(rules)
    }
    // Preserve the order of declarations even when sampling groups rows
    // by creation, removal and parent-dependent creation.
    pub(crate) fn population_observations(
        &self,
    ) -> impl Iterator<Item = (usize, &str, usize, bool)> {
        self.population_rows
            .iter()
            .filter_map(|r| {
                Some((
                    r.line,
                    r.observable.as_deref()?,
                    r.kind,
                    r.source_radius.is_some(),
                ))
            })
            .chain(
                self.parents
                    .serial
                    .iter()
                    .chain(self.pair.iter().flat_map(|p| &p.population.serial))
                    .filter_map(|r| {
                        Some((
                            r.line,
                            r.observable.as_deref()?,
                            r.child.unwrap_or_else(|| r.parents[0]).kind,
                            r.child.is_some(),
                        ))
                    }),
            )
    }

    // Coupled changes can also fire independently while their source
    // is free. Both paths increment the same declaration's counter.
    pub(crate) fn state_observations(&self) -> impl Iterator<Item = (usize, &str, usize, bool)> {
        self.changes
            .iter()
            .filter_map(|c| Some((c.line, c.observable.as_deref()?, c.from.kind, c.to == 0)))
            .chain(
                self.pair
                    .iter()
                    .flat_map(PairRules::free_actions)
                    .filter_map(|c| {
                        let ReleaseAction::Change(to) = c.action else {
                            return None;
                        };
                        Some((c.line, c.observable.as_deref()?, c.source.kind, to == 0))
                    }),
            )
    }

    pub(crate) fn observes_population(&self) -> bool {
        self.population_observations().next().is_some()
    }

    // Independent birth and removal models can also observe a state
    // transition without observing any population channel.
    pub(crate) fn independent_variable_counts(&self) -> bool {
        self.pair.is_none()
            && (self.observes_population()
                || ((!self.population_rows.is_empty() || self.parents.active())
                    && self.state_observations().next().is_some()))
    }

    fn add(
        &mut self,
        mut row: Reaction,
        templates: &[Template],
        dt: f64,
        volume: f64,
        wall: Option<&crate::compartment::Compartment>,
    ) -> Result<()> {
        let observable = take_observable(&mut row.fields, "state")?;
        if let Some((left, right)) = row.expression.split_once("->") {
            if right.contains('+') && !left.contains(['<', '!', '.', '+']) {
                if templates.iter().any(|t| {
                    t.sites.len() != 1
                        || !t.numerics.same_point(t.sites[0].offset, [0.; 3])
                        || t.planar
                        || t.fiber
                        || t.implicit
                }) {
                    return Err("parent creation requires centered bulk points".into());
                }
                self.parents.add(&row, templates, dt, volume, observable)?;
                return Ok(());
            }
        }
        let expr = row.expression;
        if expr.contains(['+', '!', '.', '<']) {
            return Err(format!("unsupported reaction {expr}"));
        }
        let (left, right) = expr
            .split_once("->")
            .ok_or_else(|| format!("unsupported reaction {expr}"))?;
        let mut fields = row.fields;
        let label = fields.remove("rxnlabel");
        let value = fields
            .remove("rate")
            .or_else(|| fields.remove("onrate3dka"))
            .ok_or("missing rate")?;
        let rate = crate::input::finite(&value)?;
        let target = rate == -1.
            && (left.eq_ignore_ascii_case("NULL") || right.eq_ignore_ascii_case("NULL"));
        if rate < 0. && !target {
            return Err(format!("negative value {value}"));
        }
        let physical_rate = if target { 0. } else { rate };
        let p = probability(physical_rate, dt);
        if left.eq_ignore_ascii_case("NULL") {
            let to = Pattern::parse(right, templates)?;
            let radius = fields
                .remove("sigma")
                .map(|s| nonnegative(&s))
                .transpose()?
                .unwrap_or(1.);
            self.population_rows.push(PopulationRow {
                line: row.line,
                observable,
                kind: to.kind,
                state: to.state,
                rate,
                source_radius: Some(radius),
            });
            if target {
                self.target_sources.insert(to.kind);
            }
            let volume = wall.map_or(volume, |c| c.volume(to.kind, volume));
            self.sources
                .push((to, source_mean(volume, physical_rate, dt)?));
        } else if right.eq_ignore_ascii_case("NULL") {
            let from = Pattern::parse(left, templates)?;
            if target {
                self.target_sinks.insert(from.kind);
            }
            self.removal.push((from, p));
            self.population_rows.push(PopulationRow {
                line: row.line,
                observable,
                kind: from.kind,
                state: from.state,
                rate,
                source_radius: None,
            });
        } else {
            let mut change = StateChange::compile(left, right, templates, rate, dt)?;
            change.line = row.line;
            change.label = label;
            change.observable = observable;
            let rate = &change.rates[0];
            let mut group = None;
            for (i, prev) in self
                .changes
                .iter()
                .enumerate()
                .filter(|(_, c)| c.from == change.from)
            {
                // Preserve disjoint native-only target choices. A C++ group
                // has one product, label and observation, even after edits.
                let compatible = prev.to == change.to
                    && (change.observable.is_none() || prev.observable == change.observable)
                    && (change.label.is_none() || prev.label == change.label);
                if prev
                    .rates
                    .iter()
                    .any(|r| r.conditions == rate.conditions || !compatible && r.overlaps(rate))
                {
                    return Err(format!("competing state changes for {left}"));
                }
                if compatible {
                    group = Some(i);
                }
            }
            if let Some(i) = group {
                self.changes[i].rates.extend(change.rates);
            } else {
                self.changes.push(change);
            }
        }
        remaining(&fields)
    }
}

#[derive(Debug)]
pub(crate) enum ReleaseAction {
    Change(usize),
    Remove,
}

/// A free point change or a labeled event sampled on dissociation.
#[derive(Debug)]
pub(crate) struct Coupling {
    pub label: String,
    pub observable: Option<String>,
    pub line: usize,
    pub free_rate: f64,
    pub source: Pattern,
    pub action: ReleaseAction,
    pub chance: f64,
    pub free_probability: f64,
}

impl Coupling {
    pub(crate) fn compile(
        mut row: Reaction,
        fields: &mut Fields,
        templates: &[Template],
        reactants: [Pattern; 2],
        release: &mut f64,
        dt: f64,
    ) -> Result<Self> {
        let label = fields
            .remove("coupledrxnlabel")
            .ok_or("missing coupledRxnLabel")?;
        if row.fields.remove("rxnlabel").as_ref() != Some(&label) {
            return Err(format!("no matching state change for {label}"));
        }
        let mut change = Self::declaration(row, label, templates, dt)?;
        if !reactants.contains(&change.source) || reactants[0] == reactants[1] {
            return Err("coupled transition must select a distinct reactant".into());
        }
        let rate = nonnegative(&fields.remove("kcat").ok_or("missing kcat")?)?;
        *release += rate;
        if !release.is_finite() || *release <= 0. {
            return Err("invalid total release rate".into());
        }
        change.chance = rate / *release;
        Ok(change)
    }

    fn declaration(
        mut row: Reaction,
        label: String,
        templates: &[Template],
        dt: f64,
    ) -> Result<Self> {
        let observable = take_observable(&mut row.fields, "point state")?;
        let independent = nonnegative(&row.fields.remove("rate").ok_or("missing rate")?)?;
        remaining(&row.fields)?;
        let (from, to) = row
            .expression
            .split_once("->")
            .ok_or("missing coupled reaction")?;
        let source = Pattern::parse(from, templates)?;
        let action = if to.eq_ignore_ascii_case("NULL") {
            ReleaseAction::Remove
        } else {
            let product = Pattern::parse(to, templates)?;
            if source.kind != product.kind
                || source.site != product.site
                || source.state.is_none()
                || source == product
            {
                return Err("expected a change on the same site".into());
            }
            ReleaseAction::Change(product.state.ok_or("missing coupled product state")?)
        };
        Ok(Self {
            line: row.line,
            label,
            observable,
            free_rate: independent,
            source,
            action,
            chance: 0.,
            free_probability: probability(independent, dt),
        })
    }
}

#[derive(Debug)]
pub(crate) enum Parent {
    Free(Pattern),
    Bound(PairKey),
}

#[derive(Debug)]
pub(crate) struct Birth {
    pub parent: Parent,
    pub child: Pattern,
    pub probability: f64,
    pub radius: f64,
}

#[derive(Debug)]
pub(crate) struct EditRecord {
    pub line: usize,
    pub observable: Option<String>,
    pub parents: Vec<Pattern>,
    pub child: Option<Pattern>,
    pub radius: f64,
    pub rate: f64,
}

#[derive(Debug, Default)]
pub(crate) struct PopulationRules {
    // Preserve declaration order and original rates. The sampling tables
    // below group channels by operation and canonicalize bound parents.
    pub serial: Vec<EditRecord>,
    pub births: Vec<Birth>,
    // A free source has no parent to freeze or use as a placement origin.
    pub sources: Vec<(Pattern, f64)>,
    pub deaths: Vec<(Pattern, f64)>,
}

impl PopulationRules {
    pub fn active(&self) -> bool {
        self.has_births() || !self.deaths.is_empty()
    }

    pub fn has_births(&self) -> bool {
        !self.births.is_empty() || !self.sources.is_empty()
    }

    pub fn can_create(&self, kind: usize) -> bool {
        self.births.iter().any(|b| b.child.kind == kind)
            || self.sources.iter().any(|(p, _)| p.kind == kind)
    }

    fn add(
        &mut self,
        row: &Reaction,
        templates: &[Template],
        dt: f64,
        volume: f64,
        observable: Option<String>,
    ) -> Result<()> {
        let (left, right) = row
            .expression
            .split_once("->")
            .ok_or("missing population rule")?;
        let mut fields = row.fields.clone();
        let source = left.eq_ignore_ascii_case("NULL");
        let sink = right.eq_ignore_ascii_case("NULL");
        let value = fields
            .remove("rate")
            .or_else(|| source.then(|| fields.remove("onrate3dka")).flatten())
            .ok_or("missing rate")?;
        let rate = crate::input::finite(&value)?;
        if rate < 0. && !(rate == -1. && (source || sink)) {
            return Err(format!("negative value {value}"));
        }
        let p = probability(rate.max(0.), dt);
        let point = |s: &str| -> Result<Pattern> {
            let pattern = Pattern::parse(s, templates)?;
            if !templates[pattern.kind].sites[pattern.site]
                .states
                .is_empty()
                && pattern.state.is_none()
            {
                return Err("population rules require explicit states".into());
            }
            Ok(pattern)
        };
        fields.remove("rxnlabel");
        if source {
            let child = Pattern::parse(right, templates)?;
            let radius = fields
                .remove("sigma")
                .map(|s| nonnegative(&s))
                .transpose()?
                .unwrap_or(1.);
            self.sources
                .push((child, source_mean(volume, rate.max(0.), dt)?));
            self.serial.push(EditRecord {
                line: row.line,
                observable,
                parents: vec![],
                child: Some(child),
                radius,
                rate,
            });
        } else if sink {
            let pattern = point(left)?;
            if self.deaths.iter().any(|(other, _)| *other == pattern) {
                return Err("duplicate removal".into());
            }
            self.serial.push(EditRecord {
                line: row.line,
                observable,
                parents: vec![pattern],
                child: None,
                radius: 1.,
                rate,
            });
            self.deaths.push((pattern, p));
        } else {
            let child = right
                .strip_prefix(left)
                .and_then(|r| r.strip_prefix('+'))
                .ok_or("creation must preserve its parent")?;
            let child = point(child)?;
            let radius = fields
                .remove("creationradius")
                .map(|s| nonnegative(&s))
                .transpose()?
                .unwrap_or(1.);
            let parent = if let Some((a, b)) = left.split_once('.') {
                let endpoint = |s: &str| -> Result<(usize, usize)> {
                    let plain = s.strip_suffix("!*)").ok_or("bound parent requires !*")?;
                    let pat = point(&format!("{plain})"))?;
                    Ok((pat.kind, pat.state.unwrap_or(0)))
                };
                Parent::Bound(canonical([endpoint(a)?, endpoint(b)?]))
            } else {
                Parent::Free(point(left)?)
            };
            let parents = left
                .split('.')
                .map(|s| point(&s.replace("!*", "")))
                .collect::<Result<Vec<_>>>()?;
            self.serial.push(EditRecord {
                line: row.line,
                observable,
                parents,
                child: Some(child),
                radius,
                rate,
            });
            self.births.push(Birth {
                parent,
                child,
                probability: p,
                radius,
            });
        }
        remaining(&fields)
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
    pub population: PopulationRules,
    pub entries: Vec<PairRule>,
    // Indexed by the number of planar endpoints of an actual bond.
    pub dimer_classes: [bool; 3],
    by_state: std::collections::BTreeMap<PairKey, usize>,
    // One site per point. Resolve a free change by (type, initial state).
    pub free_changes: std::collections::BTreeMap<(usize, usize), Coupling>,
    pub max_radius: f64,
    pub cutoff: f64,
    // The serial neighbor grid also averages immobile axes. It may
    // be narrower than the physical planar or axial encounter range.
    pub serial_width: f64,
}

impl PairRules {
    pub(crate) fn stationary(&self) -> bool {
        self.entries
            .first()
            .is_some_and(|p| matches!(p.kernel, crate::pair::Kernel::Stationary(_)))
    }

    pub(crate) fn multiple_dimer_classes(&self) -> bool {
        self.dimer_classes.iter().filter(|&&active| active).count() > 1
    }

    pub(crate) fn contact_switches(&self) -> bool {
        self.entries.iter().any(|r| r.state_product.is_some())
    }

    // A one-way conversion may leave no active contact for the current
    // states. If the changed site can recover its original state in the
    // next free-change pass, that same encounter can still be reweighted
    // once. A transition to a third state does not qualify.
    pub(crate) fn recovery_contact(&self, a: (usize, usize), b: (usize, usize)) -> Option<usize> {
        [(a, b), (b, a)].into_iter().find_map(|(site, partner)| {
            let change = self.free_changes.get(&site)?;
            let ReleaseAction::Change(back) = change.action else {
                return None;
            };
            let index = self.state_index((site.0, back), partner)?;
            let product = self.entries[index].state_product?;
            (product.kind == site.0 && product.state == Some(site.1)).then_some(index)
        })
    }

    // A checkpoint saves the endpoint states after conversion. The next
    // free reaction can make a one-way channel applicable again.
    pub(crate) fn history_channel(&self, a: (usize, usize), b: (usize, usize)) -> Option<usize> {
        self.state_index(a, b)
            .or_else(|| self.recovery_contact(a, b))
    }

    pub(crate) fn history_index(&self, a: &Particle, b: &Particle) -> Option<usize> {
        self.index(a, b)
            .or_else(|| self.recovery_contact((a.kind, a.states[0]), (b.kind, b.states[0])))
    }

    // A free encounter can belong to the previous state when the pair
    // just switched. The unchanged site identifies the facilitator.
    pub(crate) fn history_source(
        &self,
        a: &Particle,
        b: &Particle,
        e: crate::Encounter,
    ) -> Option<usize> {
        let current = self.history_index(a, b)?;
        let active = &self.entries[current];
        let matches = |r: &PairRule| match r.kernel {
            crate::pair::Kernel::Bulk(k) => e.kernel == Some(k),
            // A planar survivor has no 3D kernel. A conversion may
            // already have changed the active direction. Recover the
            // producing channel from the stored probability instead.
            crate::pair::Kernel::Surface(_) => {
                r.kernel.weighted(e.distance(), e.weight()).as_ref() == Ok(&e)
            }
            crate::pair::Kernel::Fiber(_) => e.kernel.is_none(),
            crate::pair::Kernel::Stationary(_) => false,
        };
        if matches(active) {
            return Some(current);
        }
        self.entries.iter().position(|r| {
            let Some(to) = r.state_product else {
                return false;
            };
            let (changed, partner) = if a.kind == to.kind { (a, b) } else { (b, a) };
            matches(r)
                && r.kernel.radius() == active.kernel.radius()
                && changed.matches(to)
                && r.reactants
                    .iter()
                    .any(|p| partner.matches(*p) && p.kind != to.kind)
        })
    }

    pub(crate) fn compile(
        rows: Vec<Reaction>,
        others: Vec<Reaction>,
        templates: &[Template],
        dt: f64,
        volume: f64,
        optimized: bool,
    ) -> Result<Self> {
        check_labels(rows.iter().chain(&others))?;
        let stationary = optimized
            && templates.iter().all(|t| {
                !t.fiber
                    && !t.planar
                    && !t.implicit
                    && t.d == [0.; 3]
                    && t.dr == [0.; 3]
                    && t.sites.iter().all(|s| s.offset == [0.; 3])
            });
        if templates.iter().any(|t| {
            t.sites.len() != 1
                || (t.fiber && t.sites[0].offset[1..] != [0.; 2])
                || (!t.fiber && !t.numerics.same_point(t.sites[0].offset, [0.; 3]))
                || (!stationary && t.d[0] <= 0.)
                || (!t.planar && !t.fiber && t.d != [t.d[0]; 3])
                || t.dr != [t.dr[0]; 3]
                || ((t.planar || t.fiber) && t.dr != [0.; 3])
                || t.mass <= 0.
        }) {
            return Err(
                "expected single sites centered or fixed along the promoter axis, with rotation only in bulk".into(),
            );
        }
        // A state change at release or on a free site keeps a centered
        // point on its original plane. Creation and removal also change
        // the planar population and need their own placement semantics.
        let planar = templates.iter().any(|t| t.planar);
        let mut labels = std::collections::BTreeMap::new();
        let mut free_changes = std::collections::BTreeMap::new();
        let mut population = PopulationRules::default();
        for mut row in others {
            // A parent creation is not a release action.
            let label = if row.expression.contains('+') {
                None
            } else {
                row.fields.get("rxnlabel").cloned()
            };
            if !row.is_free_change() {
                if planar {
                    return Err("planar point pairs require fixed populations".into());
                }
                let observable = take_observable(&mut row.fields, "population")?;
                population
                    .add(&row, templates, dt, volume, observable)
                    .map_err(|e| format!("reaction line {}: {e}", row.line))?;
            } else {
                // A declared free change exists even when no binding
                // references it. Resolve product-specific release rates
                // later, without duplicating the per-particle visit.
                let mut free = row.clone();
                let name = free
                    .fields
                    .remove("rxnlabel")
                    .unwrap_or_else(|| "nonspecified".into());
                let line = row.line;
                let change = Coupling::declaration(free, name, templates, dt)
                    .map_err(|e| format!("reaction line {line}: {e}"))?;
                let key = (
                    change.source.kind,
                    change.source.state.ok_or("missing source state")?,
                );
                if free_changes.insert(key, change).is_some() {
                    return Err(format!("reaction line {line}: ambiguous free state change"));
                }
            }
            if let Some(label) = label {
                labels.insert(label, row);
            }
        }
        let mut rules = Self {
            population,
            entries: Vec::new(),
            dimer_classes: [false; 3],
            by_state: Default::default(),
            free_changes,
            max_radius: 0.,
            cutoff: 0.,
            serial_width: 0.,
        };
        let mut directions = Vec::new();
        for row in rows {
            PairRule::directions(row, &mut directions)?;
        }
        let mut referenced = std::collections::BTreeSet::new();
        for (row, reverse_switch) in directions {
            let line = row.line;
            let change = row
                .fields
                .get("coupledrxnlabel")
                .map(|label| {
                    let (name, change) = labels.get_key_value(label).ok_or_else(|| {
                        format!(
                            "reaction line {line}: no matching state change or removal for {label}"
                        )
                    })?;
                    referenced.insert(name);
                    Ok::<_, String>(change.clone())
                })
                .transpose()?;
            let mut rule =
                PairRule::compile(row, change, templates, dt, reverse_switch, &rules.entries)
                    .map_err(|e| format!("reaction line {line}: {e}"))?;
            if rule.state_product.is_none() {
                rules.dimer_classes[rule.dimer_class(templates)] = true;
            }
            if let Some(change) = &mut rule.coupling {
                if let ReleaseAction::Remove = change.action {
                    change.observable = rules
                        .population
                        .serial
                        .iter()
                        .find(|r| r.line == change.line)
                        .and_then(|r| r.observable.clone());
                }
            }
            let key = canonical(rule.reactants.map(|p| (p.kind, p.state.unwrap_or(0))));
            if rules.by_state.insert(key, rules.entries.len()).is_some() {
                return Err(format!("reaction line {line}: ambiguous point pair"));
            }
            rules.max_radius = rules.max_radius.max(rule.kernel.radius());
            rules.cutoff = rules.cutoff.max(rule.kernel.cutoff());
            let width = match &rule.kernel {
                crate::pair::Kernel::Bulk(k) => k.cutoff(),
                _ => {
                    // set_rMaxLimit.cpp uses the mean relative mobility
                    // on the three axes, independent of encounter type.
                    let [a, b] = rule.reactants.map(|p| templates[p.kind].d);
                    let d: f64 = (0..3).map(|i| (1. / 3.) * (a[i] + b[i])).sum();
                    3. * (6. * d * dt).sqrt() + rule.kernel.radius()
                }
            };
            rules.serial_width = rules.serial_width.max(width);
            rules.entries.push(rule);
        }
        if labels.iter().any(|(label, row)| {
            !referenced.contains(label) && row.expression.to_ascii_lowercase().ends_with("->null")
        }) {
            return Err("unreferenced reaction label".into());
        }
        if stationary
            && (!rules.free_changes.is_empty()
                || rules.contact_switches()
                || rules.entries.iter().any(|e| e.coupling.is_some())
                || !rules.population.births.is_empty()
                || !rules.population.deaths.is_empty())
        {
            return Err(
                "stationary point placement requires only free sources and pair exclusions".into(),
            );
        }
        for rule in &rules.population.births {
            if let Parent::Bound(key) = rule.parent {
                if rules
                    .by_state
                    .get(&key)
                    .is_none_or(|&i| rules.entries[i].state_product.is_some())
                {
                    return Err("unknown bound parent".into());
                }
            }
        }
        Ok(rules)
    }

    fn free_actions(&self) -> impl Iterator<Item = &Coupling> {
        self.free_changes.values()
    }

    pub(crate) fn serial_changes(&self) -> Vec<&Coupling> {
        let mut changes: Vec<_> = self.free_actions().collect();
        changes.sort_by_key(|c| c.line);
        changes
    }
    pub fn matches_parent(&self, parent: &Parent, a: &Particle, b: &Particle) -> bool {
        matches!(parent, Parent::Bound(key) if self.by_state.get(key).copied()==self.index(a,b))
    }

    pub(crate) fn state_index(&self, a: (usize, usize), b: (usize, usize)) -> Option<usize> {
        self.by_state.get(&canonical([a, b])).copied()
    }

    pub fn index(&self, a: &Particle, b: &Particle) -> Option<usize> {
        let i = self.state_index((a.kind, a.states[0]), (b.kind, b.states[0]))?;
        // Both axial endpoints retain their transverse coordinates. Their
        // x separation is meaningful only on a shared track. Apply this
        // rule to placement, contacts, release and imported bonds alike.
        self.entries[i]
            .kernel
            .supports_positions(a.center, b.center)
            .then_some(i)
    }

    pub fn lookup(&self, a: &Particle, b: &Particle) -> Option<&PairRule> {
        self.index(a, b).map(|i| &self.entries[i])
    }
}

#[derive(Debug)]
pub(crate) struct PairRule {
    pub line: usize,
    // A contact switch places both free endpoints at sigma without
    // creating a product species or a persistent bond.
    pub state_product: Option<Pattern>,
    // Only the generated reverse channel decrements an observable.
    // Two separately declared arrows each increment their own label.
    pub reverse_switch: bool,
    // Preserve a declared reverse record even if its rate is zero
    // and the point solver therefore creates no second channel.
    pub reversible: bool,
    pub label: Option<String>,
    pub observable: Option<String>,
    pub reactants: [Pattern; 2],
    pub coupling: Option<Coupling>,
    pub kernel: crate::pair::Kernel,
    // Intrinsic rates in the serial restart convention, before symmetry correction.
    pub serial_rates: [f64; 2],
    pub surface_length: f64,
    pub capture_area: f64,
    pub same_complex_radius: f64,
    pub off: f64,
    pub product: String,
}

impl PairRule {
    pub(crate) fn dimer_class(&self, templates: &[Template]) -> usize {
        self.reactants
            .iter()
            .filter(|p| templates[p.kind].planar)
            .count()
    }

    // A reversible switch has two contact channels. A zero reverse rate
    // removes its channel so the inactive state has no encounter history.
    pub(crate) fn directions(mut row: Reaction, out: &mut Vec<(Reaction, bool)>) -> Result<()> {
        let Some((left, right)) = row
            .expression
            .split_once("<->")
            .filter(|(_, p)| p.contains('+'))
        else {
            out.push((row, false));
            return Ok(());
        };
        let (on, off) = if row.fields.contains_key("onrate3dmacro") {
            ("onrate3dmacro", "offratemacro")
        } else {
            ("onrate3dka", "offratekb")
        };
        let rate = row
            .fields
            .remove(off)
            .ok_or_else(|| format!("reaction line {}: missing {off}", row.line))?;
        let mut reverse = row.clone();
        reverse.expression = format!("{right}->{left}");
        reverse.fields.insert(on.into(), rate.clone());
        out.push((row, false));
        if nonnegative(&rate)? > 0. {
            out.push((reverse, true));
        }
        Ok(())
    }

    fn compile(
        row: Reaction,
        change: Option<Reaction>,
        templates: &[Template],
        dt: f64,
        reverse_switch: bool,
        previous: &[Self],
    ) -> Result<Self> {
        let invalid = || format!("unsupported reaction {}", row.expression);
        let (left, product) = row
            .expression
            .split_once("<->")
            .or_else(|| row.expression.split_once("->"))
            .ok_or_else(invalid)?;
        let (a, b) = left.split_once('+').ok_or_else(invalid)?;
        let bound = |s: &str| s.replace(')', "!1)");
        let reactants = [Pattern::parse(a, templates)?, Pattern::parse(b, templates)?];
        let kinds = reactants.map(|p| p.kind);
        for p in reactants {
            if !templates[p.kind].sites[p.site].states.is_empty() && p.state.is_none() {
                return Err("stateful point reactants require an explicit state".into());
            }
        }
        let symmetric = reactants[0] == reactants[1];
        let state_product = if let Some((c, d)) = product.split_once('+') {
            let products = [Pattern::parse(c, templates)?, Pattern::parse(d, templates)?];
            if kinds[0] == kinds[1]
                || kinds != products.map(|p| p.kind)
                || kinds.iter().any(|&k| templates[k].fiber)
                || change.is_some()
            {
                return Err(invalid());
            }
            let mut changed = products
                .into_iter()
                .zip(reactants)
                .filter_map(|(to, from)| (to != from).then_some(to));
            let target = changed.next().ok_or_else(invalid)?;
            if changed.next().is_some() || target.state.is_none() {
                return Err(invalid());
            }
            Some(target)
        } else {
            if product != format!("{}.{}", bound(a), bound(b)) {
                return Err(invalid());
            }
            None
        };
        let mut fields = row.fields;
        for key in ["norm1", "norm2"] {
            if let Some(value) = fields.remove(key) {
                if normal(&value)? != [0., 0., 1.] {
                    return Err(format!("unsupported pair orientation {key}"));
                }
            }
        }
        if let Some(value) = fields.remove("assocangles") {
            if association_angles(&value)? != [None; 5] {
                return Err("unsupported pair orientation assocangles".into());
            }
        }
        // One site per particle precludes any intra-component association.
        let same_complex_radius = fields
            .remove("bindradsamecom")
            .as_deref()
            .map(nonnegative)
            .transpose()?
            .unwrap_or(1.1);
        let reversible = row.expression.contains("<->");
        if !reversible && change.is_some() {
            return Err("a release action requires a reverse reaction".into());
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
            let off = if state_product.is_some() || !reversible {
                0.
            } else {
                number("offratemacro")?
            };
            intrinsic_rates(effective, off, sigma, diffusion)?
        } else {
            let rate = factor * number("onrate3dka")?;
            let off = if state_product.is_some() || !reversible {
                0.
            } else {
                number("offratekb")?
            };
            (rate, off)
        };
        let coupling = match change {
            Some(_) if macro_rates => return Err("coupling requires intrinsic rates".into()),
            Some(row) => Some(Coupling::compile(
                row,
                &mut fields,
                templates,
                reactants,
                &mut release,
                dt,
            )?),
            None => None,
        };
        let off = probability(release, dt);
        let [first, second] = kinds.map(|k| &templates[k]);
        let mut conversion_length = 2. * sigma;
        let mut capture_area = 4. * std::f64::consts::PI * sigma * sigma;
        // A single-site bulk point or a conversion leaving both points
        // free cannot form a loop or exclude volume on a bound site.
        if state_product.is_some()
            || (!first.fiber && !second.fiber && !first.planar && !second.planar)
        {
            if let Some(value) = fields.remove("loopcoopfactor") {
                if nonnegative(&value)? != 1. {
                    return Err("point reactions require loopCoopFactor = 1".into());
                }
            }
            if let Some(value) = fields.remove("excludevolumebound") {
                if crate::input::output_flag("excludeVolumeBound", &value)? {
                    return Err("point reactions do not support bound-site exclusion".into());
                }
            }
            if !(first.planar && second.planar) && fields.contains_key("length3dto2d") {
                conversion_length = surface_length(&mut fields, sigma)?;
            }
        }
        let kernel = if first.fiber != second.fiber {
            if macro_rates || sigma <= 0. {
                return Err(
                    "bulk/fiber pairs require intrinsic rates and a positive radius".into(),
                );
            }
            // Relative 3D mobility averaged over all three axes. A fiber
            // does not exclude a half-space like the lower membrane does.
            let d = (0..3).map(|i| (first.d[i] + second.d[i]) * (1. / 3.)).sum();
            crate::pair::Kernel::Bulk(crate::PairKernel3D::new(d, dt, sigma, rate)?)
        } else if first.fiber {
            if macro_rates || symmetric || sigma <= 0. {
                return Err("axial pairs require distinct promoters and intrinsic rates".into());
            }
            capture_area = fields
                .remove("area3dto1d")
                .as_deref()
                .map(nonnegative)
                .transpose()?
                .unwrap_or(capture_area);
            let area = capture_area;
            // An explicit zero suspends capture without changing the
            // track, radius or release channel. A positive rate must
            // remain representable after conversion to one dimension.
            if area <= 0. || !area.is_finite() || (rate > 0. && rate / area == 0.) {
                return Err("invalid fiber capture area".into());
            }
            crate::pair::Kernel::Fiber(crate::PairKernel1D::new(diffusion, dt, sigma, rate / area)?)
        } else if first.planar != second.planar {
            if macro_rates {
                return Err("mixed dimensions require intrinsic rates".into());
            }
            // Average the relative mobility across the three axes. The
            // upper half-space contributes twice the intrinsic rate.
            let d = (0..3).map(|i| (1. / 3.) * (first.d[i] + second.d[i])).sum();
            crate::pair::Kernel::Bulk(crate::PairKernel3D::new(d, dt, sigma, 2. * rate)?)
        } else if first.planar {
            if macro_rates {
                return Err("planar pairs require intrinsic rates".into());
            }
            conversion_length = surface_length(&mut fields, sigma)?;
            let d = crate::plane::quantize(diffusion);
            let k = rate / conversion_length;
            let settings = &first.numerics;
            let prior = previous.iter().find_map(|rule| match &rule.kernel {
                crate::pair::Kernel::Surface(table) => table.reused(settings, sigma, d, dt, k),
                _ => None,
            });
            let plane = match prior {
                Some(p) => p,
                None => crate::plane::Plane::configured(sigma, d, dt, k, &settings.integration)?,
            };
            crate::pair::Kernel::Surface(plane.into())
        } else if diffusion == 0. {
            if macro_rates || sigma <= 0. || !sigma.is_finite() {
                return Err(
                    "stationary exclusions require intrinsic rates and a positive radius".into(),
                );
            }
            crate::pair::Kernel::Stationary(sigma)
        } else {
            crate::pair::Kernel::Bulk(crate::PairKernel3D::new(diffusion, dt, sigma, rate)?)
        };
        let label = fields.remove("rxnlabel");
        let observable = take_observable(&mut fields, "point")?;
        remaining(&fields)?;
        Ok(Self {
            line: row.line,
            state_product,
            reversible,
            reverse_switch,
            label,
            observable,
            reactants,
            coupling,
            kernel,
            serial_rates: [rate / factor, release],
            surface_length: conversion_length,
            capture_area,
            same_complex_radius,
            off,
            product: product.to_string(),
        })
    }
}

/// Length used to convert an intrinsic volume rate to a surface rate.
pub(crate) fn surface_length(fields: &mut Fields, sigma: f64) -> Result<f64> {
    let length = fields
        .remove("length3dto2d")
        .map(|s| nonnegative(&s))
        .transpose()?
        .unwrap_or(2. * sigma);
    if length <= 0. || !length.is_finite() {
        return Err("expected positive length3Dto2D".into());
    }
    Ok(length)
}

// Effective rates for isotropic 3D point pairs. The forward and reverse conversion
// constants differ in src/parser/parse_reaction.cpp at 8159fc9.
pub(crate) fn intrinsic_rates(on: f64, off: f64, sigma: f64, diffusion: f64) -> Result<(f64, f64)> {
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
