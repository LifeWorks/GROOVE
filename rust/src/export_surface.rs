//! In the single-rule format the first particle and group are the
//! reusable carrier. Its free capacity lives in the parameter section.
use super::{pairs::list, vector, Simulation};
use crate::{angles::rod::Carrier, implicit::Surface};
use std::io::{self, Write};

impl Simulation<'_> {
    fn serial_carrier(&self, plane: &Surface) -> Carrier {
        if let Some(carrier) = self.sites.carrier {
            return carrier;
        }
        // v8 does not propagate the temporary coordinate. It is replaced
        // at capture. Store a valid normal and site length at the wall.
        let height = self.model.templates[0].sites[0].offset[2];
        if let Some(s) = &plane.sphere {
            Carrier {
                center: [s.radius, 0., 0.],
                site: [s.radius - height, 0., 0.],
            }
        } else {
            let z = -self.model.size[2] / 2.;
            Carrier {
                center: [0., 0., z],
                site: [0., 0., z + height],
            }
        }
    }

    pub(super) fn cpp_surface(&self, out: &mut impl Write, plane: &Surface) -> io::Result<()> {
        let templates = &self.model.templates;
        let n = self.population() + 1;
        let product = self.model.serial_species_count();
        let dummy = self.serial_carrier(plane);
        writeln!(out, "#All Molecules and coordinates\n{n} {n}")?;
        writeln!(out, "0 0 0 0 -1\n{:.20} 1 1 0 0 0", templates[0].mass)?;
        vector(out, dummy.center)?;
        let label = templates[0].sites[0]
            .states
            .first()
            .map_or("\0", String::as_str);
        writeln!(out, "1 0\n0\n0\n1\n0 0 0 0 {label} 0")?;
        vector(out, dummy.site)?;
        write!(out, "{}", "0\n".repeat(6))?;
        for (i, p) in self.particles.iter().enumerate() {
            let slot = i + 1;
            let bound = self.sites.attached[i];
            // read_restart rebuilds the spatial bins from the stored centers.
            writeln!(
                out,
                "{slot} 0 {slot} 1 0\n{:.20} 0 0 {} 0 0",
                templates[1].mass,
                u8::from(bound)
            )?;
            vector(out, p.center)?;
            let free: Vec<_> = (0..p.offsets.len())
                .filter(|&j| !bound || j != plane.site)
                .collect();
            list(out, &free)?;
            if bound {
                writeln!(out, "1 {}\n1 0", plane.site)?;
            } else {
                writeln!(out, "0\n0")?;
            }
            writeln!(out, "{}", p.offsets.len())?;
            for (j, offset) in p.offsets.iter().enumerate() {
                let attached = bound && j == plane.site;
                let abs = if attached {
                    product
                } else {
                    j + self.model.assembly_offset(1)
                };
                writeln!(out, "{abs} {j} 1 0 \0 {}", u8::from(attached))?;
                vector(out, std::array::from_fn(|k| p.center[k] + offset[k]))?;
                if attached {
                    writeln!(out, "0 0 0")?;
                }
            }
            // No pair history is carried into the next implicit encounter.
            write!(out, "{}", "0\n".repeat(6))?;
        }
        writeln!(out, "0\n#All Complexes and their components\n{n} {n}")?;
        let centers = std::iter::once(dummy.center).chain(self.particles.iter().map(|p| p.center));
        for (i, center) in centers.enumerate() {
            let t = &templates[usize::from(i != 0)];
            let bound = i != 0 && self.sites.attached[i - 1];
            writeln!(
                out,
                "{i} 0 {} {:.20}\n{} 0 {}\n0",
                t.serial_radius(),
                t.mass,
                u8::from(bound),
                u8::from(i == 0 || bound)
            )?;
            vector(out, center)?;
            let (d, dr) = if i == 0 {
                (crate::angles::rod::carrier_diffusion(t), t.dr)
            } else if bound {
                plane.mobility(templates)
            } else {
                (t.d, t.dr)
            };
            vector(out, d)?;
            vector(out, dr)?;
            writeln!(
                out,
                "1 {i}\n2 {}\n2 0 0",
                if i == 0 { "1 0" } else { "0 1" }
            )?;
        }
        let total = self.associations.total;
        writeln!(out, "0\n#Observables")?;
        if let Some(label) = plane.change.as_ref().and_then(|c| c.label.as_deref()) {
            writeln!(out, "1\n{label} {}", self.sites.lipid_conversions)?;
        } else {
            writeln!(out, "0")?;
        }
        writeln!(
            out,
            "#counterArrays.NLoops .nCancels\n0 0 0 0 0 0 0 {total} 20"
        )?;
        for first in [0, total, 0] {
            writeln!(out, "{first}{}", " 0".repeat(19))?;
        }
        let species = product + usize::from(plane.change.is_none());
        writeln!(out, "#counterArrays.bindPairList\n{species}")?;
        write!(out, "{}", "0\n\n".repeat(species))
    }
}
