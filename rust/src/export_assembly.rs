//! Fixed rigid assemblies, optionally sharing a single planar carrier.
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
        if self.model.bulk_population() {
            // RX1 carries the next ID even when all live slots have gone.
            let units = self
                .particles
                .iter()
                .map(|p| 1 + p.offsets.len())
                .sum::<usize>();
            if units > i32::MAX as usize {
                return Err("C++ bulk population requires representable live slots".into());
            }
        } else if self.model.multi_anchor() {
            if !self.sites.opened.is_empty() {
                return Err(
                    "C++ export cannot preserve v23 ring-opening history; use restart.rsdat".into(),
                );
            }
            // The serial format has no next-ID watermark. Compaction,
            // even back to the starting count, would resurrect retired IDs.
            if self.next_id != self.population() as u64
                || self.population() == 0
                || self.population() > i32::MAX as usize / (1 + self.model.templates[1].sites.len())
            {
                return Err(
                    "C++ multi-anchor export needs contiguous live IDs without retirement".into(),
                );
            }
        } else if !self.model.two_sources()
            && self.population()
                != self
                    .model
                    .templates
                    .iter()
                    .filter(|t| !t.implicit)
                    .map(|t| t.copies)
                    .sum::<usize>()
        {
            return Err("C++ export requires a fixed assembly population".into());
        }
        if self.associations.since != 0
            || self.associations.total > i32::MAX as u64
            || self.sites.sizes.len() != self.model.event_bins()
            || self.sites.rejected.iter().any(|&n| n > i32::MAX as u64)
        {
            return Err("C++ export requires complete, representable event counts".into());
        }
        self.check_serial_tables()
    }

    pub(super) fn check_serial_tables(&self) -> Result<()> {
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
        let offset = usize::from(a.reservoir.is_some());
        let offsets = self.model.serial_state_offsets();
        let slots = n + offset;
        let mut lists = vec![Vec::new(); self.model.serial_product_count()];
        let mut history_by_slot = vec![vec![]; n];
        for (&[x, y], &(_, event)) in self.sites.ordered_history() {
            history_by_slot[self.slot(x.particle)].push((
                self.slot(y.particle) + offset,
                x.site,
                y.site,
                event,
            ));
        }
        let mut bonds = vec![vec![]; n];
        let mut products: Vec<_> = self
            .particles
            .iter()
            .map(|p| vec![None; p.offsets.len()])
            .collect();
        for &(x, y) in &self.complexes.dynamic_bonds {
            let id = a
                .index(self, [x, y])
                .ok_or_else(|| io::Error::other("unknown assembly product"))?;
            let first = a.products[id].order(self, [x, y])[0];
            lists[self.model.serial_product(id)].push(self.slot(first.particle) + offset);
            for (src, dst) in [(x, y), (y, x)] {
                let slot = self.slot(src.particle);
                bonds[slot].push((src.site, self.slot(dst.particle) + offset));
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
                ids[j] = groups.len() + offset;
            }
            groups.push(members);
        }
        let dims = crate::serial_order::dimensions(self.model.size, self.assembly_cell_width(a), n);
        writeln!(out, "#All Molecules and coordinates\n{slots} {slots}")?;
        let carrier = &self.model.templates[0];
        let center = self
            .sites
            .carrier
            .map_or([0., 0., -self.model.size[2] / 2.], |c| c.center);
        if offset == 1 {
            writeln!(out, "0 0 0 0 -1\n{:.20} 1 1 0 0 0", carrier.mass)?;
            vector(out, center)?;
            let name = carrier.sites[0].states.first().map_or("\0", String::as_str);
            writeln!(out, "1 0\n0\n0\n1\n0 0 0 0 {name} 0")?;
            let site = carrier.sites[0].offset;
            let pos = if let Some(c) = self.sites.carrier {
                c.site
            } else if self.model.rotating_sphere() {
                [0., 0., center[2] + crate::sphere::length(site)]
            } else {
                std::array::from_fn(|i| center[i] + site[i])
            };
            vector(out, pos)?;
            history(out, &[])?;
        }
        for (i, p) in self.particles.iter().enumerate() {
            let [x, y, z] = crate::serial_order::cell(p.center, self.model.size, dims);
            let bin = x + dims[0] * (y + z * dims[1]);
            let kind = p.kind;
            let t = &self.model.templates[kind];
            let attached = self.sites.attached.get(i) == Some(&true);
            let mut anchors = 0;
            if let Some(plane) = a.reservoir.as_ref().filter(|_| attached) {
                let sites = if plane.multi() {
                    &self.sites.anchor_sites[i][..]
                } else {
                    &[plane.site(kind)]
                };
                anchors = sites.len();
                for &site in sites {
                    let product = if plane.stateful {
                        plane.bound_product(self, i)
                    } else {
                        plane
                            .for_site(kind, site)
                            .ok_or_else(|| io::Error::other("unknown carrier site"))?
                    };
                    products[i][site] = Some(product);
                    bonds[i].push((site, 0));
                }
            }
            writeln!(
                out,
                "{} 0 {} {kind} {bin}\n{:.20} {} 0 {} 0 0",
                i + offset,
                ids[i],
                t.mass,
                u8::from(t.planar),
                anchors
            )?;
            vector(out, p.center)?;
            let mut free: Vec<_> = (0..p.offsets.len())
                .filter(|&j| products[i][j].is_none())
                .collect();
            free.sort_by_key(|&j| self.sites.order[i][j]);
            list(out, &free)?;
            let (bound, peers): (Vec<_>, Vec<_>) = bonds[i].iter().copied().unzip();
            list(out, &bound)?;
            list(out, &peers)?;
            writeln!(out, "{}", p.offsets.len())?;
            for (j, &partner) in products[i].iter().enumerate() {
                let state = p.states[j];
                let label = t.sites[j].states.get(state).map_or("\0", String::as_str);
                let abs = partner.map_or(t.serial_site_base(offsets[kind], j) + state, |id| {
                    base + self.model.serial_product(id)
                });
                writeln!(
                    out,
                    "{abs} {j} {kind} {state} {label} {}",
                    u8::from(partner.is_some())
                )?;
                vector(out, std::array::from_fn(|k| p.center[k] + p.offsets[j][k]))?;
                if let Some(id) = partner {
                    if a.products[id].kinds[1] == 0 && offset == 1 {
                        writeln!(out, "0 0 {id}")?;
                    } else {
                        let peer = self
                            .partner(Endpoint {
                                particle: p.id,
                                site: j,
                            })
                            .ok_or_else(|| io::Error::other("missing bond"))?;
                        writeln!(
                            out,
                            "{} {} {}",
                            self.slot(peer.particle) + offset,
                            peer.site,
                            self.model.serial_back_product(id)
                        )?;
                    }
                }
            }
            history(out, &history_by_slot[i])?;
        }
        let count = groups.len() + offset;
        writeln!(
            out,
            "0\n#All Complexes and their components\n{count} {count}"
        )?;
        if offset == 1 {
            writeln!(
                out,
                "0 0 {:.20} {:.20}\n0 0 1\n0",
                carrier.serial_radius(),
                carrier.mass
            )?;
            vector(out, center)?;
            vector(out, crate::angles::rod::carrier_diffusion(carrier))?;
            vector(out, carrier.dr)?;
            writeln!(
                out,
                "1 0\n{types} 1{}\n{types}{}",
                " 0".repeat(types - 1),
                " 0".repeat(types)
            )?;
        }
        for (i, members) in groups.iter().enumerate() {
            let body = self.component_body(members).map_err(io::Error::other)?;
            let radius = self.serial_component_radius(members, body.center);
            let mut counts = vec![0; types];
            let mut mass = 0.;
            for &slot in members {
                let kind = self.particles[slot].kind;
                counts[kind] += 1;
                mass += self.model.templates[kind].mass;
            }
            let anchors = self.anchors(members);
            writeln!(
                out,
                "{} 0 {radius:.20} {mass:.20}\n{} 0 {}\n0",
                i + offset,
                if self.model.explicit_plane() {
                    0
                } else {
                    anchors
                },
                u8::from(anchors > 0)
            )?;
            let center = if self.sites.carrier.is_some() && members.len() == 1 && anchors == 1 {
                self.rod_center(members[0], mass)
            } else {
                body.center
            };
            vector(out, center)?;
            vector(out, self.serial_assembly_diffusion(members, body.d))?;
            vector(out, body.dr)?;
            list(
                out,
                &members.iter().map(|&v| v + offset).collect::<Vec<_>>(),
            )?;
            list(out, &counts)?;
            self.cpp_component_clocks(out, members[0])?;
        }
        let total = self.associations.total;
        let loops = self.complexes.len() + count - slots;
        let [partner, system, span, bulk, mixed, plane] = self.sites.rejected;
        let observed = self.serial_assembly_observables();
        writeln!(out, "0\n#Observables\n{}", observed.len())?;
        for (name, value) in observed {
            writeln!(out, "{name} {value}")?;
        }
        writeln!(out, "#counterArrays.NLoops .nCancels\n{loops} {partner} {system} {plane} {bulk} {mixed} {span} {total} 20")?;
        let width = self.model.event_stride();
        for row in 0..3 {
            let bins = self
                .sites
                .sizes
                .get(row * width..(row + 1) * width)
                .unwrap_or(&[]);
            for j in 0..20 {
                if j != 0 {
                    write!(out, " ")?;
                }
                write!(out, "{}", bins.get(j).copied().unwrap_or(0))?;
            }
            writeln!(out)?;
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
