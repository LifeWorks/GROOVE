//! Monomer transfer through a concentric spherical wall. Each template
//! occupies one side and optionally participates in one reversible transfer.
use crate::{
    assembly::rotational_diffusion,
    input::{nonnegative, output_flag, remaining, take, Fields, Reaction, Template, Vec3},
    reaction::Pattern,
    simulation::Particle,
    sphere::length,
    Result, Simulation, SurfaceKernel3D,
};

pub(crate) struct Boundary {
    radius: f64,
    diffusion: f64,
    density: f64,
    inside: Vec<bool>,
}

#[derive(Debug)]
pub(crate) struct Compartment {
    pub radius: f64,
    pub(crate) density: f64,
    pub(crate) diffusion: f64,
    inside: Vec<bool>,
    by_kind: Vec<Option<usize>>,
    pub(crate) transfers: Vec<Transfer>,
}

#[derive(Debug)]
pub(crate) struct Transfer {
    pub(crate) line: usize,
    // Exterior then interior, independent of molecule declaration order.
    pub(crate) kinds: [usize; 2],
    pub(crate) sites: [usize; 2],
    // Each endpoint is both a source condition and a destination state
    // in the opposite direction. State numbers are template-local.
    pub(crate) states: [Option<usize>; 2],
    cutoffs: [f64; 2],
    pub(crate) rates: [f64; 2],
    kernels: [Option<SurfaceKernel3D>; 2],
    pub(crate) contact: f64,
}

impl Transfer {
    pub(crate) fn site_names<'a>(&self, templates: &'a [Template]) -> [&'a str; 2] {
        [0, 1].map(|i| templates[self.kinds[i]].sites[self.sites[i]].name.as_str())
    }
}

impl Boundary {
    pub fn parse(fields: &mut Fields, size: Vec3) -> Result<Self> {
        let radius = nonnegative(&take(fields, "compartmentr")?)?;
        if radius <= 0. || size.iter().any(|w| 2. * radius >= *w) {
            return Err("compartment must fit strictly inside the box".into());
        }
        Ok(Self {
            radius,
            inside: Vec::new(),
            diffusion: nonnegative(&take(fields, "compartmentsited")?)?,
            density: nonnegative(&take(fields, "compartmentsiterho")?)?,
        })
    }

    pub(crate) fn read_side(&mut self, fields: &mut Fields) -> Result<()> {
        let mut flag = |key| output_flag(key, fields.remove(key).as_deref().unwrap_or("false"));
        let inside = flag("insidecompartment")?;
        if inside == flag("outsidecompartment")? {
            return Err("expected exactly one compartment side per template".into());
        }
        self.inside.push(inside);
        Ok(())
    }

    pub fn compile(
        self,
        rows: &mut Vec<Reaction>,
        templates: &[Template],
        dt: f64,
    ) -> Result<Compartment> {
        if templates.len() != self.inside.len()
            || templates.iter().any(|t| {
                t.planar
                    || t.transitions.is_some()
                    || t.sites.iter().any(|s| length(s.offset) >= self.radius)
            })
        {
            return Err("expected rigid compartment bodies smaller than the boundary".into());
        }
        // Preserve the relative order of all site products and state changes.
        let (passages, others): (Vec<_>, Vec<_>) = std::mem::take(rows)
            .into_iter()
            .partition(|r| r.expression.contains("compartment()"));
        *rows = others;
        if passages.is_empty() {
            return Err("missing compartment transfer".into());
        }
        let mut by_kind = vec![None; templates.len()];
        let mut transfers = Vec::with_capacity(passages.len());
        for row in passages {
            let line = row.line;
            let transfer = self
                .transfer(row, templates, dt)
                .map_err(|e| format!("reaction line {line}: {e}"))?;
            for kind in transfer.kinds {
                if by_kind[kind].replace(transfers.len()).is_some() {
                    return Err(format!(
                        "ambiguous compartment transfer for {}",
                        templates[kind].name
                    ));
                }
            }
            transfers.push(transfer);
        }
        Ok(Compartment {
            radius: self.radius,
            density: self.density,
            diffusion: self.diffusion,
            inside: self.inside,
            by_kind,
            transfers,
        })
    }

    fn transfer(&self, mut row: Reaction, templates: &[Template], dt: f64) -> Result<Transfer> {
        let (left, right) = row
            .expression
            .split_once("<->")
            .ok_or("expected reversible compartment transfer")?;
        let endpoint = |text: &str| {
            Pattern::parse(
                text.strip_suffix("+compartment()")
                    .ok_or("expected compartment partner")?,
                templates,
            )
        };
        let from = endpoint(left)?;
        let to = endpoint(right)?;
        let kinds = [from.kind, to.kind];
        if self.inside[from.kind] || !self.inside[to.kind] {
            return Err("expected exterior to interior compartment transfer".into());
        }
        let sites = [from.site, to.site];
        let contact = nonnegative(&take(&mut row.fields, "sigma")?)?;
        if contact <= 0. || contact >= self.radius {
            return Err("invalid compartment contact distance".into());
        }
        // Both trials use the source site's lever arm and mobility.
        let mobility = [0, 1].map(|side| {
            let t = &templates[kinds[side]];
            t.d[0]
                + rotational_diffusion(length(t.sites[sites[side]].offset), t.dr[0], dt, false)
                + self.diffusion
        });
        // The reverse rate in a transmission record is also an intrinsic rate.
        let mut rate = |key| nonnegative(&take(&mut row.fields, key)?);
        let rates = [rate("onrate3dka")?, rate("offratekb")?];
        let kernel = |d, k| -> Result<_> {
            if k == 0. {
                Ok(None)
            } else {
                Ok(Some(SurfaceKernel3D::new(d, dt, contact, k)?))
            }
        };
        let kernels = [
            kernel(mobility[0], rates[0])?,
            kernel(mobility[1], rates[1])?,
        ];
        remaining(&row.fields)?;
        Ok(Transfer {
            line: row.line,
            kinds,
            sites,
            states: [from.state, to.state],
            cutoffs: mobility.map(|d| contact + 3. * (6. * d * dt).sqrt()),
            rates,
            kernels,
            contact,
        })
    }
}

impl Compartment {
    /// An addition extends this list in template order. The original
    /// wall and the sides of all existing templates stay fixed.
    pub(crate) fn boundary(&self) -> Boundary {
        Boundary {
            radius: self.radius,
            inside: self.inside.clone(),
            diffusion: self.diffusion,
            density: self.density,
        }
    }

    /// Keep the boundary geometry while rebuilding both transfer kernels
    /// from the edited rows and recovering the transfer's declaration order.
    pub(crate) fn recompile(
        &self,
        rows: &mut Vec<Reaction>,
        templates: &[Template],
        dt: f64,
    ) -> Result<Self> {
        self.boundary().compile(rows, templates, dt)
    }

    pub(crate) fn check_bonds(&self, assembly: &crate::site_rules::Assembly) -> Result<()> {
        if assembly.radius >= self.radius * 2.
            || assembly
                .products
                .iter()
                .any(|p| self.interior(p.kinds[0]) != self.interior(p.kinds[1]))
        {
            return Err("compartment bonds must remain on the same side of the boundary".into());
        }
        Ok(())
    }

    pub(crate) fn interior(&self, kind: usize) -> bool {
        self.inside[kind]
    }

    // Serial records contain a forward and reverse entry per declaration.
    pub(crate) fn transmission_index(&self, kind: usize) -> Option<usize> {
        Some(2 * self.by_kind[kind]? + usize::from(self.interior(kind)))
    }

    pub(crate) fn active(&self, kind: usize) -> bool {
        self.by_kind[kind]
            .is_some_and(|i| self.transfers[i].rates[usize::from(self.interior(kind))] > 0.)
    }

    pub(crate) fn destination(&self, kind: usize) -> Option<usize> {
        let path = &self.transfers[self.by_kind[kind]?];
        Some(path.kinds[usize::from(!self.interior(kind))])
    }

    pub(crate) fn incoming_state(&self, kind: usize) -> Option<(usize, usize)> {
        let path = &self.transfers[self.by_kind[kind]?];
        let side = usize::from(self.interior(kind));
        (path.rates[side ^ 1] > 0.).then_some((path.sites[side], path.states[side]?))
    }

    pub(crate) fn volume(&self, kind: usize, water_box: f64) -> f64 {
        let inner = 4. / 3. * std::f64::consts::PI * self.radius.powi(3);
        if self.interior(kind) {
            inner
        } else {
            water_box - inner
        }
    }

    pub fn accepts(&self, kind: usize, center: Vec3) -> bool {
        let r = length(center);
        if self.interior(kind) {
            r <= self.radius
        } else {
            r >= self.radius
        }
    }

    pub fn mirror(&self, center: Vec3) -> Option<Vec3> {
        let r = length(center);
        (r > 0. && r < 2. * self.radius).then(|| center.map(|x| x * ((2. * self.radius - r) / r)))
    }

    pub(crate) fn site_position(&self, p: &Particle) -> Option<Vec3> {
        let path = &self.transfers[self.by_kind[p.kind]?];
        let source = usize::from(self.interior(p.kind));
        let site = path.sites[source];
        if path.states[source].is_some_and(|state| p.states[site] != state) {
            return None;
        }
        Some(std::array::from_fn(|j| p.center[j] + p.offsets[site][j]))
    }

    fn probability(&self, kind: usize, site: Vec3) -> Result<f64> {
        let Some(index) = self.by_kind[kind] else {
            return Ok(0.);
        };
        let path = &self.transfers[index];
        let source = usize::from(self.interior(kind));
        let Some(kernel) = path.kernels[source] else {
            return Ok(0.);
        };
        // A site may extend through the interface while its center stays on
        // the original side. Clamp the signed gap before choosing the kernel.
        let sign = if self.interior(kind) { -1. } else { 1. };
        let gap = sign * (length(site) - self.radius);
        if gap >= path.cutoffs[source] {
            return Ok(0.);
        }
        kernel.compartment(
            self.radius + sign * gap.max(path.contact),
            self.radius,
            self.density,
        )
    }

    pub(crate) fn exterior_reflection(&self, p: &Particle, old_site: Vec3) -> Result<Option<Vec3>> {
        // After an unsuccessful entry trial C++ first reflects the deepest
        // rotated site if the entire bounding sphere has crossed the wall.
        // The probability refers to the pose before the proposal (#219).
        let extent = p.offsets.iter().copied().map(length).fold(0.0001, f64::max);
        if length(p.center) + extent < self.radius && self.probability(p.kind, old_site)? > 0. {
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
                if self.accepts(p.kind, next) {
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
        let Some((destination, site)) = c.destination(p.kind).zip(c.site_position(p)) else {
            return Ok(false);
        };
        if self.complexes.linked(p.id) {
            return Ok(false);
        }
        let prob = c.probability(p.kind, site)?;
        if prob <= 0. || self.rng.uniform() >= prob {
            return Ok(false);
        }
        let Some(center) = c.mirror(p.center) else {
            return Ok(false);
        };
        let mut next = p.clone();
        next.kind = destination;
        // Transfer creates the destination species. An unqualified
        // destination site starts at the first state of its own template.
        next.states = vec![0; self.model.templates[destination].sites.len()];
        if let Some((site, state)) = c.incoming_state(destination) {
            next.states[site] = state;
        }
        next.center = center;
        next.offsets = self.model.templates[next.kind]
            .sites
            .iter()
            .map(|s| s.offset)
            .collect();
        if !next.inside(self.model.size) || !c.accepts(next.kind, center) {
            return Ok(false);
        }
        // A transfer removes the old free monomer and appends a newly
        // eligible one. A later sink samples the resulting order.
        if self.model.ordered_body_sink(p.kind) {
            self.sites.monomers.retain(|&id| id != p.id);
        }
        if self.model.ordered_body_sink(next.kind) {
            self.sites.monomers.push(next.id);
        }
        self.sites.order[i] = (0..next.offsets.len()).collect();
        self.particles[i] = next;
        Ok(true)
    }
}
