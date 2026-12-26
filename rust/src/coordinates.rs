//! Fixed-column ATOM records as consumed by updateMoleculeCoordinates.
use crate::{
    input::{finite, Template, Vec3},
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
        Self::placed(model, seed, Some(positions))
    }

    pub(crate) fn translate_centers(&mut self, positions: Vec<Vec<Vec3>>) -> Result<()> {
        let model = self.model;
        let mut positions: Vec<_> = positions.into_iter().map(Vec::into_iter).collect();
        let mut supplied = Vec::new();
        for (slot, x) in self.particles.iter_mut().enumerate() {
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
                if model.initial_rod_carrier()
                    || (model.serial_neighbors
                        && model.state_plane()
                        && model.templates[x.kind].sites.len() == 2)
                {
                    crate::angles::rod::translate(x, center);
                } else if (model.independent_plane()
                    || model.serial_neighbors && model.state_plane())
                    && model.templates[x.kind].planar
                {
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
            self.place_points(rule, &supplied)?;
        }
        if let Some(rule) = &model.assembly {
            self.place_sites(rule, &supplied)?;
        }
        if model.single_fixed_rod() {
            self.place_single_carrier(Some(&supplied))?;
        }
        self.validate_pairs()
    }

    pub(crate) fn pdb(&self, out: &mut impl Write) -> io::Result<()> {
        let mut frame = PdbFrame::new(out, self.model.size, self.iteration)?;
        let mut numbers = std::collections::BTreeMap::new();
        for (i, p) in self.particles.iter().enumerate() {
            let t = &self.model.templates[p.kind];
            let next = numbers.len();
            let component = *numbers.entry(self.complexes.owner(p.id)).or_insert(next);
            let positions = std::iter::once(p.center).chain(
                p.offsets
                    .iter()
                    .map(|v| std::array::from_fn(|k| p.center[k] + v[k])),
            );
            frame.particle(i, t, positions, Some(component))?;
        }
        writeln!(out, "END")
    }
}

impl Model {
    /// Convert a native trajectory frame to PDB using template site order.
    /// Rows contain the four-character XYZ type and absolute centered position
    /// in nm. The component field stays blank because XYZ contains no bonds.
    /// A failure may leave partial output. Discard the result in that case.
    pub fn write_xyz_pdb(
        &self,
        iteration: u64,
        rows: &[(String, [f64; 3])],
        out: &mut impl Write,
    ) -> io::Result<()> {
        let mut types = std::collections::BTreeMap::new();
        for t in self.templates.iter().filter(|t| !t.implicit) {
            let key = &t.name[..t.name.len().min(4)];
            types
                .entry(key)
                .and_modify(|entry| *entry = None)
                .or_insert(Some(t));
        }
        let invalid = |msg: String| io::Error::new(io::ErrorKind::InvalidData, msg);
        let mut frame = PdbFrame::new(out, self.size, iteration)?;
        let mut rest = rows;
        let mut i = 0;
        while let Some((label, _)) = rest.first() {
            let t = types
                .get(label.as_str())
                .ok_or_else(|| invalid(format!("unknown XYZ type {label}")))?
                .ok_or_else(|| invalid(format!("ambiguous XYZ type {label}")))?;
            let (body, tail) = rest
                .split_at_checked(1 + t.sites.len())
                .ok_or_else(|| invalid(format!("truncated XYZ particle {i} ({label})")))?;
            if body.iter().any(|(name, _)| name != label) {
                return Err(invalid(format!(
                    "inconsistent XYZ labels for particle {i} ({label})"
                )));
            }
            frame.particle(i, t, body.iter().map(|(_, v)| *v), None)?;
            i += 1;
            rest = tail;
        }
        writeln!(out, "END")
    }
}

struct PdbFrame<'a, W> {
    out: &'a mut W,
    size: Vec3,
    serial: usize,
}

impl<'a, W: Write> PdbFrame<'a, W> {
    fn new(out: &'a mut W, size: Vec3, iteration: u64) -> io::Result<Self> {
        let [a, b, c] = size;
        writeln!(out, "TITLE  PDB TIMESTEP {iteration}")?;
        writeln!(
            out,
            "CRYST1{a:<9}{b:<9}{c:<9}{:<7}{:<7}{:<7} P 1",
            90, 90, 90
        )?;
        Ok(Self {
            out,
            size,
            serial: 0,
        })
    }

    fn particle(
        &mut self,
        i: usize,
        t: &Template,
        positions: impl Iterator<Item = Vec3>,
        component: Option<usize>,
    ) -> io::Result<()> {
        let name = &t.name[..t.name.len().min(3)];
        let segment = &t.name[..t.name.len().min(4)];
        let sites = t.sites.iter().map(|s| &s.name[..s.name.len().min(4)]);
        for (atom, v) in std::iter::once("COM").chain(sites).zip(positions) {
            self.serial += 1;
            let xyz: Vec3 = std::array::from_fn(|k| v[k] + self.size[k] / 2.);
            if xyz
                .iter()
                .any(|&x| !x.is_finite() || x <= -99999.95 || x >= 999999.95)
            {
                return Err(io::Error::other("coordinate too wide for PDB"));
            }
            let [x, y, z] = xyz;
            write!(
                self.out,
                "ATOM  {:5} {atom:<4} {name:>3}  {:4}    {x:8.1}{y:8.1}{z:8.1}{:6.1}",
                self.serial % 100000,
                (i + 1) % 10000,
                1.0
            )?;
            match component {
                Some(id) => write!(self.out, "{id:6}")?,
                None => write!(self.out, "      ")?,
            }
            writeln!(self.out, "{segment:>12}")?;
        }
        Ok(())
    }
}
