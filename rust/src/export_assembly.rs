//! Fixed two-site particles with ordered per-product bond lists.
use super::{pairs::list, vector, Simulation};
use crate::{site_rules::Assembly, transitions::Table, Encounter, Endpoint, Result};
use std::io::{self, Write};

pub(super) fn write_table(out: &mut impl Write, table: &Table, dt: f64) -> io::Result<()> {
    for times in &table.lifetimes {
        write!(out, "{}", times.len())?;
        for &steps in times {
            write!(out, " {:.20}", steps as f64 * dt / 1e6)?;
        }
        writeln!(out)?;
    }
    writeln!(out)?;
    for row in &table.matrix {
        for value in row {
            write!(out, " {value}")?;
        }
        writeln!(out)?;
    }
    writeln!(out)
}

fn history(out: &mut impl Write, events: &[(usize, usize, usize, Encounter)]) -> io::Result<()> {
    for field in 0..6 {
        write!(out, "{}", events.len())?;
        for &(peer, own, other, event) in events {
            match field {
                0 => write!(out, " {peer}")?,
                1 => write!(out, " {own}")?,
                2 => write!(out, " {other}")?,
                3 => write!(out, " {:.20e}", event.weight())?,
                4 => write!(out, " {:.20e}", 1. - event.probability())?,
                _ => write!(out, " {:.20e}", event.distance())?,
            }
        }
        writeln!(out)?;
    }
    Ok(())
}

impl Simulation<'_> {
    pub(super) fn check_serial_assembly(&self) -> Result<()> {
        if self.associations.since != 0
            || self.associations.total > i32::MAX as u64
            || self.sites.sizes.len() != 20
            || self.sites.rejected.iter().any(|&n| n > i32::MAX as u64)
            || self.population() != self.model.templates.iter().map(|t| t.copies).sum::<usize>()
        {
            return Err("C++ export requires a fixed assembly population and complete, representable event counts".into());
        }
        for table in self.sites.transitions.0.iter().flatten() {
            if table.matrix.iter().flatten().any(|&v| v > i64::MAX as u64)
                || table
                    .lifetimes
                    .iter()
                    .any(|row| row.len() > u32::MAX as usize)
            {
                return Err("assembly transition data exceeds C++ bounds".into());
            }
            for &steps in table.lifetimes.iter().flatten() {
                let seconds = steps as f64 * self.model.dt / 1e6;
                if Table::serial_steps(seconds, self.model.dt, table.last)? != steps {
                    return Err("unrepresentable assembly lifetime".into());
                }
            }
        }
        Ok(())
    }

    pub(super) fn cpp_assembly(&self, out: &mut impl Write, a: &Assembly) -> io::Result<()> {
        let n = self.population();
        let base = self.model.serial_species_count();
        let types = self.model.templates.len();
        let mut lists = vec![Vec::new(); a.products.len()];
        let mut history_by_slot = vec![vec![]; n];
        for (&[x, y], &(_, event)) in &self.sites.history {
            history_by_slot[self.slot(x.particle)].push((
                self.slot(y.particle),
                x.site,
                y.site,
                event,
            ));
        }
        let mut bonds = vec![vec![]; n];
        let mut products = vec![[None; 2]; n];
        for &(x, y) in &self.complexes.dynamic_bonds {
            let id = a
                .index(self, [x, y])
                .ok_or_else(|| io::Error::other("unknown assembly product"))?;
            let first = a.products[id].order(self, [x, y])[0];
            lists[id].push(self.slot(first.particle));
            for (src, dst) in [(x, y), (y, x)] {
                let slot = self.slot(src.particle);
                bonds[slot].push((src.site, self.slot(dst.particle)));
                products[slot][src.site] = Some(id);
            }
        }
        let mut groups = vec![];
        let mut ids = vec![usize::MAX; n];
        for i in 0..n {
            if ids[i] != usize::MAX {
                continue;
            }
            let mut members = self.members(i);
            if members.len() == 2 {
                let &(site, _) = bonds[i]
                    .first()
                    .ok_or_else(|| io::Error::other("missing dimer bond"))?;
                let id =
                    products[i][site].ok_or_else(|| io::Error::other("missing dimer product"))?;
                let product = &a.products[id];
                if (self.particles[i].kind, site) != (product.kinds[0], product.sites[0]) {
                    members.reverse();
                }
            }
            for &j in &members {
                ids[j] = groups.len();
            }
            groups.push(members);
        }
        let dims = crate::serial_order::dimensions(self.model.size, self.assembly_cell_width(a), n);
        writeln!(out, "#All Molecules and coordinates\n{n} {n}")?;
        for (i, p) in self.particles.iter().enumerate() {
            let [x, y, z] = crate::serial_order::cell(p.center, self.model.size, dims);
            let bin = x + dims[0] * (y + z * dims[1]);
            let kind = p.kind;
            let t = &self.model.templates[kind];
            writeln!(
                out,
                "{i} 0 {} {kind} {bin}\n{:.20} 0 0 0 0 0",
                ids[i], t.mass
            )?;
            vector(out, p.center)?;
            let partners = [0, 1].map(|site| {
                self.partner(Endpoint {
                    particle: p.id,
                    site,
                })
            });
            let mut free: Vec<_> = (0..2).filter(|&j| partners[j].is_none()).collect();
            free.sort_by_key(|&j| self.sites.order[i][j]);
            list(out, &free)?;
            let (bound, peers): (Vec<_>, Vec<_>) = bonds[i].iter().copied().unzip();
            list(out, &bound)?;
            list(out, &peers)?;
            writeln!(out, "2")?;
            for (j, partner) in partners.into_iter().enumerate() {
                let abs = products[i][j].map_or(2 * kind + j, |id| base + id);
                writeln!(out, "{abs} {j} {kind} 0 \0 {}", u8::from(partner.is_some()))?;
                vector(out, std::array::from_fn(|k| p.center[k] + p.offsets[j][k]))?;
                if let (Some(peer), Some(id)) = (partner, products[i][j]) {
                    writeln!(out, "{} {} {id}", self.slot(peer.particle), peer.site)?;
                }
            }
            history(out, &history_by_slot[i])?;
        }
        let count = groups.len();
        writeln!(
            out,
            "0\n#All Complexes and their components\n{count} {count}"
        )?;
        for (i, members) in groups.iter().enumerate() {
            let body = self.component_body(members).map_err(io::Error::other)?;
            let radius = self.component_radius(members, body.center);
            let mut counts = vec![0; types];
            let mut mass = 0.;
            for &slot in members {
                let kind = self.particles[slot].kind;
                counts[kind] += 1;
                mass += self.model.templates[kind].mass;
            }
            writeln!(out, "{i} 0 {radius:.20} {mass:.20}\n0 0 0\n0")?;
            vector(out, body.center)?;
            vector(out, body.d)?;
            vector(out, body.dr)?;
            list(out, members)?;
            list(out, &counts)?;
            write!(out, "{types}")?;
            for table in &self.sites.transitions.0 {
                let clock = table.as_ref().map_or(0, |t| t.clocks[members[0]]);
                write!(out, " {clock}")?;
            }
            writeln!(out)?;
        }
        let total = self.associations.total;
        let loops = self.complexes.len() + count - n;
        let [partner, system, span, displace] = self.sites.rejected;
        writeln!(
            out,
            "0\n#Observables\n0\n#counterArrays.NLoops .nCancels\n{loops} {partner} {system} 0 {displace} 0 {span} {total} 20"
        )?;
        for (i, v) in self.sites.sizes.iter().enumerate() {
            if i > 0 {
                write!(out, " ")?;
            }
            write!(out, "{v}")?;
        }
        writeln!(out)?;
        for _ in 0..2 {
            writeln!(out, "0{}", " 0".repeat(19))?;
        }
        writeln!(out, "#counterArrays.bindPairList\n{}", base + lists.len())?;
        for _ in 0..base {
            writeln!(out, "0\n")?;
        }
        for entries in lists {
            writeln!(out, "{}", entries.len())?;
            for slot in entries {
                write!(out, " {slot}")?;
            }
            writeln!(out)?;
        }
        Ok(())
    }
}
