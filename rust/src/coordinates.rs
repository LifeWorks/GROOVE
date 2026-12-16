//! Fixed-column ATOM records as consumed by updateMoleculeCoordinates.
use crate::{
    input::{finite, Vec3},
    read, Model, Result, Simulation,
};
use std::{
    io::{self, Write},
    path::Path,
};

impl<'a> Simulation<'a> {
    /// Start with the first COM records per type translated to the supplied
    /// centers. Other centers and all orientations retain their seeded values.
    pub fn with_coordinates(model: &'a Model, seed: u32, path: impl AsRef<Path>) -> Result<Self> {
        let source = read(path.as_ref())?;
        let mut positions: Vec<Vec<Vec3>> = vec![vec![]; model.templates.len()];
        for (i, line) in source.lines().enumerate() {
            if !line.starts_with("ATOM") {
                continue;
            }
            let bad = || {
                format!(
                    "{}:{}: invalid ATOM columns",
                    path.as_ref().display(),
                    i + 1
                )
            };
            if line.get(12..16).ok_or_else(bad)?.trim() != "COM" {
                continue;
            }
            let name = line.get(17..21).ok_or_else(bad)?.trim();
            let kind = model
                .templates
                .iter()
                .position(|t| t.name == name)
                .ok_or_else(|| format!("unknown COM type {name}"))?;
            if model.templates[kind].implicit {
                return Err("implicit surfaces do not accept coordinates".into());
            }
            let mut center = [0.; 3];
            for (axis, x) in center.iter_mut().enumerate() {
                let col = 30 + 8 * axis;
                *x = finite(line.get(col..col + 8).ok_or_else(bad)?).map_err(|_| bad())?;
            }
            positions[kind].push(center);
            if positions[kind].len() > model.templates[kind].copies {
                return Err(format!("excess COM records for {name}"));
            }
        }
        if positions.iter().all(Vec::is_empty) {
            return Err("no COM records".into());
        }
        let mut sim = Self::new(model, seed)?;
        let mut positions: Vec<_> = positions.into_iter().map(Vec::into_iter).collect();
        let mut supplied = Vec::new();
        for (slot, x) in sim.particles.iter_mut().enumerate() {
            if let Some(center) = positions[x.kind].next() {
                supplied.push(slot);
                if model
                    .compartment
                    .as_ref()
                    .is_some_and(|c| !c.accepts(x.kind, center))
                {
                    return Err("supplied center on wrong compartment side".into());
                }
                // The serial initializer translates an already randomized body.
                if model.spherical_rod().is_some() {
                    crate::angles::rod::translate(x, center);
                } else if model.independent_plane() {
                    x.center = std::array::from_fn(|k| (center[k] - x.center[k]) + x.center[k]);
                } else {
                    x.center = center;
                }
                x.validate_independent_plane(model)?;
                if model
                    .sphere_radius()
                    .is_some_and(|r| !crate::sphere::inside(x, r))
                {
                    return Err("supplied particle outside sphere".into());
                }
                if !x.inside(model.size) {
                    return Err(format!("{} outside box", model.templates[x.kind].name));
                }
            }
        }
        if let Some(rule) = &model.rules.pair {
            sim.place_points(rule, &supplied)?;
        }
        if let Some(rule) = &model.assembly {
            sim.place_sites(rule, &supplied)?;
        }
        sim.validate_pairs()?;
        Ok(sim)
    }

    pub(crate) fn pdb(&self, out: &mut impl Write) -> io::Result<()> {
        let [a, b, c] = self.model.size;
        writeln!(out, "TITLE  PDB TIMESTEP {}", self.iteration)?;
        writeln!(
            out,
            "CRYST1{a:<9}{b:<9}{c:<9}{:<7}{:<7}{:<7} P 1",
            90, 90, 90
        )?;
        let mut serial = 0;
        let mut numbers = std::collections::BTreeMap::new();
        for (i, p) in self.particles.iter().enumerate() {
            let t = &self.model.templates[p.kind];
            let next = numbers.len();
            let component = *numbers.entry(self.complexes.owner(p.id)).or_insert(next);
            let name = &t.name[..t.name.len().min(3)];
            let segment = &t.name[..t.name.len().min(4)];
            let sites = t
                .sites
                .iter()
                .zip(&p.offsets)
                .map(|(s, v)| (&s.name[..s.name.len().min(4)], *v));
            for (atom, v) in std::iter::once(("COM", [0.; 3])).chain(sites) {
                serial += 1;
                let xyz: Vec3 =
                    std::array::from_fn(|k| p.center[k] + v[k] + self.model.size[k] / 2.);
                if xyz.iter().any(|&x| x >= 999999.95) {
                    return Err(io::Error::other("coordinate too wide for PDB"));
                }
                let [x, y, z] = xyz;
                writeln!(out,"ATOM  {:5} {atom:<4} {name:>3}  {:4}    {x:8.1}{y:8.1}{z:8.1}{:6.1}{component:6}{segment:>12}",serial%100000,(i+1)%10000,1.0)?;
            }
        }
        writeln!(out, "END")
    }
}
