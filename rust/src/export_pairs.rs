//! Serial checkpoint sections specific to point pairs.
use super::{vector, Simulation};
use crate::{legacy::PointForward, reaction::PairRules, spatial::distance, Encounter, ParticleId};
use std::io::{self, Write};

pub(super) fn list(out: &mut impl Write, values: &[usize]) -> io::Result<()> {
    write!(out, "{}", values.len())?;
    for value in values {
        write!(out, " {value}")?;
    }
    writeln!(out)
}

// Template partner types are sorted. Reaction indices follow declaration order.
pub(super) fn partners(rules: Option<&PairRules>, kind: usize) -> Vec<usize> {
    let mut types = Vec::new();
    if let Some(rules) = rules {
        for rule in &rules.entries {
            let [a, b] = rule.reactants.map(|p| p.kind);
            if kind == a || kind == b {
                types.push(if a == kind { b } else { a });
            }
        }
    }
    types.sort_unstable();
    types.dedup();
    types
}

impl Simulation<'_> {
    pub(super) fn cpp_pair_rules(&self, out: &mut impl Write, rules: &PairRules) -> io::Result<()> {
        if rules.contact_switches() {
            writeln!(out, "#Reactions")?;
            return out.write_all(rules.contact_records(self.model).as_bytes());
        }
        let n = rules.entries.len();
        let backs = rules.reverse_count_before(n);
        let species = self.model.serial_species_count();
        let offsets = self.model.serial_state_offsets();
        let forwards = rules.serial_forwards();
        let edits = rules.population.serial.len();
        writeln!(
            out,
            "#Reactions\n{} {} {backs} {edits} 0 {}",
            backs + forwards.len() + edits,
            forwards.len(),
            species + n
        )?;
        for back in [false, true] {
            for (rel, &record) in forwards.iter().enumerate() {
                let i = match record {
                    PointForward::Pair(i) => i,
                    PointForward::Change(c) => {
                        if !back {
                            let crate::reaction::ReleaseAction::Change(to) = c.action else {
                                return Err(io::Error::other("cannot export coupled removal"));
                            };
                            let (abs, _, _) = rules.serial_coupling(c).map_err(io::Error::other)?;
                            self.model.cpp_state_change(
                                out,
                                (abs, rel, &c.label),
                                offsets[c.source.kind],
                                c.source,
                                to,
                                c.free_rate,
                            )?;
                        }
                        continue;
                    }
                };
                let rule = &rules.entries[i];
                if back && !rule.reversible {
                    continue;
                }
                let reverse_id = rules.reverse_count_before(i);
                let id = rules.serial_binding_absolute(i, rel) + usize::from(back);
                let [a, b] = rule
                    .reactants
                    .map(|p| offsets[p.kind] + p.state.unwrap_or(0));
                let sym = usize::from(a == b);
                let product = species + i;
                let observed = u8::from(rule.observable.is_some());
                let label = rule.observable.as_deref().unwrap_or("");
                if back {
                    writeln!(
                        out,
                        "{id} {reverse_id}\n1 {sym} 0 0\n{observed} {label}\n{rel}"
                    )?;
                } else {
                    let r = rule.kernel.radius();
                    writeln!(
                        out,
                        "{id} {rel} {}\n1 {sym} 0 0\n{observed} {label} {}",
                        rule.label.as_deref().unwrap_or("nonspecified"),
                        rule.product
                    )?;
                    if rule.reversible {
                        writeln!(out, "1 {reverse_id} 0 {} 1", rule.same_complex_radius)?;
                    } else {
                        writeln!(out, "0 -1 0 {} 1", rule.same_complex_radius)?;
                    }
                    writeln!(
                        out,
                        "{}\n{}\n{r} nan nan nan nan nan",
                        rule.surface_length, rule.capture_area
                    )?;
                    writeln!(out, "0 0 1\n0 0 1\n0")?;
                }
                if let Some(c) = &rule.coupling {
                    let (k, relative, class) =
                        rules.serial_coupling(c).map_err(io::Error::other)?;
                    writeln!(
                        out,
                        "1 {k} {relative} {class} {} {:.20e}",
                        c.label, c.chance
                    )?;
                } else {
                    writeln!(out, "0")?;
                }
                for bound in [back, !back] {
                    if bound {
                        writeln!(out, "1 {product}")?;
                    } else {
                        writeln!(out, "2 {a} {b}")?;
                    }
                }
                for bound in [back, !back] {
                    writeln!(out, "2")?;
                    for (p, id) in rule.reactants.iter().zip([a, b]) {
                        let kind = p.kind;
                        let abs = if bound { product } else { id };
                        let site = &self.model.templates[kind].sites[0];
                        let label = site
                            .states
                            .get(p.state.unwrap_or(0))
                            .map_or("\0", String::as_str);
                        writeln!(
                            out,
                            "{kind}\n{} {abs} 0\n{label} {}",
                            site.name,
                            usize::from(bound)
                        )?;
                    }
                }
                writeln!(
                    out,
                    "1\n{:.20e}\n2\n0\n0",
                    rule.serial_rates[usize::from(back)]
                )?;
            }
        }
        out.write_all(self.model.pair_edits(rules).as_bytes())
    }

    fn cpp_encounters(&self, out: &mut impl Write, i: usize) -> io::Result<()> {
        // Both engines store the record on the lower particle ID.
        let id = self.particles[i].id;
        let records = self.history.range((id, id)..=(id, ParticleId(u64::MAX)));
        let mut ids = Vec::new();
        let mut events = Vec::new();
        for (&(_, j), &event) in records {
            ids.push(self.sites.point_slots.rank(self.slot(j)));
            events.push(event);
        }
        list(out, &ids)?;
        let n = ids.len();
        for _ in 0..2 {
            writeln!(out, "{n}{}", " 0".repeat(n))?;
        }
        for value in [
            Encounter::weight,
            |e: Encounter| 1. - e.probability(),
            Encounter::distance,
        ] {
            write!(out, "{n}")?;
            for &event in &events {
                write!(out, " {:.20e}", value(event))?;
            }
            writeln!(out)?;
        }
        Ok(())
    }
}

fn serial_bond_ids(rules: &PairRules) -> Vec<Option<(usize, Option<usize>)>> {
    let mut ids = vec![None; rules.entries.len()];
    for (product, (channel, reverse)) in rules.serial_bindings().enumerate() {
        ids[channel] = Some((product, reverse));
    }
    ids
}

// Keep the usual fixed format when it round-trips. Near zero even
// twenty digits after the decimal point can lose a coordinate bit.
fn point_center(center: [f64; 3]) -> String {
    center
        .map(|x| {
            let fixed = format!("{x:.20}");
            if fixed.parse::<f64>() == Ok(x) {
                fixed
            } else {
                format!("{x:.20e}")
            }
        })
        .join(" ")
}

impl Simulation<'_> {
    pub(super) fn write_pair_order(
        &self,
        out: &mut impl Write,
        rules: &PairRules,
    ) -> io::Result<()> {
        let edges = &self.complexes.dynamic_bonds;
        if edges.len() < 2 || rules.serial_products() < 2 {
            return Ok(());
        }
        let ids = serial_bond_ids(rules);
        let products: Vec<_> = edges
            .iter()
            .map(|&(a, b)| {
                let channel = rules
                    .index(
                        &self.particles[self.slot(a.particle)],
                        &self.particles[self.slot(b.particle)],
                    )
                    .expect("validated bond");
                ids[channel].expect("binding product").0
            })
            .collect();
        // Without a marker the reader concatenates pools in product order.
        if !products.is_sorted() {
            write!(out, " PB1 {}", products.len())?;
            for id in products {
                write!(out, " {id}")?;
            }
        }
        Ok(())
    }

    pub(super) fn cpp_pair_points(
        &self,
        out: &mut impl Write,
        rules: &PairRules,
    ) -> io::Result<()> {
        let types = self.model.templates.len();
        let species = self.model.serial_species_count();
        let offsets = self.model.serial_state_offsets();
        let n = self.population();
        let mut pools = vec![Vec::new(); species + rules.serial_products()];
        let ids = serial_bond_ids(rules);
        let mut bonds = vec![None; n];
        // The C++ sampler stores the first reactant of each bond in a
        // product-specific list. Never rebuild this from sorted links().
        for (a, b) in &self.complexes.dynamic_bonds {
            let (i, j) = (self.slot(a.particle), self.slot(b.particle));
            let (p, q) = (&self.particles[i], &self.particles[j]);
            let rule = rules.index(p, q).expect("validated bond");
            let first = if p.matches(rules.entries[rule].reactants[0]) {
                i
            } else {
                j
            };
            let (product, reverse) = ids[rule].expect("binding product");
            if reverse.is_some() {
                pools[species + product].push(self.sites.point_slots.rank(first));
            }
            bonds[i] = Some((j, rule));
            bonds[j] = Some((i, rule));
        }
        let mut membership = vec![0; n];
        let mut groups = Vec::new();
        for (i, bond) in bonds.iter().enumerate() {
            if let Some((j, rule)) = *bond {
                if i > j {
                    continue;
                }
                membership[j] = groups.len();
                let a_first = self.particles[i].matches(rules.entries[rule].reactants[0]);
                groups.push(if a_first { vec![i, j] } else { vec![j, i] });
            } else {
                groups.push(vec![i]);
            }
            membership[i] = groups.len() - 1;
        }
        let size = self.model.size;
        let dims = crate::serial_order::dimensions(size, rules.serial_width, n);
        writeln!(out, "#All Molecules and coordinates\n{n} {n}")?;
        for rank in 0..self.population() {
            let i = self.sites.point_slots.slot(rank);
            let p = &self.particles[i];
            let k = p.kind;
            let t = &self.model.templates[k];
            let [x, y, z] = crate::serial_order::cell(p.center, size, dims);
            let bin = x + dims[0] * (y + z * dims[1]);
            writeln!(
                out,
                "{rank} 0 {} {k} {bin}\n{} {} 0 0 {} 0",
                membership[i],
                t.mass,
                u8::from(t.planar),
                u8::from(t.fiber)
            )?;
            writeln!(out, "{}", point_center(p.center))?;
            let site = point_center(p.contact_position());
            let state = p.states[0];
            let label = t.sites[0].states.get(state).map_or("\0", String::as_str);
            if let Some((j, rule)) = bonds[i] {
                let (product, reverse) = ids[rule].expect("binding product");
                let j = self.sites.point_slots.rank(j);
                writeln!(
                    out,
                    "0\n1 0\n1 {j}\n1\n{} 0 {k} {state} {label} 1",
                    species + product
                )?;
                writeln!(out, "{site}")?;
                match reverse {
                    Some(id) => writeln!(out, "{j} 0 {id}")?,
                    None => writeln!(out, "{j} 0 -1")?,
                }
            } else {
                writeln!(
                    out,
                    "1 0\n0\n0\n1\n{} 0 {k} {state} {label} 0",
                    offsets[k] + state
                )?;
                writeln!(out, "{site}")?;
            }
            self.cpp_encounters(out, i)?;
        }
        let count = groups.len();
        writeln!(
            out,
            "0\n#All Complexes and their components\n{count} {count}"
        )?;
        for (i, members) in groups.iter().enumerate() {
            let mut mass = 0.;
            let mut counts = vec![0; types];
            let mut planar = false;
            for &j in members {
                let kind = self.particles[j].kind;
                let t = &self.model.templates[kind];
                counts[kind] += 1;
                mass += t.mass;
                planar |= t.planar;
            }
            let body = crate::rigid::component(self.model, &self.particles, members)
                .map_err(io::Error::other)?;
            let radius = members
                .iter()
                .map(|&j| distance(self.particles[j].center, body.center))
                .fold(0., f64::max)
                + 0.0001;
            let fiber = members
                .iter()
                .any(|&j| self.model.templates[self.particles[j].kind].fiber);
            writeln!(
                out,
                "{i} 0 {radius} {mass}\n0 0 {}\n{}",
                u8::from(planar),
                u8::from(fiber)
            )?;
            vector(out, body.center)?;
            vector(out, body.d)?;
            vector(out, body.dr)?;
            let slots: Vec<_> = members
                .iter()
                .map(|&i| self.sites.point_slots.rank(i))
                .collect();
            list(out, &slots)?;
            list(out, &counts)?;
            self.cpp_component_clocks(out, members[0])?;
        }
        let total = self.associations.total;
        let observed = self.point_observables();
        writeln!(out, "0\n#Observables\n{}", observed.len())?;
        for (name, count) in observed {
            writeln!(out, "{name} {count}")?;
        }
        writeln!(out, "#counterArrays.NLoops .nCancels")?;
        let [partner, system, _, bulk, mixed, plane] = self.sites.rejected;
        writeln!(
            out,
            "0 {partner} {system} {plane} {bulk} {mixed} 0 {total} 20"
        )?;
        for first in self.associations.dimers {
            writeln!(out, "{first}{}", " 0".repeat(19))?;
        }
        writeln!(out, "#counterArrays.bindPairList\n{}", pools.len())?;
        for pool in pools {
            writeln!(out, "{}", pool.len())?;
            for i in pool {
                write!(out, " {i}")?;
            }
            writeln!(out)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::point_center;

    #[test]
    fn retain_small_point_centers_without_changing_exact_fixed_fields() {
        let z = -0.000010694227132956868;
        let text = point_center([0., 1., z]);
        assert!(text.starts_with("0.00000000000000000000 1.00000000000000000000 "));
        assert_eq!(
            text.split_whitespace()
                .next_back()
                .unwrap()
                .parse::<f64>()
                .unwrap(),
            z
        );
    }
}
