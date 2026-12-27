//! Binding and conversion against individually counted implicit lipid states.
use super::{
    Assembly, ContactChange, Pattern, Product, RateTable, Reaction, Result, Simulation, Template,
    Vec3,
};
use crate::{reaction::PairRule, Endpoint, Model};

fn lipid(name: &str, t: &Template) -> bool {
    name.split_once('(').is_some_and(|(n, _)| n == t.name)
}

fn bind_first(text: &str) -> Result<String> {
    let end = text.find([',', ')']).ok_or("missing encounter site")?;
    Ok(format!("{}!1{}", &text[..end], &text[end..]))
}

// The input may suppress the bound lipid's state label. It still consumes
// the named reactant pool, and each bound product remembers that pool.
fn declaration(
    mut row: Reaction,
    reverse: bool,
    templates: &[Template],
) -> Result<(Reaction, Option<ContactChange>, bool)> {
    let carrier = &templates[0];
    let reversible = row.expression.contains("<->");
    let (left, right) = row
        .expression
        .split_once("<->")
        .or_else(|| row.expression.split_once("->"))
        .ok_or("expected lipid association or conversion")?;
    let (a, b) = left.split_once('+').ok_or("expected two participants")?;
    let swapped = lipid(a, carrier);
    let (protein, source) = if swapped { (b, a) } else { (a, b) };
    if !lipid(source, carrier) {
        return Ok((row, None, false));
    }
    let mut from = Pattern::parse(source, templates)?;
    if from.state.is_none() {
        from.state = Some(0);
    }
    let s = &carrier.sites[0];
    let state = &s.states[from.state.unwrap()];
    let active = format!("{}({}~{state})", carrier.name, s.name);
    let (bound, change, unnamed) = if let Some((x, y)) = right.split_once('+') {
        let (c, target) = if swapped { (y, x) } else { (x, y) };
        let to = Pattern::parse(target, templates)?;
        if c != protein
            || to.kind != 0
            || to.site != 0
            || to.state == from.state
            || row.fields.insert("offratekb".into(), "0".into()).is_some()
        {
            return Err("expected a single implicit state change and unchanged catalyst".into());
        }
        (
            bind_first(protein)?,
            Some(ContactChange {
                side: 1,
                target: to.state.ok_or("missing product lipid state")?,
                reverse,
                reversible: reverse || reversible,
            }),
            false,
        )
    } else {
        let (x, y) = right.split_once('.').ok_or("expected bound lipid")?;
        let (c, d) = if swapped { (y, x) } else { (x, y) };
        let unnamed = format!("{}({}!1)", carrier.name, s.name);
        if !reversible || (d != unnamed && d != bind_first(&active)?) {
            return Err("inconsistent bound lipid state".into());
        }
        (c.to_owned(), None, d == unnamed)
    };
    row.expression = format!("{protein}+{active}<->{bound}.{}", bind_first(&active)?);
    Ok((row, change, unnamed))
}

impl Assembly {
    pub(crate) fn lipid_network(
        rows: Vec<Reaction>,
        templates: &[Template],
        dt: f64,
        size: Vec3,
        (separation, max_move): (f64, f64),
    ) -> Result<Self> {
        let lipid = &templates[0];
        if lipid.sites.len() != 1
            || lipid.sites[0].states.is_empty()
            || lipid.sites[0].offset != [0.; 3]
            || lipid.d[0] <= 0.
            || lipid.d != [lipid.d[0], lipid.d[0], 0.]
            || lipid.dr != [0.; 3]
            || max_move <= 0.
            || templates.iter().skip(1).any(|t| {
                t.planar
                    || t.implicit
                    || t.fiber
                    || t.d[0] <= 0.
                    || t.d != [t.d[0]; 3]
                    || t.dr != [t.dr[0]; 3]
                    || !(1..=64).contains(&t.sites.len())
                    || t.transitions.is_some()
            })
        {
            return Err(
                "expected isotropic proteins and a centered multi-state implicit lipid in a box"
                    .into(),
            );
        }
        let mut channels = Vec::new();
        for row in rows {
            PairRule::directions(row, &mut channels)?;
        }
        let mut products: Vec<Product> = vec![];
        let mut sites = vec![None; templates.len()];
        let mut radius = 0f64;
        let mut loop_cutoff = 0f64;
        for (row, reverse) in channels {
            let line = row.line;
            let (row, change, unnamed) = declaration(row, reverse, templates)
                .map_err(|e| format!("reaction line {line}: {e}"))?;
            let mut product = Product::compile_geometry(row, templates, dt, false, &products, true)
                .map_err(|e| format!("reaction line {line}: {e}"))?;
            if change.is_some() && product.observable.is_some() {
                return Err(
                    "multi-state lipid conversions with an observable are unsupported".into(),
                );
            }
            product.contact_change = change;
            product.unnamed_carrier = unnamed;
            let surface = product.kinds[1] == 0;
            if surface {
                let angles = product.angles;
                if product.kinds[0] == 0
                    || angles.theta != [None; 2]
                    || angles.phi != [None; 2]
                    || angles.omega.is_some()
                {
                    return Err(
                        "a centered lipid requires unconstrained angles and a soluble partner"
                            .into(),
                    );
                }
                let site = &mut sites[product.kinds[0]];
                if site
                    .replace(product.sites[0])
                    .is_some_and(|s| s != product.sites[0])
                {
                    return Err("one membrane-facing site per soluble template is required".into());
                }
            }
            radius = radius.max(product.radius);
            loop_cutoff = loop_cutoff.max(product.loop_cutoff);
            if let Some(prior) = products
                .iter_mut()
                .find(|p| p.matches_states(product.kinds, product.sites, product.states))
            {
                let swapped = prior.kinds != product.kinds || prior.sites != product.sites;
                prior.merge(
                    product,
                    swapped,
                    if surface {
                        RateTable::Lipid
                    } else {
                        RateTable::Bulk
                    },
                )?;
            } else {
                products.push(product);
            }
        }
        if sites.iter().skip(1).all(Option::is_none) {
            return Err("no lipid reaction".into());
        }
        let reservoir = Some(crate::reservoir::Reservoir::build(
            templates, dt, size, &products, false, true,
        )?);
        Ok(Self {
            local: true,
            reservoir,
            products,
            radius,
            loop_cutoff,
            separation,
            max_move,
        })
    }
    pub(crate) fn initial_lipids(&self, model: &Model) -> Vec<usize> {
        let t = &model.templates[0];
        let mut counts = vec![0; t.sites[0].states.len()];
        for (copies, states) in &t.groups {
            counts[states[0]] += copies;
        }
        counts
    }
}

impl Product {
    pub(crate) fn lipid_rate(&self, sim: &Simulation<'_>, slot: usize) -> Option<usize> {
        let p = &sim.particles[slot];
        if p.kind != self.kinds[0] || self.states[0].is_some_and(|s| p.states[self.sites[0]] != s) {
            return None;
        }
        let endpoint = Endpoint {
            particle: p.id,
            site: self.sites[0],
        };
        self.rate_index(|condition, side| side == 1 || condition.matches(sim, endpoint))
    }
}

impl Simulation<'_> {
    pub(crate) fn validate_lipid_pools(&self) -> Result<()> {
        let rule = self.model.assembly.as_ref().unwrap();
        let initial = rule.initial_lipids(self.model);
        let mut observed = self.sites.free_lipids.clone();
        if observed.len() != initial.len()
            || self.sites.lipid_products.len() != self.population()
            || self.sites.attached.len() != self.population()
        {
            return Err("incomplete implicit lipid pools".into());
        }
        for (i, &channel) in self.sites.lipid_products.iter().enumerate() {
            if channel.is_some() != self.sites.attached[i] {
                return Err("unmatched lipid product".into());
            }
            if let Some(index) = channel {
                let p = &self.particles[i];
                let product = rule
                    .products
                    .get(index)
                    .filter(|r| {
                        r.kinds == [p.kind, 0]
                            && r.contact_change.is_none()
                            && r.states[0].is_none_or(|s| s == p.states[r.sites[0]])
                            && self
                                .partner(Endpoint {
                                    particle: p.id,
                                    site: r.sites[0],
                                })
                                .is_none()
                    })
                    .ok_or("incompatible bound lipid product")?;
                let n = &mut observed[product.states[1].unwrap()];
                *n = n.checked_add(1).ok_or("invalid bound lipid count")?;
            }
        }
        // Conversions conserve totals separately within each connected
        // set of lipid states. Unrelated states cannot gain or lose lipids.
        let mut group: Vec<_> = (0..initial.len()).collect();
        for r in &rule.products {
            if let Some(change) = r.contact_change {
                let from = group[r.states[1].unwrap()];
                let to = group[change.target];
                for k in &mut group {
                    if *k == from {
                        *k = to;
                    }
                }
            }
        }
        let totals = |counts: &[usize]| -> Result<Vec<usize>> {
            let mut sums = vec![0usize; group.len()];
            for (&n, &idx) in counts.iter().zip(&group) {
                sums[idx] = sums[idx]
                    .checked_add(n)
                    .ok_or("invalid implicit state count")?;
            }
            Ok(sums)
        };
        if totals(&observed)? != totals(&initial)? {
            return Err("unbalanced implicit lipid states".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assembly::Association, complex::Complexes, selection::Selection};

    // Draw through the actual candidate scan. Only event selection is forced.
    fn encounter(sim: &mut Simulation<'_>, i: usize, frozen: &mut [bool]) -> Result<usize> {
        let plane = sim.model.reservoir().unwrap();
        let mut scan = Selection::new(true);
        let mut free = sim.surface_free().unwrap();
        sim.scan_capture(plane, i, false, free, &mut scan)?;
        let Some(Association::Surface(_, contact)) = scan.picked else {
            return Err("missing surface reaction".into());
        };
        sim.attach_site(plane, contact, i, sim.members(i), frozen, &mut free)?;
        assert_eq!(sim.surface_free(), Some(free));
        assert!(frozen[i]);
        Ok(free)
    }

    #[test]
    #[ignore = "uses the original embedded NERDSS model staged by upstream_cases.pbs"]
    fn upstream_lipid_matrix() -> Result<()> {
        let mut model = Model::load_optimized(std::env::var("GROOVE_LIPID_MATRIX").unwrap())?;
        model.force_events(true, true);
        model.exchange = crate::archive::Format::Json;
        let rule = model.assembly.as_ref().unwrap();
        let mut sim = Simulation::new(&model, 123)?;
        let rates = |sim: &Simulation<'_>, i: usize| {
            rule.products
                .iter()
                .filter(|r| r.kinds[1] == 0)
                .filter_map(|r| {
                    let v = r.lipid_rate(sim, i)?;
                    Some((
                        r.states[1]?,
                        r.serial_rates().nth(v)?.0,
                        r.contact_change.map(|c| (c.target, c.reverse)),
                    ))
                })
                .collect::<Vec<_>>()
        };
        let low = [1., 1.];
        let high = [2., 0.5];
        assert_eq!(rates(&sim, 0), vec![(0, low, None), (1, low, None)]);
        assert_eq!(rates(&sim, 10), vec![(0, low, None)]);
        assert!(rates(&sim, 20).is_empty() && rates(&sim, 30).is_empty());
        sim.complexes = Complexes::build(
            &model,
            &sim.particles,
            [(0, 1), (10, 20), (30, 31)].map(|(a, b)| (Endpoint::new(a, 1), Endpoint::new(b, 1))),
        )?;
        assert_eq!(
            rates(&sim, 0),
            vec![(0, low, None), (1, high, None), (2, [3., 0.5], None)]
        );
        assert_eq!(rates(&sim, 10), vec![(0, high, None)]);
        assert_eq!(rates(&sim, 20), vec![(1, high, None)]);
        assert_eq!(
            rates(&sim, 30),
            vec![
                (0, [1., 0.], Some((1, false))),
                (1, [1., 0.], Some((0, true)))
            ]
        );
        sim.particles[30].states[0] = 1;
        assert!(rates(&sim, 30).is_empty());
        sim.particles[30].states[0] = 0;
        println!("Three lipid states, free/occupied auxiliary sites, both intrinsic rates, X/Y and both directions agree");

        let mut frozen = vec![false; 40];
        for (i, x) in [(30, 0.), (31, -3.)] {
            let p = &mut sim.particles[i];
            p.center = [x, 0., -48.];
            p.offsets = vec![[1., 0., 0.], [-1., 0., 0.]];
            if i == 31 {
                p.offsets.reverse();
            }
        }
        assert_eq!(encounter(&mut sim, 30, &mut frozen)?, 100);
        assert_eq!(sim.sites.free_lipids, [99, 1, 0]);
        assert_eq!(sim.surface_bound(), 0);
        sim.validate_lipid_pools()?;
        // Start with P present to exercise the reverse direction in isolation.
        sim.sites.free_lipids = vec![0, 100, 0];
        frozen.fill(false);
        assert_eq!(encounter(&mut sim, 30, &mut frozen)?, 100);
        assert_eq!(sim.sites.free_lipids, [1, 99, 0]);
        assert_eq!(sim.surface_bound(), 0);
        sim.validate_lipid_pools()?;
        sim.sites.free_lipids = vec![0, 99, 1];
        assert!(sim.validate_lipid_pools().is_err());
        println!(
            "Catalysis U -> P and P -> U leaves both partners mobile, Q is separately conserved"
        );

        let mut sim = Simulation::new(&model, 123)?;
        sim.step()?;
        sim.sites.free_lipids = vec![0, 100, 0];
        sim.particles[0].center = [0., 0., -48.];
        sim.particles[0].offsets = vec![[0., 0., -1.], [1., 0., 0.]];
        frozen.fill(false);
        assert_eq!(encounter(&mut sim, 0, &mut frozen)?, 99);
        assert_eq!(sim.sites.free_lipids, [0, 99, 0]);
        let bound = sim.sites.lipid_products[0].unwrap();
        assert_eq!(rule.products[bound].states[1], Some(1));
        let cut = sim.snapshot();
        assert!(cut.starts_with("NERDSS-RS 56 "));
        let mut restored = Simulation::decode(&model, &cut)?;
        assert_eq!(restored.snapshot(), cut);
        let dir = std::path::PathBuf::from(std::env::var_os("GROOVE_LIPID_MATRIX").unwrap())
            .with_file_name("bound");
        std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
        sim.publish_cpp(&dir, false).map_err(|e| e.to_string())?;
        let mut archive = Simulation::import_cpp_with_rng(
            &model,
            dir.join("restart.json"),
            dir.join("rng_state"),
        )?;
        assert_eq!(archive.sites.lipid_products, sim.sites.lipid_products);
        assert_eq!(archive.sites.free_lipids, sim.sites.free_lipids);
        archive.release_anchors(model.reservoir().unwrap(), &mut frozen)?;
        assert_eq!(archive.sites.free_lipids, [0, 100, 0]);
        assert_eq!(archive.surface_bound(), 0);
        archive.validate_lipid_pools()?;
        println!("JSON preserved a bound P when the same site also recognizes U and Q");
        restored.release_anchors(model.reservoir().unwrap(), &mut frozen)?;
        assert_eq!(restored.sites.free_lipids, [0, 100, 0]);
        assert_eq!(restored.surface_bound(), 0);
        restored.validate_lipid_pools()?;
        println!("Captured P and restored P after a bound native checkpoint and dissociation");
        Ok(())
    }
}
