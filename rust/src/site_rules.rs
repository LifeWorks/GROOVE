//! Compile the two binding endpoints and optional constraints on the
//! other sites. Reverse rates are attached to the product population.
mod binders;
mod explicit;
mod lipids;
use crate::{
    assembly::Key,
    input::{
        association_angles, nonnegative, normal, remaining, take, Fields, Reaction, Template, Vec3,
    },
    reaction::{intrinsic_rates, Pattern},
    AssociationAngles, PairKernel3D, Result, Simulation,
};
use std::f64::consts::PI;

// Per endpoint, preserve the serial site order, occupancy and required state.
pub(crate) type SerialConditions = [Vec<(usize, bool, Option<usize>)>; 2];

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
/// A short-lived two-body encounter changes one free interface. Store
/// the declared side so the reacting species is independent of type order.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) struct ContactChange {
    pub side: usize,
    pub target: usize,
    /// A conjugate encounter consumes the forward product and subtracts
    /// from the same observable. Neither direction stores a bond.
    pub reverse: bool,
    pub reversible: bool,
}

pub(crate) fn conversion(row: &mut Reaction, t: &[Template], plane: bool) -> Result<ContactChange> {
    let bad = if plane {
        "expected a single irreversible state change at the free plane site"
    } else {
        "expected one state change and one unchanged catalyst in the contact"
    };
    let (left, right) = row.expression.split_once("->").ok_or(bad)?;
    let (a, b) = left.split_once('+').ok_or(bad)?;
    let (c, d) = right.split_once('+').ok_or(bad)?;
    let from = [Pattern::parse(a, t)?, Pattern::parse(b, t)?];
    let to = [Pattern::parse(c, t)?, Pattern::parse(d, t)?];
    let side = usize::from(from[0] == to[0]);
    let (before, after) = (from[side], to[side]);
    let target = after.state.ok_or(bad)?;
    if from[1 - side] != to[1 - side]
        || before.kind != after.kind
        || before.site != after.site
        || before.state.is_none_or(|s| s == target)
        || (plane && (before.kind != 0 || from[1 - side].kind < 2))
        || !row.fields.contains_key("onrate3dka")
        || row.fields.insert("offratekb".into(), "0".into()).is_some()
    {
        return Err(bad.into());
    }
    // Compile the encounter geometry in declaration order. The temporary
    // product does not enter the stored graph or the bound species list.
    let bound = |s: &str| format!("{}!1)", s.trim_end_matches(')'));
    row.expression = format!("{left}<->{}.{}", bound(a), bound(b));
    Ok(ContactChange {
        side,
        target,
        reverse: false,
        reversible: false,
    })
}

#[derive(Debug)]
pub(crate) struct Product {
    // A merged product keeps the position of its first rule.
    pub(crate) line: usize,
    pub label: String,
    pub contact_change: Option<ContactChange>,
    pub planar: crate::plane::TableCache<std::sync::Arc<crate::plane::Plane>>,
    pub observable: Option<String>,
    pub kinds: [usize; 2],
    pub sites: [usize; 2],
    pub(crate) states: [Option<usize>; 2],
    // A bound carrier can omit the state printed on its free reactant.
    pub(crate) unnamed_carrier: bool,
    pub exclude_bound: bool,
    pub radius: f64,
    pub angles: AssociationAngles,
    pub surface_length: f64,
    pub release: f64,
    pub switch_on_release: Option<ReleaseSwitch>,
    pub off: f64,
    pub loop_cutoff: f64,
    pub correction: f64,
    cooperation: f64,
    rates: Vec<Rate>,
}
#[derive(Debug, PartialEq)]
pub(crate) struct ReleaseSwitch {
    pub observable: Option<String>,
    pub side: usize,
    pub target: usize,
    pub chance: f64,
    pub label: String,
}

#[derive(Debug)]
pub(crate) struct Rate {
    required: [Condition; 2],
    // Occupancy masks drive the kernel. The serial writer also needs
    // the order in which each endpoint declared the auxiliary sites.
    site_order: [Vec<usize>; 2],
    // The reverse record stores the converted rate of this exact row.
    // Product::off remains the first rate used by population sampling.
    serial_off: f64,
    cooperation: f64,
    pub on: f64,
    pub close: f64,
}

impl Rate {
    fn unconditional(&self) -> bool {
        self.required.iter().all(|c| c.checked == 0)
    }
}

/// Bits are indexed by template site. Unmentioned sites are unconstrained.
#[derive(Debug, Default, Eq, PartialEq)]
struct Condition {
    checked: u64,
    occupied: u64,
    // Sorted by site so equivalent requirements compare equal even if
    // the input lists them in a different order. Rate keeps the file order.
    states: Vec<(usize, usize)>,
}

impl Condition {
    fn state(&self, site: usize) -> Option<usize> {
        self.states.iter().find(|(i, _)| *i == site).map(|v| v.1)
    }

    fn overlaps(&self, other: &Self) -> bool {
        (self.occupied ^ other.occupied) & self.checked & other.checked == 0
            && self
                .states
                .iter()
                .all(|&(i, x)| other.state(i).is_none_or(|y| y == x))
    }

    fn state_matches(&self, sim: &Simulation<'_>, endpoint: crate::Endpoint) -> bool {
        if self.states.is_empty() {
            return true;
        }
        let current = &sim.particles[sim.slot(endpoint.particle)].states;
        self.states.iter().all(|&(i, state)| current[i] == state)
    }

    fn matches(&self, sim: &Simulation<'_>, mut endpoint: crate::Endpoint) -> bool {
        if !self.state_matches(sim, endpoint) {
            return false;
        }
        let mut bits = self.checked;
        while bits != 0 {
            endpoint.site = bits.trailing_zeros() as usize;
            let occupied = sim.partner(endpoint).is_some()
                || sim.model.reservoir().is_some_and(|plane| {
                    let slot = sim.slot(endpoint.particle);
                    sim.surface_occupied(plane, slot, endpoint.site)
                });
            if occupied != (self.occupied & (1 << endpoint.site) != 0) {
                return false;
            }
            bits &= bits - 1;
        }
        true
    }
}

// The newly occupied site is the one carrying !1 in the product. Other
// sites must keep their original condition, either free or bound (!*).
fn parse_end(
    before: &str,
    after: &str,
    templates: &[Template],
) -> Result<(Pattern, Condition, String, Vec<usize>)> {
    let (name, fields) = after
        .strip_suffix(')')
        .and_then(|s| s.split_once('('))
        .ok_or("invalid product")?;
    if after.matches("!1").count() != 1 || after.replace("!1", "") != before {
        return Err("expected a single new bond".into());
    }
    let mut target = None;
    let mut other = Condition::default();
    let mut order = Vec::new();
    for site in fields.split(',') {
        if let Some(site) = site.strip_suffix("!1") {
            let label = format!("{name}({site})");
            target = Some((
                Pattern::parse(&label, templates)?,
                format!("{name}({site}!1)"),
            ));
        } else {
            let id = site.strip_suffix("!*").unwrap_or(site);
            let aux = Pattern::parse(&format!("{name}({id})"), templates)?;
            if aux.site >= 64 {
                return Err("invalid auxiliary site".into());
            }
            if let Some(state) = aux.state {
                other.states.push((aux.site, state));
            }
            let bit = 1 << aux.site;
            if other.checked & bit != 0 {
                return Err("duplicate site condition".into());
            }
            other.checked |= bit;
            order.push(aux.site);
            if id != site {
                other.occupied |= bit;
            }
        }
    }
    let (p, label) = target.ok_or("missing active site")?;
    other.states.sort_unstable();
    if p.site >= 64 || other.checked & (1 << p.site) != 0 {
        return Err("invalid auxiliary site".into());
    }
    Ok((p, other, label, order))
}

fn reverse_angles(angles: &mut AssociationAngles) {
    angles.theta.reverse();
    angles.phi.reverse();
    angles.normals.reverse();
}

fn parse_geometry(fields: &mut Fields) -> Result<(AssociationAngles, f64, f64)> {
    let normals = [
        normal(&take(fields, "norm1")?)?,
        normal(&take(fields, "norm2")?)?,
    ];
    let [a, b, c, d, e] = association_angles(&take(fields, "assocangles")?)?;
    let angles = AssociationAngles {
        theta: [a, b],
        phi: [c, d],
        omega: e,
        normals,
    };
    let radius = nonnegative(&take(fields, "sigma")?)?;
    let surface_length = crate::reaction::surface_length(fields, radius)?;
    Ok((angles, radius, surface_length))
}

// Special surface layouts validate their inactive fallback separately.
enum RateTable {
    Bulk,
    Lipid,
    Surface { allow_fallback: bool },
}

impl Product {
    fn compile(
        row: Reaction,
        templates: &[Template],
        dt: f64,
        local: bool,
        prior: &[Product],
    ) -> Result<Self> {
        Self::compile_geometry(row, templates, dt, local, prior, false)
    }

    fn compile_geometry(
        row: Reaction,
        templates: &[Template],
        dt: f64,
        local: bool,
        prior: &[Product],
        optimized: bool,
    ) -> Result<Self> {
        let (left, product) = row
            .expression
            .split_once("<->")
            .ok_or("expected reversible binding")?;
        let (a, b) = left.split_once('+').ok_or("expected two reactants")?;
        let (c, d) = product.split_once('.').ok_or("expected a bound pair")?;
        let (x, req1, label1, order1) = parse_end(a, c, templates)?;
        let (y, req2, label2, order2) = parse_end(b, d, templates)?;
        // Explicit points can bind an adapter or meet a catalyst after
        // conversion. Their state distinguishes products at the same site.
        let plane_state_rule = local
            && templates[0].planar
            && !templates[0].implicit
            && !templates[0].sites[0].states.is_empty()
            && (x.kind == 0 || y.kind == 0);
        for (pat, condition) in [(x, &req1), (y, &req2)] {
            let t = &templates[pat.kind];
            if local
                && t.sites.len() != 2
                && (!condition.states.is_empty()
                    || pat.state.is_some()
                        && !(t.planar && (pat.state == Some(0) || plane_state_rule)))
            {
                return Err("unexpected state constraint on surface template".into());
            }
            if !local
                && !templates[pat.kind].sites[pat.site].states.is_empty()
                && pat.state.is_none()
            {
                return Err("a stateful binding site requires an explicit reactant state".into());
            }
            if templates[pat.kind].planar
                && !(optimized && templates[pat.kind].implicit)
                && !templates[pat.kind].sites[pat.site].states.is_empty()
                && pat.state != Some(0)
                && !plane_state_rule
            {
                return Err("expected the initial plane state".into());
            }
        }
        let reversed = local && templates[x.kind].implicit;
        let (x, y) = if reversed { (y, x) } else { (x, y) };
        let sites = [x.site, y.site];
        let kinds = [x.kind, y.kind];
        let states = [x.state, y.state];
        let wide = kinds.iter().any(|&k| templates[k].sites.len() > 2);
        let conditional = req1.checked | req2.checked != 0;
        let multi =
            local && templates.len() == 2 && templates[0].implicit && templates[1].sites.len() == 7;
        if local
            && !(multi && kinds == [1, 1])
            && conditional
            && !matches!(kinds, [2, 2] | [1, 2] | [2, 3] | [3, 3] | [3, 4] | [4, 4])
        {
            return Err("auxiliary occupancy requires bulk templates".into());
        }
        let symmetric = sites[0] == sites[1] && kinds[0] == kinds[1];
        if symmetric && states[0] != states[1] {
            return Err("identical binding sites require matching active states".into());
        }
        let inactive_plane = local
            && templates.len() == 3
            && templates[0].implicit
            && templates[0].sites[0].offset[2] == 0.;
        let radial = local
            && templates.len() == 2
            && templates[0].implicit
            && templates[0].sites[0].offset[0] > 0.
            && templates[1].sites.len() >= 3;
        let centered = [0, 1].map(|i: usize| {
            templates[kinds[i]]
                .numerics
                .same_point(templates[kinds[i]].sites[sites[i]].offset, [0.; 3])
        });
        let at_center = centered.contains(&true);
        let mut fields = row.fields;
        let exclude_bound = fields
            .remove("excludevolumebound")
            .map(|v| crate::input::output_flag("excludeVolumeBound", &v))
            .transpose()?;
        if local && exclude_bound == Some(true) {
            return Err("excludeVolumeBound requires bulk assembly".into());
        }
        // A later rate-only declaration belongs to the same physical
        // product, even if its two active sites occur in reverse order.
        // In bulk, two-site partners use the same condition lookup as
        // wider bodies. Surface layouts still require their own geometry.
        let lipid_point = optimized && templates[kinds[1]].implicit && !local;
        let inherited = if (!at_center || lipid_point)
            && (!local || wide)
            && (!local || conditional || kinds == [2, 2])
            && fields.keys().all(|k| {
                matches!(
                    k.as_str(),
                    "onrate3dka" | "offratekb" | "onrate3dmacro" | "offratemacro"
                )
            }) {
            Some(
                prior
                    .iter()
                    .find(|p| p.matches_states(kinds, sites, states))
                    .ok_or("rate-only variant needs an earlier product geometry")?,
            )
        } else {
            None
        };
        let observable =
            inherited.map_or_else(|| fields.remove("observelabel"), |p| p.observable.clone());
        if observable
            .as_ref()
            .is_some_and(|v| v.is_empty() || v.contains(','))
        {
            return Err("invalid observable label".into());
        }
        let both_centers = centered == [true; 2];
        let centered_bulk = optimized && !local && both_centers;
        // A symmetric zero-rate COM pair is still an exclusion when the
        // 1.4 profile also permits active centered catalysts (#633).
        let exclusion = at_center
            && !lipid_point
            && (symmetric || (inactive_plane && kinds == [1, 2] && both_centers))
            && fields
                .get("onrate3dka")
                .or_else(|| fields.get("onrate3dmacro").filter(|_| local))
                .map(|value| nonnegative(value))
                .transpose()?
                == Some(0.);
        if at_center && !(centered_bulk || lipid_point || exclusion) {
            return Err("center sites only support zero-rate exclusion".into());
        }
        if exclusion {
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
        let (angles, radius, surface_length) = if let Some(product) = inherited {
            let mut angles = product.angles;
            if product.sites != sites || product.kinds != kinds {
                reverse_angles(&mut angles);
            }
            (angles, product.radius, product.surface_length)
        } else {
            parse_geometry(&mut fields)?
        };
        if centered_bulk
            && (angles.theta != [None; 2] || angles.phi != [None; 2] || angles.omega.is_some())
        {
            return Err("centered encounters require unconstrained association angles".into());
        }
        let planar_first = local && templates[0].planar && kinds == [0, 1];
        let conversion_first = plane_state_rule && kinds[0] == 0 && kinds[1] >= 2;
        let surface =
            conversion_first || templates[kinds[1]].planar || templates[kinds[1]].implicit;
        if planar_first {
            if conditional
                || angles
                    .theta
                    .iter()
                    .any(|v| v.is_none_or(|v| (v - PI / 2.).abs() > 1e-5))
                || angles.phi != [None; 2]
                || angles.omega != Some(PI)
                || angles.normals
                    != if x.state.is_some() {
                        [[0., 0., 1.]; 2]
                    } else {
                        [[0., 1., 0.]; 2]
                    }
            {
                return Err("unsupported explicit surface angle".into());
            }
        } else if reversed {
            // The zero polar angles align the arm with the inward normal.
            let flat = multi
                && angles.theta[0].is_some_and(|v| (v - PI / 2.).abs() < 1e-7)
                && angles.phi == [None, Some(PI)];
            if !wide
                || !surface
                || (!flat && (angles.theta != [Some(0.); 2] || angles.phi != [None; 2]))
                || angles.omega != Some(PI)
                || angles.normals != [[0., 0., 1.]; 2]
            {
                return Err("unsupported carrier-first geometry".into());
            }
        } else if surface
            && (radial
                || (local
                    && templates.len() == 2
                    && templates[0].implicit
                    && templates[1].sites.len() == 2
                    && angles.theta == [Some(PI); 2]))
        {
            if angles.theta != [Some(PI); 2] || angles.phi != [None; 2] || angles.omega.is_some() {
                return Err("expected radial attachment".into());
            }
        } else if inactive_plane
            && surface
            && fields
                .get("onrate3dka")
                .is_some_and(|x| nonnegative(x) == Ok(0.))
        {
            if angles.theta != [Some(PI); 2] || angles.phi != [None; 2] || angles.omega.is_some() {
                return Err("invalid inactive surface angles".into());
            }
        } else if local && (surface || !wide) {
            let target = if surface { PI } else { 0. };
            if angles
                .theta
                .iter()
                .any(|v| v.is_none_or(|a| (a - PI / 2.).abs() > 1e-7))
                || angles.phi != [None; 2]
                || angles.omega != Some(target)
                || angles.normals != [[0., 0., 1.]; 2]
            {
                return Err("unsupported membrane network angles".into());
            }
        } else {
            angles.validate_template(kinds.map(|kind| &templates[kind]), sites, local)?;
        }
        let mixed = local && (surface || planar_first);
        let diffusion = if planar_first || conversion_first {
            templates[kinds[1]].d[0] + 2. * templates[0].d[0] / 3.
        } else if mixed {
            templates[kinds[0]].d[0] + 2. * templates[kinds[1]].d[0] / 3.
        } else {
            templates[kinds[0]].d[0] + templates[kinds[1]].d[0]
        };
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
            // Serial input converts each rate before merging geometry.
            // A rate-only row still has its initial sigma of 1 nm here.
            let conversion_radius = if inherited.is_some() { 1. } else { radius };
            let (on, off) = intrinsic_rates(scaled, macro_off, conversion_radius, diffusion)?;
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
        let coop = if let Some(product) = inherited {
            product.cooperation
        } else if local
            && !multi
            && !inactive_plane
            && !radial
            && !matches!(kinds, [2, 2] | [3, 3] | [4, 4])
        {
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
        if !mean.is_finite() || (range < 1. && on > 0.) || !(range * radius).is_finite() {
            return Err("invalid loop parameters".into());
        }
        let close = -(-mean).exp_m1();
        let rates = vec![Rate {
            required: [req1, req2],
            site_order: [order1, order2],
            serial_off: off,
            cooperation: coop,
            on: encounter_rate,
            close,
        }];
        Ok(Self {
            line: row.line,
            planar: Default::default(),
            observable,
            label: format!("{label1}.{label2}"),
            contact_change: None,
            unnamed_carrier: false,
            kinds,
            sites,
            states,
            exclude_bound: exclude_bound
                .unwrap_or_else(|| inherited.is_some_and(|p| p.exclude_bound)),
            radius,
            angles,
            surface_length,
            off,
            release: -(-off * dt * 1e-6).exp_m1(),
            switch_on_release: None,
            loop_cutoff: inherited.map_or(range * radius, |p| p.loop_cutoff),
            cooperation: coop,
            correction: if mean == 0. { 1. } else { close / mean },
            rates,
        })
    }

    fn merge(&mut self, mut next: Product, reverse: bool, table: RateTable) -> Result<()> {
        if self.contact_change.is_some() || next.contact_change.is_some() {
            return Err("overlapping contact conversion and product rules".into());
        }
        let mut rate = next.rates.pop().unwrap();
        if reverse {
            rate.required.reverse();
            rate.site_order.reverse();
            reverse_angles(&mut next.angles);
            if let Some(change) = &mut next.switch_on_release {
                change.side = 1 - change.side;
            }
        }
        // A product has a single dissociation pool. A free site can
        // change its auxiliary state while bound, so the condition at
        // release cannot identify which entry created the bond.
        if self.switch_on_release != next.switch_on_release {
            return Err("inconsistent catalytic release for one product".into());
        }
        // C++ population release samples the first converted rate when
        // the remaining rates differ by at most 1% of that value.
        // Compare to the first entry, including for intrinsic rates.
        // Keep each converted value on the wire even when sampling one pool.
        let same_release = self.off == next.off
            || (self.off > 0. && (self.off - next.off).abs() / self.off <= 0.01);
        // The serial product keeps the first geometry. A final zero-rate
        // default can never select an orientation of its own.
        let fallback = matches!(
            table,
            RateTable::Surface {
                allow_fallback: true
            }
        ) && rate.on == 0.
            && rate.unconditional();
        let inactive_adapter = fallback
            && self.kinds == [1, 2]
            && self.rates.len() == 1
            && self.rates[0].on > 0.
            && self.rates[0].required[0].checked != 0;
        if !same_release && !matches!(table, RateTable::Lipid) {
            return Err(format!(
                "inconsistent release rates for one product ({} and {})",
                self.off, next.off
            ));
        }
        if self.observable != next.observable
            || self.exclude_bound != next.exclude_bound
            || self.radius != next.radius
            || self.surface_length != next.surface_length
            || (!inactive_adapter && self.angles != next.angles)
            || self.loop_cutoff != next.loop_cutoff
        {
            return Err("inconsistent geometry for one product".into());
        }
        let [a, b] = rate.required.each_ref();
        let symmetric = self.symmetric();
        for prev in &self.rates {
            let overlaps = |[x, y]: [&Condition; 2]| {
                prev.required[0].overlaps(x) && prev.required[1].overlaps(y)
            };
            let overlap = overlaps([a, b]) || (symmetric && overlaps([b, a]));
            let duplicate =
                prev.required == rate.required || (symmetric && prev.required.each_ref() == [b, a]);
            if duplicate
                || (matches!(table, RateTable::Surface { .. })
                    && !fallback
                    && overlap
                    && (prev.on != rate.on || prev.close != rate.close))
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
    // The reverse event has already been drawn from this product's
    // dissociation pool. A bond in a cycle leaves both ends in that same
    // complex, so its acceptance must include both Poisson factors.
    pub(crate) fn loop_acceptance(&self, dt: f64) -> f64 {
        let mean = self.off * dt * 1e-6;
        if mean == 0. {
            self.correction
        } else {
            (self.correction / (-(-mean).exp_m1() / mean)).min(1.)
        }
    }

    pub(crate) fn serial_cooperation(&self) -> Option<f64> {
        // C++ stores one loop multiplier for the entire product.
        self.rates
            .iter()
            .all(|r| r.cooperation == self.cooperation)
            .then_some(self.cooperation)
    }

    pub(crate) fn serial_rates(&self) -> impl Iterator<Item = ([f64; 2], SerialConditions)> + '_ {
        self.rates.iter().map(|rate| {
            // Identical ends are counted twice by the encounter kernel.
            let on = if self.symmetric() {
                rate.on / 2.
            } else {
                rate.on
            };
            let sites = std::array::from_fn(|i| {
                rate.site_order[i]
                    .iter()
                    .map(|&site| {
                        (
                            site,
                            rate.required[i].occupied & (1 << site) != 0,
                            rate.required[i].state(site),
                        )
                    })
                    .collect()
            });
            ([on, rate.serial_off], sites)
        })
    }

    pub(crate) fn conditional(&self) -> bool {
        self.rates.iter().any(|rate| !rate.unconditional())
    }

    pub(crate) fn prior_bulk_on(
        &self,
        sim: &Simulation<'_>,
        key: Key,
        mut occupied: [u64; 2],
    ) -> Option<f64> {
        let ordered = self.order(sim, key);
        if ordered != key {
            occupied.reverse();
        }
        self.select_rate(|c, side| {
            c.state_matches(sim, ordered[side]) && occupied[side] & c.checked == c.occupied
        })
        .map(|rate| rate.on)
    }

    pub fn base_rate(&self) -> f64 {
        self.rates[0].on
    }
    pub fn can_bind(&self) -> bool {
        self.rates.iter().any(|rate| rate.on > 0.)
    }

    fn symmetric(&self) -> bool {
        self.sites[0] == self.sites[1] && self.kinds[0] == self.kinds[1]
    }

    // find_which_reaction tries the opposite orientation only when no
    // row matched in the original order. Prefer the most ancillary sites,
    // retaining the first declaration for a tie. Keep wire order unchanged.
    fn select_rate(&self, matches: impl Fn(&Condition, usize) -> bool) -> Option<&Rate> {
        self.rate_index(matches).map(|idx| &self.rates[idx])
    }
    fn rate_index(&self, matches: impl Fn(&Condition, usize) -> bool) -> Option<usize> {
        let select = |first: usize| {
            self.rates
                .iter()
                .enumerate()
                .filter(|(_, r)| {
                    matches(&r.required[0], first) && matches(&r.required[1], 1 - first)
                })
                .min_by_key(|(_, r)| {
                    std::cmp::Reverse(r.site_order[0].len() + r.site_order[1].len())
                })
                .map(|(idx, _)| idx)
        };
        select(0).or_else(|| if self.symmetric() { select(1) } else { None })
    }

    pub fn rate(&self, sim: &Simulation<'_>, key: Key) -> Option<&Rate> {
        // The product lookup has already matched the reacting sites. A
        // lone row with no ancillary requirements is orientation independent.
        if let [only] = self.rates.as_slice() {
            if only
                .required
                .iter()
                .all(|c| c.checked == 0 && c.states.is_empty())
            {
                return Some(only);
            }
        }
        let ordered = self.order(sim, key);
        self.select_rate(|c, side| c.matches(sim, ordered[side]))
    }
    fn matches_states(
        &self,
        kinds: [usize; 2],
        sites: [usize; 2],
        mut states: [Option<usize>; 2],
    ) -> bool {
        if self.sites != sites || self.kinds != kinds {
            states.reverse();
        }
        self.matches(kinds, sites) && self.states == states
    }
    fn matches(&self, kinds: [usize; 2], sites: [usize; 2]) -> bool {
        (self.kinds == kinds && self.sites == sites)
            || (self.kinds == [kinds[1], kinds[0]] && self.sites == [sites[1], sites[0]])
    }
    pub fn order(&self, sim: &Simulation<'_>, [a, b]: Key) -> Key {
        if a.site == self.sites[0] && sim.particles[sim.slot(a.particle)].kind == self.kinds[0] {
            [a, b]
        } else {
            [b, a]
        }
    }
}

// One anchor gates an adapter site. Each target on the indirect body
// switches its soluble rates whenever any of these targets is occupied.
fn validate_adapter(
    anchor: &Product,
    offsets: &[Vec3],
    products: &[Product],
    target: &Template,
) -> Result<()> {
    let adapter = anchor.kinds[0];
    let partner = adapter + 1;
    let arm = offsets[anchor.sites[0]];
    if arm[2] >= 0.
        || arm != [0., 0., arm[2]]
        || offsets.iter().any(|v| v[2] < arm[2])
        || !anchor.can_bind()
        || products
            .iter()
            .filter(|p| p.kinds.contains(&partner))
            .count()
            != 10
    {
        return Err("invalid adapter anchor or product count".into());
    }
    let occupied = 1 << anchor.sites[0];
    let gate = Condition {
        checked: occupied,
        states: Vec::new(),
        occupied,
    };
    let mut targets = 0u64;
    let mut source = None;
    for p in products.iter().filter(|p| p.kinds == [adapter, partner]) {
        if p.sites[0] == anchor.sites[0]
            || source
                .replace(p.sites[0])
                .is_some_and(|prev| prev != p.sites[0])
            || p.rates.len() != 2
            || p.rates[0].required[0] != gate
            || p.rates[0].required[1] != Condition::default()
            || p.rates[0].on == 0.
            || p.rates[1].on != 0.
            || !p.rates[1].unconditional()
        {
            return Err("adapter requires an occupied anchor and an inactive fallback".into());
        }
        targets |= 1 << p.sites[1];
    }
    validate_legs(products, partner, target, targets)
}

fn validate_legs(
    products: &[Product],
    partner: usize,
    target: &Template,
    targets: u64,
) -> Result<()> {
    let mut legs = 0u64;
    let mut pairs = 0;
    let mut centers = 0;
    for p in products.iter().filter(|p| p.kinds == [partner; 2]) {
        if !p.can_bind() {
            if !p.symmetric() || target.sites[p.sites[0]].offset != [0.; 3] || p.rates.len() != 1 {
                return Err("expected an inactive center exclusion".into());
            }
            centers += 1;
            continue;
        }
        let empty = Condition {
            checked: targets,
            states: Vec::new(),
            occupied: 0,
        };
        if p.rates[0].required.iter().any(|c| *c != empty)
            || p.rates.len() != if p.symmetric() { 4 } else { 7 }
            || p.rates.iter().skip(1).any(|rate| {
                let [a, b] = rate.required.each_ref();
                let combined = a.occupied | b.occupied;
                combined.count_ones() != 1
                    || combined & targets == 0
                    || a.occupied & b.occupied != 0
                    || a.checked != a.occupied
                    || b.checked != b.occupied
            })
        {
            return Err("incomplete conditional partner rates".into());
        }
        pairs += 1;
        legs |= (1 << p.sites[0]) | (1 << p.sites[1]);
    }
    if targets.count_ones() != 3
        || legs.count_ones() != 3
        || targets & legs != 0
        || pairs != 6
        || centers != 1
    {
        return Err("incomplete adapter network".into());
    }
    Ok(())
}

impl Assembly {
    // Each contacting type consumes the carrier at one designated site.
    // Explicit partners can also bind through occupancy-dependent rules.
    pub fn surface_pair(
        rows: Vec<Reaction>,
        templates: &[Template],
        dt: f64,
        size: Vec3,
        separation: f64,
        max_move: f64,
    ) -> Result<Self> {
        let [m, t, rest @ ..] = templates else {
            return Err("expected a carrier and rigid bodies".into());
        };
        if rest.len() > 3 || templates.iter().any(|t| t.sites.len() > 64) {
            return Err("unsupported surface template layout".into());
        }
        // Classify by physical contacts, before merging their conditional
        // rates. Rate-only rows inherit the first geometry in file order.
        let mut raw = Vec::new();
        let mut lines = Vec::new();
        for row in rows {
            let line = row.line;
            let product = Product::compile(row, templates, dt, true, &raw)
                .map_err(|e| format!("reaction line {line}: {e}"))?;
            raw.push(product);
            lines.push(line);
        }
        let network = !rest.is_empty();
        let dual = rest.len() >= 2 && raw.iter().any(|p| p.kinds == [2, 0]);
        let multi = !network && raw.iter().filter(|p| p.kinds == [1, 0]).count() > 1;
        let sideways = !network
            && !multi
            && raw
                .iter()
                .any(|p| p.kinds == [1, 0] && p.angles.theta == [Some(0.); 2]);
        let adapter = rest.len() == 1 && raw.iter().any(|p| p.kinds == [1, 2]);
        let extended = rest.len() == 3 && !dual;
        let mut products: Vec<Product> = Vec::new();
        for (line, p) in lines.into_iter().zip(raw) {
            if let Some(prior) = products.iter_mut().find(|q| q.matches(p.kinds, p.sites)) {
                let (supported, fallback) = if dual {
                    let target = templates.len() - 1;
                    let arm = p.kinds == [target - 1, target];
                    (arm || p.kinds == [target; 2], arm)
                } else {
                    let supported = match p.kinds {
                        [1, 1] => multi,
                        [1, 2] => adapter,
                        [2, 2] => adapter || network && !p.symmetric(),
                        [3, 4] | [4, 4] => extended,
                        _ => false,
                    };
                    (
                        supported,
                        matches!(p.kinds, [1, 2] | [3, 4]) || !adapter && p.kinds == [2, 2],
                    )
                };
                if !supported {
                    return Err(format!(
                        "reaction line {line}: unexpected duplicate surface product"
                    ));
                }
                let reverse = prior.sites != p.sites;
                prior
                    .merge(
                        p,
                        reverse,
                        RateTable::Surface {
                            allow_fallback: fallback,
                        },
                    )
                    .map_err(|e| format!("reaction line {line}: {e}"))?;
            } else {
                products.push(p);
            }
        }
        if dual {
            return binders::compile(products, templates, dt, size, separation, max_move);
        }
        let axial = rest.get(1);
        for u in rest.first().into_iter().chain(rest.get(2)) {
            if u.implicit
                || u.planar
                || !(4..=64).contains(&u.sites.len())
                || u.d[0] <= 0.
                || u.d != [u.d[0]; 3]
                || u.dr != [u.dr[0]; 3]
            {
                return Err("invalid indirect surface partner".into());
            }
            crate::angles::validate_pose(u, &u.sites.iter().map(|s| s.offset).collect::<Vec<_>>())?;
        }
        if let Some(v) = axial {
            if rest.len() != 2 && !extended
                || v.implicit
                || v.planar
                || !(3..=64).contains(&v.sites.len())
                || v.d[0] <= m.d[0]
                || v.d != [v.d[0]; 3]
                || v.dr != [v.dr[0]; 3]
            {
                return Err("invalid axial surface partner".into());
            }
        }
        if !m.implicit
            || t.implicit
            || max_move <= 0.
            || m.check_overlap
            || m.sites.len() != 1
            || m.sites[0].offset[2] <= 0.
            || m.sites[0].offset != [0., 0., m.sites[0].offset[2]]
            || m.d[0] <= 0.
            || m.d != [m.d[0], m.d[0], 0.]
            || m.dr != [0., 0., m.dr[2]]
            || !(3..=64).contains(&t.sites.len()) && !((adapter || multi) && t.sites.len() == 2)
            || t.d[0] <= m.d[0]
            || t.d != [t.d[0]; 3]
            || t.dr != [t.dr[0]; 3]
            || templates.iter().enumerate().any(|(kind, x)| {
                x.mass <= 0.
                    || (x.transitions.is_some()
                        && !(sideways && kind == 1
                            || extended && kind == 4
                            || adapter && kind == 2))
                    || x.sites.iter().any(|s| !s.states.is_empty())
            })
        {
            return Err("expected a stateless isotropic body and a planar carrier".into());
        }
        let offsets: Vec<_> = t.sites.iter().map(|s| s.offset).collect();
        if t.sites.len() == 2 && !multi {
            crate::angles::validate_axis(t, &offsets)?;
        } else {
            crate::angles::validate_pose(t, &offsets)?;
        }
        let anchor = products
            .iter()
            .find(|p| p.kinds == [1, 0])
            .ok_or("missing planar attachment")?;
        if !sideways
            && products
                .iter()
                .any(|p| p.kinds[1] == 0 && p.angles.theta == [Some(0.); 2])
        {
            return Err("unexpected carrier-first product".into());
        }
        if multi && offsets.len() == 2 {
            // A first capture points one of the two perpendicular arms
            // directly down. Later planar contacts preserve that pose.
            let length = crate::spatial::distance(offsets[0], [0.; 3]);
            let perpendicular = (0..3).map(|k| offsets[0][k] * offsets[1][k]).sum::<f64>();
            if products.len() != 2
                || products[0].sites[0] == products[1].sites[0]
                || perpendicular.abs() > 1e-10 * length * length
                || (crate::spatial::distance(offsets[1], [0.; 3]) - length).abs() > 1e-10 * length
                || products.iter().any(|p| {
                    p.kinds != [1, 0]
                        || p.angles.theta != [Some(PI); 2]
                        || p.angles.phi != [None; 2]
                        || p.angles.omega.is_some()
                        || p.rates.len() != 1
                        || !p.rates[0].unconditional()
                        || !p.can_bind()
                        || p.radius != anchor.radius
                        || p.surface_length != anchor.surface_length
                        || p.base_rate() != anchor.base_rate()
                        || p.observable.is_some()
                })
            {
                return Err("expected two equivalent perpendicular capture arms".into());
            }
        } else if multi {
            if offsets.len() != 7 || products.len() != 10 {
                return Err("expected a seven-site body with three surface targets".into());
            }
            let mut mask = 0u64;
            for p in products.iter().filter(|p| p.kinds == [1, 0]) {
                let offset = offsets[p.sites[0]];
                let lean = offset[2].atan2(offset[0].hypot(offset[1]));
                if p.angles.phi != [None, Some(PI)]
                    || p.angles != anchor.angles
                    || p.rates.len() != 1
                    || !p.can_bind()
                    || !p.rates[0].unconditional()
                    || p.observable.is_some()
                    || p.radius != anchor.radius
                    || p.surface_length != anchor.surface_length
                    || p.base_rate() != anchor.base_rate()
                    || offset[2] != offsets[anchor.sites[0]][2]
                    || offsets.iter().any(|v| v[2] < offset[2])
                    || offset[2] >= 0.
                    || p.angles.theta[1].is_none_or(|v| (PI + lean - v).abs() > 1e-5)
                {
                    return Err("expected equivalent coplanar surface sites".into());
                }
                mask |= 1 << p.sites[0];
            }
            validate_legs(&products, 1, t, mask)?;
        } else if adapter {
            if products.len() != 11 {
                return Err("expected a single anchor and ten adapter products".into());
            }
            validate_adapter(anchor, &offsets, &products, &rest[0])?;
        } else if sideways {
            let arm = offsets[anchor.sites[0]];
            let mut sites = 1u64 << anchor.sites[0];
            if arm[0] >= 0.
                || arm != [arm[0], 0., 0.]
                || anchor.angles.theta != [Some(0.); 2]
                || !anchor.can_bind()
                || offsets.iter().any(|v| v[0] < arm[0])
                || anchor.off != 0.
                || products.len() != 6
                || products.iter().filter(|p| !p.can_bind()).count() != 1
            {
                return Err("expected an irreversible side anchor and one zero-rate site".into());
            }
            for p in products.iter().filter(|p| p.kinds != [1, 0]) {
                if p.kinds != [1, 1] || !p.symmetric() || sites & (1 << p.sites[0]) != 0 {
                    return Err("expected distinct symmetric side sites".into());
                }
                sites |= 1 << p.sites[0];
            }
            if sites.count_ones() != 6 {
                return Err("expected one anchor and five symmetric sites".into());
            }
        } else {
            if !network && products.len() != 2 {
                return Err("expected just an anchor and a symmetric pair".into());
            }
            let pair = products
                .iter()
                .find(|p| p.kinds == [1, 1] && p.sites[0] == p.sites[1])
                .ok_or("missing symmetric soluble pair")?;
            if network {
                let symmetric = products
                    .iter()
                    .find(|p| p.kinds == [2, 2] && p.symmetric())
                    .ok_or("missing indirect symmetric pair")?;
                let gated = products
                    .iter()
                    .find(|p| p.kinds == [2, 2] && !p.symmetric())
                    .ok_or("missing indirect conditional pair")?;
                let bridge = products
                    .iter()
                    .find(|p| p.kinds == [2, 1])
                    .ok_or("missing indirect attachment")?;
                let occupied = 1u64 << symmetric.sites[0];
                let distinct = [
                    symmetric.sites[0],
                    gated.sites[0],
                    gated.sites[1],
                    bridge.sites[0],
                ]
                .into_iter()
                .fold(0u64, |mask, site| mask | 1 << site);
                if let Some(v) = axial {
                    let offsets = v.sites.iter().map(|s| s.offset).collect::<Vec<_>>();
                    crate::angles::validate_axis(v, &offsets)?;
                    let extra = products
                        .iter()
                        .find(|p| p.kinds == [3, 0])
                        .ok_or("missing axial anchor")?;
                    let link = products
                        .iter()
                        .find(|p| p.kinds == [3, 2])
                        .ok_or("missing axial bridge")?;
                    if extended {
                        validate_adapter(extra, &offsets, &products, &rest[2])?;
                        if products
                            .iter()
                            .any(|p| p.kinds == [3, 4] && p.sites[0] == link.sites[0])
                        {
                            return Err("axial partner requires a separate adapter site".into());
                        }
                    }
                    let a = v.sites[extra.sites[0]].offset;
                    if a[2] >= 0.
                        || a != [0., 0., a[2]]
                        || v.sites.iter().any(|s| s.offset[2] < a[2])
                        || v.sites[link.sites[0]].offset[2] <= 0.
                        || distinct & (1 << link.sites[1]) != 0
                    {
                        return Err("expected distinct axial contact and bridge sites".into());
                    }
                }
                if products.len()
                    != 5 + 2 * usize::from(axial.is_some()) + 10 * usize::from(extended)
                    || distinct.count_ones() != 4
                    || [anchor.sites[0], pair.sites[0]].contains(&bridge.sites[1])
                    || !symmetric.rates[0].unconditional()
                    || gated.rates.len() != 2
                    || gated.rates[1].on != 0.
                    || !gated.rates[1].unconditional()
                    || (0..2).any(|i| {
                        gated.rates[0].required[i]
                            != Condition {
                                states: Vec::new(),
                                occupied,
                                checked: occupied | 1 << gated.sites[1 - i],
                            }
                    })
                {
                    return Err("invalid surface network or conditional fallback".into());
                }
            }
            let a = offsets[anchor.sites[0]];
            let b = offsets[pair.sites[0]];
            if a[2] >= 0.
                || a != [0., 0., a[2]]
                || offsets.iter().any(|v| v[2] < a[2])
                || b[2] != 0.
                || b == [0.; 3]
                || pair.angles.theta != [Some(PI); 2]
                || pair.angles.phi != [None; 2]
                || pair.angles.omega != Some(0.)
                || pair.angles.normals != [[0., 0., 1.]; 2]
            {
                return Err(
                    "expected a downward anchor and a perpendicular symmetric pair site".into(),
                );
            }
        }
        Ok(Self {
            local: true,
            reservoir: Some(crate::reservoir::Reservoir::new(
                templates, dt, size, &products, false,
            )?),
            radius: products.iter().map(|p| p.radius).fold(0., f64::max),
            loop_cutoff: products.iter().map(|p| p.loop_cutoff).fold(0., f64::max),
            products,
            separation,
            max_move,
        })
    }

    pub fn rotating_sphere(
        rows: Vec<Reaction>,
        t: &[Template],
        dt: f64,
        size: Vec3,
        separation: f64,
        max_move: f64,
    ) -> Result<Self> {
        let [m, b] = t else {
            return Err("expected one spherical carrier and one body".into());
        };
        if !m.implicit
            || m.sites.len() != 1
            || m.d[0] <= 0.
            || m.d != [m.d[0], m.d[0], 0.]
            || m.dr != [0.; 3]
            || m.sites[0].offset[0] <= 0.
            || m.sites[0].offset[1..] != [0.; 2]
            || b.implicit
            || b.planar
            || !(3..=64).contains(&b.sites.len())
            || b.d[0] <= 0.
            || b.d != [b.d[0]; 3]
            || b.dr[0] <= 0.
            || b.dr != [b.dr[0]; 3]
            || max_move <= 0.
            || t.iter().any(|x| {
                x.transitions.is_some()
                    || x.mass <= 0.
                    || x.sites
                        .iter()
                        .any(|s| !s.states.is_empty() || s.offset == [0.; 3])
            })
        {
            return Err("expected an isotropic rotating body and a radial carrier".into());
        }
        crate::angles::validate_pose(b, &b.sites.iter().map(|s| s.offset).collect::<Vec<_>>())?;
        // The radial anchor is a channel, not a fixed product index.
        // Other interfaces may be spectators in a reduced network.
        let mut used = vec![false; b.sites.len()];
        let mut anchor = None;
        let mut products = Vec::new();
        for row in rows {
            let line = row.line;
            let p = Product::compile(row, t, dt, true, &products)
                .map_err(|e| format!("reaction line {line}: {e}"))?;
            if !matches!(p.kinds, [1, 0] | [1, 1])
                || !p.rates[0].unconditional()
                || p.radius >= size[0]
                || used[p.sites[0]]
                || (p.kinds[1] == 1 && used[p.sites[1]])
            {
                return Err("expected a radial capture and distinct soluble contacts".into());
            }
            used[p.sites[0]] = true;
            if p.kinds[1] == 1 {
                used[p.sites[1]] = true;
            } else if anchor.replace(p.sites[0]).is_some() {
                return Err("multiple radial captures for one rotating body".into());
            }
            products.push(p);
        }
        let a = b.sites[anchor.ok_or("missing radial capture")?].offset;
        let leg = crate::sphere::length(a);
        if b.sites.iter().any(|s| {
            let v = std::array::from_fn(|k| a[k] * (size[0] * 0.5 / leg - 1.) + s.offset[k]);
            crate::sphere::length(v) > size[0] * 0.5 + 1e-10
        }) {
            return Err("a site extends beyond the attachment sphere".into());
        }
        Ok(Self {
            local: true,
            reservoir: Some(crate::reservoir::Reservoir::new(
                t, dt, size, &products, true,
            )?),
            radius: products.iter().map(|p| p.radius).fold(0., f64::max),
            loop_cutoff: products.iter().map(|p| p.loop_cutoff).fold(0., f64::max),
            products,
            separation,
            max_move,
        })
    }

    pub fn two_sources(
        rows: Vec<Reaction>,
        t: &[Template],
        dt: f64,
        size: Vec3,
        separation: f64,
        max_move: f64,
    ) -> Result<Self> {
        let plane = &t[0];
        if max_move <= 0.
            || plane.check_overlap
            || plane.sites.len() != 1
            || plane.d[0] <= 0.
            || plane.d != [plane.d[0], plane.d[0], 0.]
            || plane.dr != [0.; 3]
            || plane.sites[0].offset[2] != 0.
            || t.iter().any(|x| {
                x.transitions.is_some()
                    || x.mass <= 0.
                    || x.sites.iter().any(|s| !s.states.is_empty())
            })
        {
            return Err("invalid inactive plane or body template".into());
        }
        for body in &t[1..] {
            if body.implicit
                || !(3..=64).contains(&body.sites.len())
                || body.d[0] <= 0.
                || body.d != [body.d[0]; 3]
                || body.dr != [body.dr[0]; 3]
            {
                return Err("expected two isotropic rigid bodies".into());
            }
            crate::angles::validate_pose(
                body,
                &body.sites.iter().map(|s| s.offset).collect::<Vec<_>>(),
            )?;
        }
        let mut products = Vec::new();
        let mut inactive = [false; 2];
        for row in rows {
            let line = row.line;
            let p = Product::compile(row, t, dt, true, &products)
                .map_err(|e| format!("reaction line {line}: {e}"))?;
            if p.kinds[0] == 0
                || !p.rates[0].unconditional()
                || products.iter().any(|other| other.matches(p.kinds, p.sites))
            {
                return Err("duplicate or conditional two-source product".into());
            }
            if p.kinds[1] == 0 {
                let flag = &mut inactive[p.kinds[0] - 1];
                if p.can_bind() || *flag {
                    return Err("expected one inactive plane rule per source".into());
                }
                *flag = true;
            }
            products.push(p);
        }
        if !inactive.iter().all(|&v| v) {
            return Err("missing inactive plane rules".into());
        }
        // The two inactive carrier rows were checked above. Neither
        // source depends on the number of remaining soluble products.
        Ok(Self {
            local: true,
            reservoir: Some(crate::reservoir::Reservoir::new(
                t, dt, size, &products, false,
            )?),
            radius: products.iter().map(|p| p.radius).fold(0., f64::max),
            loop_cutoff: products.iter().map(|p| p.loop_cutoff).fold(0., f64::max),
            products,
            separation,
            max_move,
        })
    }

    pub fn localization(
        rows: Vec<Reaction>,
        templates: &[Template],
        dt: f64,
        size: Vec3,
        spherical: bool,
    ) -> Result<Self> {
        if templates.len() >= 3 && templates[0].planar && !spherical {
            return explicit::compile(rows, templates, dt);
        }
        // The implicit surface comes first. The older explicit layout
        // lists two rods followed by the plane.
        // A single rod can capture an explicit lipid without any
        // soluble partner. Identify the plane from its template.
        if templates.len() < 2 {
            return Err("membrane localization requires a rod and a surface".into());
        }
        let plane = templates
            .iter()
            .position(|t| t.planar || t.implicit)
            .ok_or("missing localization surface")?;
        let m = &templates[plane];
        let rods = (0..templates.len()).filter(|&k| k != plane);
        let reference = &templates[usize::from(plane == 0)];
        let leg = reference
            .sites
            .iter()
            .map(|s| s.offset[2])
            .fold(0., f64::max);
        if !(m.planar || m.implicit)
            || m.sites.len() != 1
            || !m.sites[0].states.is_empty()
            || m.sites[0].offset[2] <= 0.
            || m.sites[0].offset != [0., 0., m.sites[0].offset[2]]
            || m.d[0] <= 0.
            || m.d != [m.d[0], m.d[0], 0.]
            || m.dr != [0.; 3]
            || m.mass <= 0.
            || leg <= 0.
            || rods.clone().any(|kind| {
                let t = &templates[kind];
                t.d != [t.d[0]; 3]
                    || t.dr != [t.dr[0]; 3]
                    || t.d[0] < m.d[0]
                    || (m.implicit && t.d[0] == m.d[0])
                    || t.planar
                    || t.implicit
                    || t.mass <= 0.
                    || t.sites.len() != 2
                    || t.sites.iter().any(|s| !s.states.is_empty())
            })
        {
            return Err("expected isotropic rods and compatible surface mobility".into());
        }
        let products = rows
            .into_iter()
            .map(|row| Product::compile(row, templates, dt, true, &[]))
            .collect::<Result<Vec<_>>>()?;
        let radius = products.first().ok_or("missing membrane reactions")?.radius;
        // Independent planar captures have per-template diffusion,
        // rotation and reaction kernels. A soluble join or shared
        // spherical carrier still uses the common nonrotating geometry.
        let independent = m.implicit && !spherical && products.iter().all(|p| p.kinds[1] == plane);
        if !independent
            && rods
                .clone()
                .any(|k| templates[k].d != reference.d || templates[k].dr != [0.; 3])
        {
            return Err("expected identical nonrotating rods for shared motion".into());
        }
        // Keep input column order, with a single lower anchor per kind
        // and a shared upper tip for any number of competing partners.
        let mut pairs = std::collections::BTreeSet::new();
        let mut attachments = vec![false; templates.len()];
        for p in &products {
            let [x, y] = p.kinds;
            if x == plane || x == y || p.radius != radius || !pairs.insert((x.min(y), x.max(y))) {
                return Err("expected distinct rod pairs and equal contact radii".into());
            }
            let offset = |side: usize| templates[p.kinds[side]].sites[p.sites[side]].offset;
            if y == plane {
                attachments[x] = true;
                let length = if independent {
                    templates[x].sites[1 - p.sites[0]].offset[2]
                } else {
                    leg
                };
                if length <= 0.
                    || offset(0) != [0., 0., -length]
                    || (independent
                        && templates[x].sites[1 - p.sites[0]].offset != [0., 0., length])
                {
                    return Err("expected a downward rod attachment".into());
                }
            } else if offset(0) != [0., 0., leg] || offset(1) != [0., 0., leg] {
                return Err("expected opposed soluble and surface sites on equal rods".into());
            }
        }
        if rods.clone().any(|k| !attachments[k]) {
            return Err("expected one attachment per rod".into());
        }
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

    pub(crate) fn extends_rates(&self, prior: &Self) -> bool {
        self.products
            .iter()
            .zip(&prior.products)
            .any(|(product, old)| product.rates.len() > old.rates.len())
    }

    pub fn compile(
        rows: Vec<Reaction>,
        templates: &[Template],
        dt: f64,
        (separation, max_move): (f64, f64),
        labels: std::collections::BTreeMap<String, Reaction>,
        compartment: bool,
        optimized: bool,
    ) -> Result<Self> {
        let transfer_only = compartment && rows.is_empty();
        if (rows.is_empty() && !compartment) || max_move <= 0. {
            return Err("expected a reversible site rule and positive displacement scale".into());
        }
        for t in templates {
            if t.planar
                || t.mass <= 0.
                || !(1..=64).contains(&t.sites.len())
                || (!transfer_only
                    && !optimized
                    && (t.sites.len() == 1
                        || (t.sites.len() <= 2 && t.sites.iter().any(|s| s.offset == [0.; 3]))))
                || t.d[0] <= 0.
                || t.d != [t.d[0]; 3]
                || t.dr != [t.dr[0]; 3]
            {
                return Err(if transfer_only || optimized {
                    "expected isotropic 3D bodies with 1 to 64 sites"
                } else {
                    "expected isotropic 3D bodies with 2 to 64 sites"
                }
                .into());
            }
            if t.sites.len() > 2 {
                crate::angles::validate_pose(
                    t,
                    &t.sites.iter().map(|s| s.offset).collect::<Vec<_>>(),
                )?;
            }
        }
        let mut products: Vec<Product> = vec![];
        let (mut radius, mut loop_cutoff) = (0f64, 0f64);
        // Several products may release the same stateful site. Compile the
        // free change once, but resolve each endpoint and kcat separately.
        let mut referenced = std::collections::BTreeSet::new();
        let mut channels = Vec::with_capacity(rows.len());
        for row in rows {
            if optimized {
                crate::reaction::PairRule::directions(row, &mut channels)?;
            } else {
                channels.push((row, false));
            }
        }
        for (mut row, reverse) in channels {
            let line = row.line;
            let reversible = optimized
                && row
                    .expression
                    .split_once("<->")
                    .is_some_and(|(_, rhs)| rhs.contains('+'));
            if reversible {
                row.expression = row.expression.replacen("<->", "->", 1);
            }
            let coupling = if let Some(label) = row.fields.remove("coupledrxnlabel") {
                let (name, change) = labels.get_key_value(&label).ok_or_else(|| {
                    format!("reaction line {line}: unknown state change label {label}")
                })?;
                referenced.insert(name);
                let mut fields = Fields::new();
                fields.insert("coupledrxnlabel".into(), label);
                fields.insert("kcat".into(), take(&mut row.fields, "kcat")?);
                Some((change.clone(), fields))
            } else {
                None
            };
            let change = (!row.expression.contains("<->")
                && row
                    .expression
                    .split_once("->")
                    .is_some_and(|(_, rhs)| rhs.contains('+')))
            .then(|| conversion(&mut row, templates, false))
            .transpose()
            .map_err(|e| format!("reaction line {line}: {e}"))?;
            if change.is_some() && coupling.is_some() {
                return Err("a transient contact cannot have a release reaction".into());
            }
            let mut product =
                Product::compile_geometry(row, templates, dt, false, &products, optimized)
                    .map_err(|e| format!("reaction line {line}: {e}"))?;
            product.contact_change = change.map(|c| ContactChange {
                reverse,
                reversible: reversible || reverse,
                ..c
            });
            if let Some((mut change, mut fields)) = coupling {
                // The same declaration was validated as a free switch.
                let observable = change.fields.remove("observelabel");
                let sites = std::array::from_fn(|i| Pattern {
                    kind: product.kinds[i],
                    site: product.sites[i],
                    state: product.states[i],
                });
                let c = crate::reaction::Coupling::compile(
                    change,
                    &mut fields,
                    templates,
                    sites,
                    &mut product.off,
                    dt,
                )?;
                let crate::reaction::ReleaseAction::Change(target) = c.action else {
                    return Err("expected coupled site change".into());
                };
                let side = usize::from(sites[1] == c.source);
                product.switch_on_release = Some(ReleaseSwitch {
                    observable,
                    side,
                    target,
                    chance: c.chance,
                    label: c.label,
                });
                product.rates[0].serial_off = product.off;
                product.release = -(-product.off * dt * 1e-6).exp_m1();
            }
            radius = radius.max(product.radius);
            loop_cutoff = loop_cutoff.max(product.loop_cutoff);
            if let Some(p) = products
                .iter_mut()
                .find(|p| p.matches_states(product.kinds, product.sites, product.states))
            {
                let reverse = p.sites != product.sites || p.kinds != product.kinds;
                p.merge(product, reverse, RateTable::Bulk)?;
            } else {
                products.push(product);
            }
        }
        if referenced.len() != labels.len() {
            return Err("unreferenced assembly state change label".into());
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
            let p = sim
                .particles
                .get(crate::turnover::point_slot(&sim.particles, e.particle)?)?;
            Some((p.kind, e.site, *p.states.get(e.site)?))
        };
        let a = end(key[0])?;
        let b = end(key[1])?;
        self.products.iter().position(|p| {
            let matches = |i: usize, (kind, site, state)| {
                p.kinds[i] == kind && p.sites[i] == site && p.states[i].is_none_or(|v| v == state)
            };
            (matches(0, a) && matches(1, b)) || (matches(0, b) && matches(1, a))
        })
    }
    pub fn lookup(&self, sim: &Simulation<'_>, key: Key) -> Option<&Product> {
        self.index(sim, key).map(|i| &self.products[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{complex::Complexes, Endpoint, Model};

    fn sample() -> Model {
        let mut model =
            Model::load("../sample_inputs/clathrin_coat/cooperative_flat_clat.dir/parms.inp")
                .unwrap();
        model.templates[0].copies = 6;
        model.templates[0].groups[0].0 = 6;
        model
    }

    #[test]
    fn compartment_center_exclusion_keeps_the_original_defaults() {
        let path = "../sample_inputs/compartment/clath_compartment.inp";
        for model in [
            Model::load(path).unwrap(),
            Model::load_optimized(path).unwrap(),
        ] {
            let assembly = model.assembly.as_ref().unwrap();
            let centers = assembly
                .products
                .iter()
                .filter(|p| !p.can_bind())
                .collect::<Vec<_>>();
            assert_eq!(centers.len(), 1);
            let p = centers[0];
            let site = &model.templates[p.kinds[0]].sites[p.sites[0]];
            assert!(p.symmetric());
            assert_eq!(site.name, "ref");
            assert_eq!(site.offset, [0.; 3]);
            assert_eq!(p.radius, 1.);
            assert_eq!(p.angles.normals, [[0., 0., 1.]; 2]);
            assert_eq!(p.angles.theta, [None; 2]);
            assert_eq!(p.angles.phi, [None; 2]);
            assert_eq!(p.angles.omega, None);
        }
    }

    #[test]
    fn rate_only_rows_use_serial_conversion_radius() {
        let model =
            Model::load("../sample_inputs/clathrin_pioneer/macro/parmsMacroRate.inp").unwrap();
        let products = &model.assembly.as_ref().unwrap().products;
        let mut counts = [0; 2];
        for product in products
            .iter()
            .filter(|p| p.kinds == [2, 2] && p.can_bind())
        {
            assert_eq!(product.radius, 5.);
            let index = usize::from(product.symmetric());
            let expected = [3.0470136388201654, 2. * 1.537041174754042][index];
            for rate in &product.rates[1..] {
                assert!(
                    (rate.on - expected).abs() < 1e-12,
                    "{} {}",
                    product.label,
                    rate.on
                );
                counts[index] += 1;
            }
        }
        assert_eq!(counts, [18, 9]);
    }

    #[test]
    fn single_rate_still_respects_an_ancillary_state_or_bond() {
        let model = sample();
        let sim = Simulation::new(&model, 123).unwrap();
        let mut p = sample().assembly.unwrap().products.remove(0);
        let a = Endpoint::new(0, p.sites[0]);
        let b = Endpoint::new(1, p.sites[1]);
        let aux = (a.site + 1) % 3;
        p.rates.truncate(1);
        p.rates[0].required = Default::default();
        for key in [[a, b], [b, a]] {
            assert_eq!(p.rate(&sim, key).unwrap().on, p.rates[0].on);
        }
        p.rates[0].required[0]
            .states
            .push((aux, sim.particles[0].states[aux] ^ 1));
        assert!(p.rate(&sim, [a, b]).is_none());
        p.rates[0].required[0] = Condition {
            checked: 1 << aux,
            occupied: 1 << aux,
            ..Condition::default()
        };
        assert!(p.rate(&sim, [b, a]).is_none());
    }

    #[test]
    fn historical_rate_classes_and_units() {
        for variant in ["10x", "coop_none"] {
            let path=format!("../sample_inputs/clathrin_coat/cooperative_flat_clat.dir/parms_kd100_{variant}.inp");
            let model = Model::load_legacy(path, "clat", 100).unwrap();
            let products = &model.assembly.as_ref().unwrap().products;
            assert_eq!(products.len(), 6);
            let mut classes = [0; 3];
            for p in products {
                assert_eq!(p.off, 1.00022);
                assert_eq!(p.loop_cutoff, 5.);
                for rate in &p.rates {
                    let occupied = rate.required.iter().filter(|c| c.occupied != 0).count();
                    classes[occupied] += 1;
                    let base = if p.symmetric() { 2. * 0.01661 } else { 0.0332 };
                    let expected = if variant == "10x" {
                        base * [1., 10., 100.][occupied]
                    } else {
                        base
                    };
                    assert!(
                        (rate.on - expected).abs() < 1e-12,
                        "{variant} {} {occupied} {}",
                        p.label,
                        rate.on
                    );
                }
            }
            assert_eq!(classes, [6, 18, 21]);
        }
    }

    #[test]
    fn every_auxiliary_configuration_in_both_orders() {
        let mut model = sample();
        let products = &mut model.assembly.as_mut().unwrap().products;
        assert_eq!(
            products.iter().map(|p| p.rates.len()).collect::<Vec<_>>(),
            [6, 6, 6, 9, 9, 9]
        );
        // Distinguish conditions even though the original file uses equal
        // rates. A missing constraint or swapped endpoint changes the result.
        for p in products.iter_mut() {
            assert_eq!(p.observable.as_deref(), Some("leg"));
            assert_eq!(p.loop_cutoff, 5.);
            let symmetric = p.symmetric();
            for r in &mut p.rates {
                let [x, y] = r.required.each_ref().map(|c| c.occupied != 0);
                r.on = match (x, y) {
                    (false, false) => 1.,
                    (true, false) if !symmetric => 2.,
                    (false, true) | (true, false) => 3.,
                    (true, true) => 4.,
                };
            }
        }
        let mut sim = Simulation::new(&model, 123).unwrap();
        for p in &model.assembly.as_ref().unwrap().products {
            let [x, y] = p.sites;
            let a = Endpoint::new(0, x);
            let b = Endpoint::new(1, y);
            let mut aux = vec![];
            for e in [a, b] {
                for site in 0..3 {
                    if site != e.site {
                        aux.push(Endpoint { site, ..e });
                    }
                }
            }
            for mask in 0..16 {
                let edges: Vec<_> = aux
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask & (1 << i) != 0)
                    .map(|(i, &end)| (end, Endpoint::new(2 + i as u64, 0)))
                    .collect();
                // Compare the history of both oriented endpoints to the
                // actual component at each prefix of the four joins.
                let mut history = vec![];
                for i in 0..edges.len() {
                    sim.complexes =
                        Complexes::build(&model, &sim.particles, edges[..i].iter().copied())
                            .unwrap();
                    let d = sim.encounter_mobility([a, b]).unwrap();
                    history.push((d, p.rate(&sim, [a, b]).unwrap().on));
                }
                history.reverse();
                sim.complexes = Complexes::build(&model, &sim.particles, edges).unwrap();
                let expected = match mask {
                    0 => 1.,
                    1..=3 if x != y => 2.,
                    1..=4 | 8 | 12 => 3.,
                    _ => 4.,
                };
                for key in [[a, b], [b, a]] {
                    assert_eq!(
                        sim.prior_join_kernels(key).collect::<Vec<_>>(),
                        history,
                        "{key:?} mask {mask}"
                    );
                    assert_eq!(
                        p.rate(&sim, key).unwrap().on,
                        expected,
                        "{key:?} mask {mask}"
                    );
                }
            }
        }
    }

    #[test]
    fn carrier_and_explicit_occupancy_in_both_orders() {
        let model = Model::load("../sample_inputs/clathrin_pioneer/ap2cla/parms.inp").unwrap();
        let mut sim = Simulation::new(&model, 123).unwrap();
        let products = &model.assembly.as_ref().unwrap().products;
        assert_eq!(products.len(), 11);
        for attached in [false, true] {
            sim.sites.attached[0] = attached;
            for p in products.iter().filter(|p| p.kinds == [1, 2]) {
                let a = Endpoint::new(0, 1);
                let b = Endpoint::new(18, p.sites[1]);
                for key in [[a, b], [b, a]] {
                    assert_eq!(
                        p.rate(&sim, key).unwrap().on,
                        if attached { 1. } else { 0. }
                    );
                }
            }
        }
        for mask in 0..64 {
            // Three explicit targets on each of the first two indirect bodies.
            let edges = (0..6).filter(|i| mask & (1 << i) != 0).map(|i| {
                (
                    Endpoint::new(18 + i / 3, 3 + (i % 3) as usize),
                    Endpoint::new(i, 1),
                )
            });
            sim.complexes = Complexes::build(&model, &sim.particles, edges).unwrap();
            for p in products
                .iter()
                .filter(|p| p.kinds == [2, 2] && p.can_bind())
            {
                let a = Endpoint::new(18, p.sites[0]);
                let b = Endpoint::new(19, p.sites[1]);
                for key in [[a, b], [b, a]] {
                    let rate = p.rate(&sim, key).unwrap();
                    assert_eq!(
                        rate.on,
                        if mask == 0 { 0.277 } else { 30. },
                        "{key:?} {mask}"
                    );
                }
            }
        }
    }

    #[test]
    fn highest_site_bit_is_distinct_and_duplicate_requirements_fail() {
        let mut model = sample();
        let t = &mut model.templates[0];
        t.groups[0].1.resize(64, 0);
        while t.sites.len() < 64 {
            let mut site = t.sites[0].clone();
            site.name = format!("s{}", t.sites.len());
            t.sites.push(site);
        }
        let parse = |fields: &str| {
            let before = format!("clat(cd1,{fields})");
            let after = format!("clat(cd1!1,{fields})");
            parse_end(&before, &after, &model.templates)
        };
        let (_, c, _, order) = parse("cd2,s63!*").unwrap();
        assert_eq!(order, [1, 63]);
        assert_eq!(parse("s63!*,cd2").unwrap().3, [63, 1]);
        assert_eq!(c.occupied, 1 << 63);
        assert_eq!(c.checked, (1 << 63) | 2);
        let mut sim = Simulation::new(&model, 123).unwrap();
        let a = Endpoint::new(0, 0);
        assert!(!c.matches(&sim, a));
        sim.complexes = Complexes::build(
            &model,
            &sim.particles,
            [(Endpoint::new(0, 63), Endpoint::new(1, 0))],
        )
        .unwrap();
        assert!(c.matches(&sim, a));
        for fields in [
            "cd1",
            "cd1!*",
            "cd2,cd2!*",
            "cd2,cd2",
            "s63!*,s63!*",
            "missing",
        ] {
            assert!(parse(fields).is_err(), "{fields}");
        }
    }
}
