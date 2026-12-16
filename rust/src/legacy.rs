//! State-only importer for the serial write_restart.cpp layout at 8159fc9.
//! The supplied Model owns all parameters and rules. The stream is supplied separately.
use crate::{
    input::{finite, Vec3},
    math::Rng,
    read,
    simulation::Particle,
    Model, Result, Simulation,
};
use std::{path::Path, str::Lines};

#[path = "legacy_pairs.rs"]
mod pairs;

struct Rows<'a>(Lines<'a>);
impl<'a> Rows<'a> {
    fn row(&mut self) -> Result<&'a str> {
        self.0
            .next()
            .map(str::trim)
            .ok_or_else(|| "truncated C++ restart".into())
    }
    fn fields<const N: usize>(&mut self) -> Result<[&'a str; N]> {
        let line = self.row()?;
        line.split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| format!("expected {N} fields in {line}"))
    }
    fn expect(&mut self, s: &str) -> Result<()> {
        let row = self.row()?;
        if row != s {
            return Err(format!("expected {s}, found {row}"));
        }
        Ok(())
    }
    fn list(&mut self) -> Result<Vec<&'a str>> {
        let mut row = self.row()?.split_whitespace();
        let n = index(row.next().ok_or("missing list length")?)?;
        let values: Vec<_> = row.collect();
        if n != values.len() {
            return Err("invalid C++ list length".into());
        }
        Ok(values)
    }
    fn indices(&mut self) -> Result<Vec<usize>> {
        self.list()?.into_iter().map(index).collect()
    }
    fn finish(self) -> Result<()> {
        if self.0.into_iter().any(|s| !s.trim().is_empty()) {
            return Err("extra C++ section data".into());
        }
        Ok(())
    }
    fn vector(&mut self) -> Result<Vec3> {
        let [a, b, c] = self.fields()?;
        Ok([finite(a)?, finite(b)?, finite(c)?])
    }
}
fn index(s: &str) -> Result<usize> {
    s.parse().map_err(|_| format!("invalid index {s}"))
}

// C++ keeps one ordered sampling list per type. Native removal filters
// one global permutation by type and state. Replace just the positions of
// each removable type so ordinary storage order stays on v2 when possible.
fn removal_order(
    model: &Model,
    particles: &[Particle],
    pools: Vec<Vec<usize>>,
) -> Result<Vec<usize>> {
    let mut seen = vec![false; particles.len()];
    let mut ordered = Vec::with_capacity(pools.len());
    for (kind, slots) in pools.into_iter().enumerate() {
        for &slot in &slots {
            if particles.get(slot).is_none_or(|p| p.kind != kind) || seen[slot] {
                return Err("invalid C++ monomer list membership".into());
            }
            seen[slot] = true;
        }
        let removable = model.rules.removal.iter().any(|(p, _)| p.kind == kind);
        ordered.push(removable.then(|| slots.into_iter()));
    }
    let mut order = Vec::new();
    for (i, p) in particles.iter().enumerate() {
        if let Some(pool) = &mut ordered[p.kind] {
            let slot = pool.next().ok_or("incomplete C++ monomer list")?;
            if slot != i {
                if order.is_empty() {
                    order.extend(0..particles.len());
                }
                order[i] = slot;
            }
        }
    }
    Ok(order)
}

impl Model {
    pub(crate) fn serial_species_count(&self) -> usize {
        self.templates
            .iter()
            .map(|t| t.sites[0].states.len().max(1))
            .sum()
    }

    pub(crate) fn serial_site_change(&self, kind: usize, state: usize) -> Option<usize> {
        let matches = |p: crate::reaction::Pattern| p.kind == kind && p.state == Some(state);
        match &self.rules.pair {
            Some(rules) => rules
                .serial_changes()
                .iter()
                .position(|c| matches(c.source))
                .map(|i| rules.entries.len() + i),
            None => self.rules.changes.iter().position(|c| matches(c.from)),
        }
    }
    pub(crate) fn serial_site_lists(
        &self,
        offsets: &[usize],
        kind: usize,
        state: usize,
    ) -> (Vec<usize>, Vec<usize>) {
        let mut partners = Vec::new();
        let mut indices = Vec::new();
        if let Some(rules) = &self.rules.pair {
            for (i, rule) in rules.entries.iter().enumerate() {
                let ids = rule
                    .reactants
                    .map(|p| offsets[p.kind] + p.state.unwrap_or(0));
                if let Some(pos) = ids.iter().position(|&j| j == offsets[kind] + state) {
                    partners.push(ids[1 - pos]);
                    indices.push(i);
                }
            }
        }
        partners.sort_unstable();
        (partners, indices)
    }
    // Serial point checkpoints number states consecutively over all types,
    // including a single unnamed state for a stateless site.
    pub(crate) fn serial_state_offsets(&self) -> Vec<usize> {
        let mut next = 0;
        self.templates
            .iter()
            .map(|t| {
                let base = next;
                next += t.sites[0].states.len().max(1);
                base
            })
            .collect()
    }
}

impl<'a> Simulation<'a> {
    /// Import supported single-site point particles and their iteration.
    /// Kinetics come from the provided model. This starts a fresh RNG stream.
    pub fn import_cpp(model: &'a Model, path: impl AsRef<Path>, seed: u32) -> Result<Self> {
        Self::import_with_rng(model, path.as_ref(), Rng::new(seed))
    }

    /// Restore supported points and a matching serial GSL MT19937 state.
    /// The state file contains no iteration or model identifier. Both files
    /// must come from the same run and step.
    pub fn import_cpp_with_rng(
        model: &'a Model,
        path: impl AsRef<Path>,
        rng: impl AsRef<Path>,
    ) -> Result<Self> {
        Self::import_with_rng(model, path.as_ref(), Rng::read_gsl(rng.as_ref())?)
    }
    fn import_with_rng(model: &'a Model, path: &Path, rng: Rng) -> Result<Self> {
        let planar = model.is_planar();
        let flag = if planar { "1" } else { "0" };
        if model.uses_dynamic_pairs() && !model.supports_serial_pairs() {
            return Err(
                "C++ pair import requires fixed point pairs with single-character states and any coupled changes declared after binding".into(),
            );
        }
        if model
            .templates
            .iter()
            .any(|t| t.sites.len() != 1 || t.sites[0].offset != [0.; 3])
        {
            return Err("C++ import requires single-site point particles".into());
        }
        let text = read(path)?;
        let mut sections = text.split('#');
        if sections.next() != Some("") {
            return Err("invalid C++ restart".into());
        }
        let mut section = |name: &str| -> Result<Rows<'_>> {
            let mut rows = Rows(sections.next().ok_or("missing restart section")?.lines());
            rows.expect(name)?;
            Ok(rows)
        };
        let params = section("Parameters--update these for restart")?;
        let parameter = |name: &str| -> Result<&str> {
            params
                .0
                .clone()
                .filter_map(|line| line.split_once('='))
                .find(|(k, _)| k.trim() == name)
                .map(|(_, v)| v.trim())
                .ok_or_else(|| format!("missing {name}"))
        };
        let iteration = parameter("currItr")?
            .parse::<u64>()
            .map_err(|_| "invalid currItr")?;
        if iteration > model.last_iteration()
            || index(parameter("numMolTypes")?)? != model.templates.len()
            || index(parameter("numLipids")?)? != model.serial_lipids()
            || finite(parameter("timestep")?)? != model.dt
            || Rows(parameter("simulDimensions")?.lines()).vector()? != model.size
        {
            return Err("incompatible C++ iteration, geometry or timestep".into());
        }
        let geometry = parameter("implicitLipidsParams")?
            .split_whitespace()
            .collect::<Vec<_>>();
        let compatible = match (geometry.as_slice(), model.sphere_radius()) {
            (["0", "0", "0", "1", radius, "0", _], Some(r)) => finite(radius)? == r,
            (["0", mode, "1", "0", _, "0", _], None) => *mode == flag,
            _ => false,
        };
        if !compatible {
            return Err("incompatible C++ boundary geometry".into());
        }
        let mut templates = section("MolTemplates")?;
        let counts = templates
            .row()?
            .split_whitespace()
            .map(index)
            .collect::<Result<Vec<_>>>()?;
        if counts.len() != model.templates.len() + 1 || counts[0] != model.templates.len() {
            return Err("invalid type counts".into());
        }
        let offsets = model.serial_state_offsets();
        let mut pools = Vec::new();
        templates.row()?; // relative site lookup
        templates.row()?; // total states
        for (i, t) in model.templates.iter().enumerate() {
            let [id, name] = templates.fields()?;
            if index(id)? != i || name != t.name {
                return Err("template order mismatch".into());
            }
            templates.row()?; // copies, mass and radius
            let flags = templates.fields::<11>()?;
            if flags[..2] != [if t.planar { "1" } else { "0" }, "0"]
                || flags[4..6] != ["0", "0"]
                || flags[7..10] != ["0", "0", "0"]
            {
                return Err("unsupported C++ template options".into());
            }
            if templates.vector()? != [0.; 3]
                || templates.vector()? != t.d
                || templates.vector()? != t.dr
            {
                return Err("template geometry or diffusion mismatch".into());
            }
            if let Some(rules) = &model.rules.pair {
                pairs::check_partners(&mut templates, rules, i)?;
            } else {
                templates.expect("0")?;
            }
            let bonds = index(templates.row()?)?;
            for _ in 0..bonds {
                templates.fields::<2>()?;
            }
            templates.expect("1")?;
            let site = &t.sites[0];
            if templates.fields::<2>()?[1] != site.name
                || templates.vector()? != site.offset
                || index(templates.row()?)? != site.states.len().max(1)
            {
                return Err("site mismatch".into());
            }
            for j in 0..site.states.len().max(1) {
                let label = site.states.get(j).map_or("\0", String::as_str);
                let [absolute, name] = templates.fields()?;
                if index(absolute)? != offsets[i] + j || name != label {
                    return Err("state mismatch".into());
                }
                if model.rules.pair.is_some() {
                    let (partners, indices) = model.serial_site_lists(&offsets, i, j);
                    let mut stored = templates.indices()?;
                    stored.sort_unstable();
                    if stored != partners || templates.indices()? != indices {
                        return Err("C++ site partner or rule index mismatch".into());
                    }
                    templates.expect("0")?;
                    if let Some(index) = model.serial_site_change(i, j) {
                        templates.expect(&format!("1 {index} -1"))?;
                    } else {
                        templates.expect("0")?;
                    }
                } else {
                    for _ in 0..4 {
                        templates.row()?;
                    }
                }
            }
            templates.row()?; // sites with states
            let mut row = templates.row()?.split_whitespace();
            let n = index(row.next().ok_or("missing C++ monomer list")?)?;
            let slots = row.map(index).collect::<Result<Vec<_>>>()?;
            if n != slots.len() || n > counts[i + 1] {
                return Err("invalid C++ monomer list length".into());
            }
            pools.push(slots);
        }
        if templates.0.any(|s| !s.trim().is_empty()) {
            return Err("extra template data".into());
        }
        if let Some(rules) = &model.rules.pair {
            if index(parameter("numTotalSpecies")?)?
                != model.serial_species_count() + rules.entries.len()
            {
                return Err("invalid C++ species count".into());
            }
            if counts[1..]
                .iter()
                .zip(&model.templates)
                .any(|(&n, t)| t.planar && n != t.copies)
            {
                return Err("wrong C++ planar pair population".into());
            }
            let rows = [
                section("Reactions")?,
                section("All Molecules and coordinates")?,
                section("All Complexes and their components")?,
                section("Observables")?,
                section("counterArrays.NLoops .nCancels")?,
                section("counterArrays.bindPairList")?,
            ];
            if sections.next().is_some() {
                return Err("extra C++ restart sections".into());
            }
            return pairs::import(model, rules, iteration, rng, &counts[1..], rows);
        }
        let mut reactions = section("Reactions")?;
        let [_, forward, back, source, transmission, _] = reactions.fields()?;
        if index(forward)? != model.rules.changes.len()
            || index(source)? != model.rules.sources.len() + model.rules.removal.len()
            || back != "0"
            || transmission != "0"
        {
            return Err("reaction class mismatch".into());
        }
        let mut rows = section("All Molecules and coordinates")?;
        let [slots, active] = rows.fields()?;
        let count = index(slots)?;
        if planar && count != model.templates[0].copies {
            return Err("wrong planar population".into());
        }
        if active != slots {
            return Err("empty particle slots unsupported".into());
        }
        let mut particles = Vec::new();
        let mut actual = vec![0; model.templates.len()];
        for i in 0..count {
            let [id, empty, _, kind, _] = rows.fields()?;
            let kind = index(kind)?;
            let t = model.templates.get(kind).ok_or("invalid template")?;
            if index(id)? != i
                || empty != "0"
                || rows.fields::<6>()?[1..] != [flag, "0", "0", "0", "0"]
            {
                return Err("unsupported C++ particle".into());
            }
            let center = rows.vector()?;
            for expected in ["1 0", "0", "0", "1"] {
                rows.expect(expected)?
            }
            let [absolute, rel, ty, state, label, bound] = rows.fields()?;
            let state = index(state)?;
            let states = &t.sites[0].states;
            if rel != "0"
                || index(ty)? != kind
                || bound != "0"
                || state >= states.len().max(1)
                || index(absolute)? != offsets[kind] + state
                || label != states.get(state).map_or("\0", String::as_str)
                || rows.vector()? != center
            {
                return Err("invalid or bound point site".into());
            }
            for _ in 0..6 {
                rows.expect("0")?
            }
            let x = Particle {
                id: crate::ParticleId(i as u64),
                kind,
                center,
                offsets: vec![[0.; 3]],
                states: vec![state],
            };
            x.validate_independent_plane(model)?;
            if model
                .sphere_radius()
                .is_some_and(|r| !crate::sphere::inside(&x, r))
            {
                return Err("C++ particle outside sphere".into());
            }
            if !x.inside(model.size) {
                return Err("C++ particle outside box".into());
            }
            actual[kind] += 1;
            particles.push(x);
        }
        rows.expect("0")?;
        if actual != counts[1..] || rows.0.any(|s| !s.trim().is_empty()) {
            return Err("particle count mismatch".into());
        }
        let removal_order = removal_order(model, &particles, pools)?;
        let mut complexes = section("All Complexes and their components")?;
        if complexes.fields::<2>()? != [slots, slots] {
            return Err("expected one complex per particle".into());
        }
        let mut seen = vec![false; count];
        for _ in 0..count {
            let [_, empty, _, _] = complexes.fields()?;
            if empty != "0" {
                return Err("empty complex".into());
            }
            let plane_center = if planar {
                complexes.expect("0 0 1")?;
                complexes.expect("0")?;
                let center = complexes.vector()?;
                if complexes.vector()? != model.templates[0].d || complexes.vector()? != [0.; 3] {
                    return Err("planar complex mobility mismatch".into());
                }
                Some(center)
            } else {
                for _ in 0..5 {
                    complexes.row()?;
                }
                None
            };
            let [n, id] = complexes.fields()?;
            let id = index(id)?;
            if n != "1" || id >= count || seen[id] {
                return Err("expected unique singleton complex".into());
            }
            // C++ recomputes the mass-weighted center even for a singleton.
            // Allow roundoff in that redundant record. The actual particle
            // and its site must still agree exactly on the plane.
            if plane_center.is_some_and(|c| {
                c.iter()
                    .zip(particles[id].center)
                    .any(|(x, y)| (x - y).abs() > 8. * f64::EPSILON * y.abs().max(1.))
            }) {
                return Err("planar complex center mismatch".into());
            }
            seen[id] = true;
            complexes.row()?;
            complexes.row()?;
        }
        complexes.expect("0")?;
        section("Observables")?.expect("0")?;
        section("counterArrays.NLoops .nCancels")?;
        section("counterArrays.bindPairList")?.row()?;
        Ok(Self {
            model,
            iteration,
            next_id: count as u64,
            complexes: Default::default(),
            sites: Default::default(),
            removal_order,
            bond_changes: Vec::new(),
            history: Default::default(),
            associations: Default::default(),
            particles,
            rng,
        })
    }
}
