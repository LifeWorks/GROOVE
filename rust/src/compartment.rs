//! Reversible passage of a rigid monomer through a concentric spherical boundary.
//! The two copies of the geometry are ordered exterior, interior.
use crate::{
    assembly::rotational_diffusion,
    input::{nonnegative, remaining, take, Fields, Reaction, Template, Vec3},
    simulation::Particle,
    sphere::length,
    Result, Simulation, SurfaceKernel3D,
};

pub(crate) struct Boundary {
    radius: f64,
    diffusion: f64,
    density: f64,
}

#[derive(Debug)]
pub(crate) struct Compartment {
    pub(crate) line: usize,
    pub radius: f64,
    pub(crate) density: f64,
    pub(crate) diffusion: f64,
    pub(crate) site: usize,
    cutoff: f64,
    pub(crate) rates: [f64; 2],
    kernels: [Option<SurfaceKernel3D>; 2],
    pub(crate) contact: f64,
}

impl Boundary {
    pub fn parse(fields: &mut Fields, size: Vec3) -> Result<Self> {
        let radius = nonnegative(&take(fields, "compartmentr")?)?;
        if radius <= 0. || size.iter().any(|w| 2. * radius >= *w) {
            return Err("compartment must fit strictly inside the box".into());
        }
        Ok(Self {
            radius,
            diffusion: nonnegative(&take(fields, "compartmentsited")?)?,
            density: nonnegative(&take(fields, "compartmentsiterho")?)?,
        })
    }
    pub fn compile(
        self,
        rows: &mut Vec<Reaction>,
        templates: &[Template],
        dt: f64,
    ) -> Result<Compartment> {
        let [a, b] = templates else {
            return Err("expected exterior and interior templates".into());
        };
        if a.sites.len() != b.sites.len()
            || a.sites.iter().zip(&b.sites).any(|(x, y)| {
                x.name != y.name || x.offset != y.offset || length(x.offset) >= self.radius
            })
            || a.planar
            || b.planar
            || a.mass != b.mass
            || a.dr != b.dr
            || a.d != b.d
            || a.bonds != b.bonds
            || a.transitions.is_some()
            || b.transitions.is_some()
        {
            return Err("expected matching rigid compartment geometry and mobility".into());
        }
        // The transmission has its own reaction list. Preserve the relative
        // order of all remaining site products and state changes.
        let mut matches = rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.expression.contains("compartment()"));
        let Some((index, _)) = matches.next() else {
            return Err("missing compartment transfer".into());
        };
        if matches.next().is_some() {
            return Err("expected a single compartment transfer".into());
        }
        let mut row = rows.remove(index);
        let site = a.sites.iter().position(|s| {
            let side = |t: &Template| format!("{}({})+compartment()", t.name, s.name);
            row.expression == format!("{}<->{}", side(a), side(b))
        }).ok_or_else(|| format!(
            "reaction line {}: expected reversible compartment transfer through matching sites", row.line
        ))?;
        let contact = nonnegative(&take(&mut row.fields, "sigma")?)?;
        if contact <= 0. || contact >= self.radius {
            return Err("invalid compartment contact distance".into());
        }
        let d = a.d[0]
            + rotational_diffusion(length(a.sites[site].offset), a.dr[0], dt, false)
            + self.diffusion;
        // The reverse rate in a transmission record is also an intrinsic rate.
        let mut rate = |key| nonnegative(&take(&mut row.fields, key)?);
        let rates = [rate("onrate3dka")?, rate("offratekb")?];
        let kernel = |k| -> Result<_> {
            if k == 0. {
                Ok(None)
            } else {
                Ok(Some(SurfaceKernel3D::new(d, dt, contact, k)?))
            }
        };
        let kernels = [kernel(rates[0])?, kernel(rates[1])?];
        remaining(&row.fields)?;
        Ok(Compartment {
            line: row.line,
            radius: self.radius,
            density: self.density,
            diffusion: self.diffusion,
            site,
            cutoff: contact + 3. * (6. * d * dt).sqrt(),
            rates,
            kernels,
            contact,
        })
    }
}

impl Compartment {
    /// Keep the boundary geometry while rebuilding both transfer kernels
    /// from the edited rows and recovering the transfer's declaration order.
    pub(crate) fn recompile(
        &self,
        rows: &mut Vec<Reaction>,
        templates: &[Template],
        dt: f64,
    ) -> Result<Self> {
        Boundary {
            radius: self.radius,
            diffusion: self.diffusion,
            density: self.density,
        }
        .compile(rows, templates, dt)
    }

    pub fn accepts(&self, kind: usize, center: Vec3) -> bool {
        let r = length(center);
        match kind {
            0 => r >= self.radius,
            1 => r <= self.radius,
            _ => false,
        }
    }
    pub fn mirror(&self, center: Vec3) -> Option<Vec3> {
        let r = length(center);
        (r > 0. && r < 2. * self.radius).then(|| center.map(|x| x * ((2. * self.radius - r) / r)))
    }

    pub(crate) fn site_position(&self, p: &Particle) -> Vec3 {
        std::array::from_fn(|j| p.center[j] + p.offsets[self.site][j])
    }

    fn probability(&self, kind: usize, site: Vec3) -> Result<f64> {
        let Some(kernel) = self.kernels[kind] else {
            return Ok(0.);
        };
        // A site may extend through the interface while its center stays on
        // the original side. Clamp the signed gap before choosing the kernel.
        let sign = if kind == 0 { 1. } else { -1. };
        let gap = sign * (length(site) - self.radius);
        if gap >= self.cutoff {
            return Ok(0.);
        }
        kernel.compartment(
            self.radius + sign * gap.max(self.contact),
            self.radius,
            self.density,
        )
    }

    pub(crate) fn exterior_reflection(&self, p: &Particle, old_site: Vec3) -> Result<Option<Vec3>> {
        // After an unsuccessful entry trial C++ first reflects the deepest
        // rotated site if the entire bounding sphere has crossed the wall.
        // The probability refers to the pose before the proposal (#219).
        let extent = p.offsets.iter().copied().map(length).fold(0.0001, f64::max);
        if length(p.center) + extent < self.radius && self.probability(0, old_site)? > 0. {
            let mut closest = p.center;
            let mut distance = length(closest);
            for offset in &p.offsets {
                let point = std::array::from_fn(|j| p.center[j] + offset[j]);
                let r = length(point);
                if r < distance {
                    closest = point;
                    distance = r;
                }
            }
            if distance > 0. {
                let shift = 2. * (self.radius - distance) / distance;
                let next = std::array::from_fn(|j| p.center[j] + shift * closest[j]);
                if self.accepts(0, next) {
                    return Ok(Some(next));
                }
            }
        }
        Ok(self.mirror(p.center))
    }
}

impl Simulation<'_> {
    pub(crate) fn try_transmit(&mut self, i: usize) -> Result<bool> {
        let Some(c) = &self.model.compartment else {
            return Ok(false);
        };
        let p = &self.particles[i];
        if self.complexes.linked(p.id) {
            return Ok(false);
        }
        let prob = c.probability(p.kind, c.site_position(p))?;
        if prob <= 0. || self.rng.uniform() >= prob {
            return Ok(false);
        }
        let Some(center) = c.mirror(p.center) else {
            return Ok(false);
        };
        let mut next = p.clone();
        next.kind = 1 - p.kind;
        // Transfer creates the destination species. An unqualified
        // destination site starts at the first state of its own template.
        next.states.fill(0);
        next.center = center;
        next.offsets = self.model.templates[next.kind]
            .sites
            .iter()
            .map(|s| s.offset)
            .collect();
        if !next.inside(self.model.size) || !c.accepts(next.kind, center) {
            return Ok(false);
        }
        self.particles[i] = next;
        Ok(true)
    }
}
