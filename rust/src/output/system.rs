//! Optional human-readable snapshots of committed simulation state.
use crate::{input::Vec3, Endpoint, Simulation};
use std::io::{self, Write};

fn title(out: &mut impl Write, label: &str) -> io::Result<()> {
    let bar = "-".repeat(49);
    writeln!(
        out,
        "{bar} \n{bar} \n\t\t\t{label}\n{bar} \n{bar} \n------------------- "
    )
}

fn diffusion(out: &mut impl Write, label: &str, prefix: &str, values: Vec3) -> io::Result<()> {
    writeln!(out, "{label} diffusion constants:")?;
    for (axis, x) in ['x', 'y', 'z'].into_iter().zip(values) {
        writeln!(out, "\t{prefix}{axis} = {x}")?;
    }
    Ok(())
}

impl Simulation<'_> {
    /// Write one system_information.dat frame with stable particle IDs.
    /// Component IDs are the lowest particle ID in each explicit component.
    /// Diffusion constants are body properties before boundary corrections.
    pub fn write_system_information(&self, out: &mut impl Write) -> io::Result<()> {
        writeln!(out, "Iteration: {}", self.iteration)?;
        if let Some(free) = self.surface_free() {
            writeln!(out, "Implicit sites free: {free}")?;
            writeln!(out, "Implicit sites bound: {}", self.surface_bound())?;
        }
        title(out, "MOLECULES")?;
        for (slot, p) in self.particles.iter().enumerate() {
            let t = &self.model.templates[p.kind];
            let parent = self.complexes.owner(p.id).0;
            writeln!(out, "Index: {}\nIs empty: false\nType: {}", p.id.0, t.name)?;
            writeln!(out, "Parent complex index: {}", parent.0)?;
            writeln!(
                out,
                "Center of mass coordinate: {:?}\nInterfaces:",
                p.center
            )?;
            for (i, site) in t.sites.iter().enumerate() {
                let point: Vec3 = std::array::from_fn(|k| p.center[k] + p.offsets[i][k]);
                writeln!(
                    out,
                    "\tRelative index: {i}\n\tInterface name: {}",
                    site.name
                )?;
                writeln!(out, "\tCoordinate: {point:?}")?;
                if let Some(label) = site.states.get(p.states[i]) {
                    writeln!(out, "\tCurrent state: {label}")?;
                }
                if let Some(other) = self.partner(Endpoint {
                    particle: p.id,
                    site: i,
                }) {
                    writeln!(
                        out,
                        "\tInteraction:\n\t\tPartner index: {}",
                        other.particle.0
                    )?;
                    writeln!(out, "\t\tPartner interface index {}", other.site)?;
                } else if self.sites.attached.get(slot) == Some(&true)
                    && (self.model.implicit.as_ref().is_some_and(|s| s.site == i)
                        || self
                            .model
                            .reservoir()
                            .is_some_and(|s| self.surface_occupied(s, slot, i)))
                {
                    writeln!(out, "\tInteraction:\n\t\tPartner: implicit surface")?;
                }
            }
            writeln!(out, "------------------- ")?;
        }
        title(out, "COMPLEXES")?;
        let templates = &self.model.templates;
        let mut counts = vec![0; templates.len()];
        for (slot, p) in self.particles.iter().enumerate() {
            if self.complexes.owner(p.id).0 != p.id {
                continue;
            }
            let members = self
                .complexes
                .members(p.id)
                .unwrap_or(std::slice::from_ref(&slot));
            counts.fill(0);
            let mut mass = 0.;
            for &i in members {
                let kind = self.particles[i].kind;
                counts[kind] += 1usize;
                mass += templates[kind].mass;
            }
            writeln!(out, "Index: {}\nIs empty: false\nMass: {mass}", p.id.0)?;
            // A free point may have no positive mass. Its center is still defined.
            let body = if members.len() == 1 && mass <= 0. {
                let t = &templates[p.kind];
                Some(crate::rigid::Body {
                    center: p.center,
                    d: t.d,
                    dr: t.dr,
                })
            } else {
                self.component_body(members).ok()
            };
            if let Some(body) = body {
                let radius = self.component_radius(members, body.center);
                writeln!(
                    out,
                    "Radius: {radius}\nCenter of mass coordinate: {:?}",
                    body.center
                )?;
                diffusion(out, "Translational", "D", body.d)?;
                diffusion(out, "Rotational", "Dr", body.dr)?;
            } else {
                writeln!(out, "Body properties unavailable")?;
            }
            write!(out, "Member molecules:")?;
            for &i in members {
                write!(out, " {}", self.particles[i].id.0)?;
            }
            write!(out, "\nNumber of each molecule type:")?;
            for (t, n) in templates.iter().zip(&counts) {
                if !t.implicit {
                    writeln!(out, "\t{}: {n}", t.name)?;
                }
            }
            writeln!(out, "------------------- ")?;
        }
        Ok(())
    }
}
