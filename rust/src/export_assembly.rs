//! One bulk product and two distinct sites per particle.
use super::{pairs::list, vector, Simulation};
use crate::{site_rules::Assembly, Encounter, Endpoint, Result};
use std::io::{self, Write};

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
            || self.population() != self.model.templates[0].copies
        {
            return Err("C++ export requires a fixed assembly population and complete, representable event counts".into());
        }
        Ok(())
    }

    pub(super) fn cpp_assembly(&self, out: &mut impl Write, a: &Assembly) -> io::Result<()> {
        let n = self.population();
        let t = &self.model.templates[0];
        let rule = &a.products[0];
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
        for &(x, y) in &self.complexes.dynamic_bonds {
            for (src, dst) in [(x, y), (y, x)] {
                bonds[self.slot(src.particle)].push((src.site, self.slot(dst.particle)));
            }
        }
        let mut groups = vec![];
        let mut ids = vec![usize::MAX; n];
        for i in 0..n {
            if ids[i] != usize::MAX {
                continue;
            }
            let mut members = self.members(i);
            if members.len() == 2
                && self
                    .partner(Endpoint::new(i as u64, rule.sites[0]))
                    .is_none()
            {
                members.reverse();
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
            writeln!(out, "{i} 0 {} 0 {bin}\n{:.20} 0 0 0 0 0", ids[i], t.mass)?;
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
                let abs = if partner.is_some() { 2 } else { j };
                writeln!(out, "{abs} {j} 0 0 \0 {}", u8::from(partner.is_some()))?;
                vector(out, std::array::from_fn(|k| p.center[k] + p.offsets[j][k]))?;
                if let Some(peer) = partner {
                    writeln!(out, "{} {} 0", self.slot(peer.particle), peer.site)?;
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
            let k = members.len();
            writeln!(
                out,
                "{i} 0 {radius:.20} {:.20}\n0 0 0\n0",
                k as f64 * t.mass
            )?;
            vector(out, body.center)?;
            vector(out, body.d)?;
            vector(out, body.dr)?;
            list(out, members)?;
            writeln!(out, "1 {k}\n1 0")?;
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
        writeln!(
            out,
            "#counterArrays.bindPairList\n3\n0\n\n0\n\n{}",
            self.complexes.len()
        )?;
        for &(x, y) in &self.complexes.dynamic_bonds {
            let first = rule.order(self, [x, y])[0];
            write!(out, " {}", self.slot(first.particle))?;
        }
        writeln!(out)
    }
}
