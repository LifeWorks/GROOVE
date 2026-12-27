//! Serial text checkpoints for points, bodies, rigid assemblies and implicit surfaces.
//! Use the field order in src/io/write_restart.cpp at the serial baseline.
use crate::{input::Vec3, Result, Simulation};
use std::{
    fs,
    io::{self, BufWriter, Write},
    path::Path,
};

#[path = "export_assembly.rs"]
mod assembly;
#[path = "export_pairs.rs"]
mod pairs;
#[path = "export_surface.rs"]
mod surface;

fn vector(out: &mut impl Write, [x, y, z]: Vec3) -> io::Result<()> {
    writeln!(out, "{x:.20} {y:.20} {z:.20}")
}

impl Simulation<'_> {
    /// Run a segment with the usual native checkpoint and a final serial
    /// restart.dat plus matching LP64 GSL rng_state. Both files are needed
    /// for C++ continuation. Also publish numbered pairs at checkPoint
    /// intervals. Supports single-rule implicit surfaces, fixed implicit
    /// dimers and selected indirect, adapter and dual-binder networks,
    /// fixed multisite assemblies and explicit rod localization in a box,
    /// bulk growth and turnover with RX1 IDs, including a distinct sink,
    /// v15 multi-anchor populations with no retired IDs, two-site chains and rings in a box,
    /// homogeneous soluble point state conversions, reversible point pairs
    /// in a box, on a plane or in a sphere, independent fixed
    /// point or rigid populations with optional state changes and centered
    /// points with sources, sinks or parent creation in a box or sphere. The original
    /// C++ reader leaves the x placement bounds at zero on restart. Use
    /// native checkpoints to maintain uniform source placement.
    /// The three-type explicit plane and spherical compartments are also
    /// supported. Compartment text requires the matching input model in Rust.
    /// Use a TX1-aware C++ reader. Older readers can crash on reload (#25).
    pub fn run_to_with_cpp(&mut self, end: u64, dir: impl AsRef<Path>) -> Result<()> {
        self.check_cpp_export()?;
        self.run_segment(end, dir.as_ref(), true)
    }

    pub(crate) fn check_cpp_export(&self) -> Result<()> {
        let m = self.model;
        m.check_serial_points()?;
        if let Some(rules) = &m.rules.pair {
            if m.independent_fibers {
                self.validate_fiber_lines(rules)
                    .map_err(|_| "C++ restart cannot distinguish nearby independent fibers")?;
            }
            if !m.supports_serial_pairs() {
                return Err(
                    "C++ export requires supported point rules and single-character states".into(),
                );
            }
            // A free sink can exhaust the pair population. RX1 still
            // carries the next identity on a later export of that cut.
            if self.associations.since != 0 || self.associations.total > i32::MAX as u64 {
                return Err("C++ export requires complete serial association counters".into());
            }
            self.check_serial_tables()?;
            return self.validate_pairs();
        }
        if let Some(plane) = &m.implicit {
            if m.spherical_rod().is_some() && self.sites.carrier.is_none() {
                return Err("C++ export requires the v22 spherical rod carrier pose".into());
            }
            if self.associations.since != 0
                || self.associations.total > i32::MAX as u64
                || self.population() != m.templates[1].copies
                || self.sites.attached.len() != self.population()
                || self.population() == 0
                || self.complexes.len() != 0
            {
                return Err(
                    "C++ surface export requires a fixed population and complete counters".into(),
                );
            }
            return self.validate_implicit(plane);
        }
        if let Some(a) = &m.assembly {
            m.serial_assembly_rule()
                .map_err(|e| format!("C++ export: {e}"))?;
            self.check_serial_assembly()?;
            return self.validate_sites(a);
        }
        if m.serial_bodies() {
            m.check_serial_bodies()
                .map_err(|msg| format!("C++ export: {msg}"))?;
            for p in &self.particles {
                m.templates[p.kind].check_serial_shape(&p.offsets)?;
            }
        }
        if !m.rules.population_rows.is_empty() || m.rules.parents.active() {
            if self.complexes.len() != 0 {
                return Err("C++ population export requires independent points".into());
            }
            return Ok(());
        }
        if m.uses_dynamic_pairs()
            || self.complexes.len() != 0
            || self.population() == 0
            || m.templates.iter().any(|t| {
                t.implicit
                    || t.sites[0]
                        .states
                        .iter()
                        .any(|v| v.len() != 1 || !v.is_ascii())
            })
            || self
                .particles
                .iter()
                .enumerate()
                .any(|(i, p)| p.id.0 != i as u64)
        {
            return Err(
                "C++ export requires unlinked rigid bodies or points with single-character labels"
                    .into(),
            );
        }
        let mut actual = vec![0usize; m.templates.len()];
        for p in &self.particles {
            actual[p.kind] += 1;
        }
        if actual
            .iter()
            .zip(&m.templates)
            .any(|(&count, t)| count != t.copies)
        {
            return Err(
                "C++ export requires fixed point populations to match their templates".into(),
            );
        }
        Ok(())
    }

    pub(crate) fn publish_cpp(&self, dir: &Path, numbered: bool) -> io::Result<()> {
        // A segment can cross the signed counter limit after preflight.
        if self.associations.total > i32::MAX as u64
            || self.sites.rejected.iter().any(|&n| n > i32::MAX as u64)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "association count exceeds the C++ integer range",
            ));
        }
        if self.model.assembly.is_some() {
            self.check_serial_assembly().map_err(io::Error::other)?;
        } else if self.model.point_transitions() {
            self.check_serial_tables().map_err(io::Error::other)?;
        }
        let (dir, suffix) = if numbered {
            let archive = dir.join("RESTARTS");
            fs::create_dir_all(&archive)?;
            (archive, self.iteration.to_string())
        } else {
            (dir.to_owned(), String::new())
        };
        let format = self.model.exchange;
        let ext = if format == crate::archive::Format::Json {
            "json"
        } else {
            "dat"
        };
        let name = format!("restart{suffix}.{ext}");
        let tmp = dir.join(format!("{name}.tmp"));
        let mut out = BufWriter::new(fs::File::create(&tmp)?);
        if format == crate::archive::Format::Historical {
            self.cpp_records(&mut out)?;
        } else {
            let mut data = Vec::new();
            self.cpp_records(&mut data)?;
            let text = std::str::from_utf8(&data).map_err(io::Error::other)?;
            let named = crate::archive::named(self.model, text).map_err(io::Error::other)?;
            out.write_all(named.as_bytes())?;
        }
        out.flush()?;
        drop(out);
        // A numbered restart is made visible only after its own stream.
        // No earlier checkpoint uses either of these final names.
        self.rng.save_gsl(&dir, &format!("rng_state{suffix}"))?;
        fs::rename(tmp, dir.join(name))
    }

    fn cpp_records(&self, out: &mut impl Write) -> io::Result<()> {
        self.cpp_parameters(out)?;
        self.cpp_template(out)?;
        self.cpp_reactions(out)?;
        self.cpp_particles(out)
    }

    fn write_rate_source(&self, out: &mut impl Write) -> io::Result<()> {
        let m = self.model;
        if m.body_rate_sources().next().is_some()
            || (m.implicit.is_some() && m.before_add.is_some())
        {
            // The writer and contact kernel can belong to different
            // rate tables, even after a stop and reopen.
            write!(
                out,
                " BR1 {} {}",
                m.fingerprint,
                self.sites.prior_rates.unwrap_or(m.fingerprint)
            )?;
        }
        Ok(())
    }

    fn cpp_parameters(&self, out: &mut impl Write) -> io::Result<()> {
        let m = self.model;
        // Keep the TX1 record last on the geometry line. Compartment
        // populations carry the stable IDs on the cutoff line with BR1.
        let mut compartment_ids = None;
        // C++ leaves numComplexs at the original count even after births.
        let count = if m.two_sources() {
            m.templates[1].copies + m.templates[2].copies
        } else if m.bulk_population()
            || (!m.uses_dynamic_pairs() && m.serial_bodies() && !m.rules.population_rows.is_empty())
        {
            m.templates.iter().map(|t| t.copies).sum()
        } else if m.multi_anchor() {
            m.templates[1].copies
        } else {
            self.population()
        };
        let n = self.model.serial_species_count()
            + m.rules.pair.as_ref().map_or(0, |r| r.serial_products())
            + usize::from(m.implicit.as_ref().is_some_and(|s| s.change.is_none()))
            + m.serial_product_count();
        let types = m.templates.len();
        let period = m.automatic_period();
        let transition = m.transition_write.unwrap_or(period);
        let time = self.time_seconds();
        writeln!(out, "#Parameters--update these for restart")?;
        writeln!(
            out,
            "numItr = {}\ncurrItr = {}\ncurrSimTime (s) = {time:.20e}",
            m.n, self.iteration
        )?;
        writeln!(
            out,
            "numMolTypes = {types}\nnumTotalSpecies = {n}\nnumComplexs = {count}"
        )?;
        writeln!(
            out,
            "numTotalUnits = {}\nnumLipids = {}\ntimestep = {:.20}\nmax2DRxns = 10000",
            self.particles
                .iter()
                .map(|p| 1 + p.offsets.len())
                .sum::<usize>(),
            m.serial_lipids(),
            m.dt
        )?;
        write!(out, "simulDimensions = ")?;
        vector(out, m.size)?;
        let (area, geometry) = match m.sphere_radius() {
            Some(r) => (4. * std::f64::consts::PI * r * r, format!("0 1 {r:.20}")),
            None => (m.size[0] * m.size[1], "1 0 0".to_string()),
        };
        let limit = if let Some(free) = self.surface_free() {
            let populations = m
                .implicit
                .as_ref()
                .and_then(|s| s.change.as_ref())
                .map_or_else(
                    || {
                        if m.lipid_network() {
                            self.sites.free_lipids.clone()
                        } else {
                            vec![free]
                        }
                    },
                    |c| c.populations(self.sites.lipid_conversions),
                );
            writeln!(
                out,
                "membrane = 0 {} {} 0 0 {area:.20}",
                m.templates[0].copies,
                populations.len()
            )?;
            write!(out, "implicitLipidStates =")?;
            for count in populations {
                write!(out, " {count}")?;
            }
            write!(out, "\nimplicitLipidsParams = 1 0 {geometry} 0 0")?;
            // C++ has no field for the v11 addition clock. Preserve it
            // alongside the writer identity in the unused geometry tail.
            if m.last_rod_parent().is_some() {
                write!(out, " SA1 {} {}", m.fingerprint, self.sites.added_at)?;
            }
            self.write_rate_source(out)?;
            writeln!(out)?;
            // Assembly execution supplies the cell width below.
            m.implicit.as_ref().map_or(0., |surface| {
                surface.limit + crate::sphere::length(m.templates[1].sites[surface.site].offset)
            })
        } else {
            writeln!(out, "membrane = -1 0 0 0 0 {area:.20}")?;
            write!(
                out,
                "implicitLipidStates =\nimplicitLipidsParams = 0 {} {geometry} {} {}",
                u8::from(m.serial_two_d()),
                u8::from(m.compartment.is_some()),
                m.compartment.as_ref().map_or(0., |c| c.radius)
            )?;
            if m.bulk_population()
                || m.independent_serial_ids()
                || m.rules.pair.as_ref().is_some_and(|r| r.population.active())
            {
                // C++ indexes live slots. Keep the original ID domain and
                // one-step release exceptions in the ignored geometry tail.
                let mut row = format!("{} {} {}", self.iteration, self.next_id, self.population());
                for i in 0..self.population() {
                    let p = &self.particles[self.sites.point_slots.slot(i)];
                    row.push_str(&format!(" {}", p.id.0));
                }
                row.push_str(&format!(" {}", self.sites.released.len()));
                for ([a, b], [x, y]) in &self.sites.released {
                    row.push_str(&format!(" {} {x} {} {y}", a.0, b.0));
                }
                if !self.sites.batch_starts.is_empty() {
                    row.push_str(" RA1");
                    for first in &self.sites.batch_starts {
                        row.push_str(&format!(" {first}"));
                    }
                }
                // A C++ monomer list stores only the order within a type.
                // v12 also preserves how different types are interleaved.
                if m.independent_serial_ids() && !self.removal_order.is_empty() {
                    row.push_str(&format!(" RO1 {}", self.removal_order.len()));
                    for slot in &self.removal_order {
                        row.push_str(&format!(" {slot}"));
                    }
                }
                if m.compartment.is_some() {
                    compartment_ids = Some(row);
                } else {
                    write!(out, " RX1 {} {row}", crate::checksum(row.as_bytes()))?;
                }
            }
            if let Some(c) = &m.compartment {
                write!(
                    out,
                    " TX1 {:.20e} {:.20e} {}",
                    c.diffusion,
                    c.density,
                    2 * c.transfers.len()
                )?;
                for transfer in &c.transfers {
                    let names = transfer.site_names(&m.templates);
                    for [from, to] in [names, [names[1], names[0]]] {
                        write!(out, " {from} {to} {:.20e}", transfer.contact)?;
                    }
                }
            } else {
                self.write_rate_source(out)?;
            }
            writeln!(out)?;
            m.rules.pair.as_ref().map_or_else(
                || if m.rules.changes.is_empty() { 40. } else { 0. },
                |r| r.serial_width,
            )
        };
        let (sep, scale, limit) =
            m.assembly
                .as_ref()
                .map_or((m.point_limits.0, m.point_limits.1, limit), |a| {
                    (
                        m.serial_assembly_separation(),
                        a.max_move,
                        self.assembly_cell_width(a),
                    )
                });
        write!(out, "ifaceOverlapSepLimit = {sep}\nrMaxLimit = {limit}")?;
        // The C++ reader requires TX1 to finish its line. The encounter
        // cutoff row accepts a trailing writer and contact source (#236).
        if m.compartment.is_some() {
            if let Some(row) = compartment_ids {
                write!(out, " RX1 {} {row}", crate::checksum(row.as_bytes()))?;
            }
            self.write_rate_source(out)?;
        } else if let Some(rules) = &m.rules.pair {
            if rules.contact_switches() {
                self.write_contact_source(out, rules)?;
            }
            self.write_pair_order(out, rules)?;
        }
        writeln!(out)?;
        writeln!(
            out,
            "timeWrite = {}\ntrajWrite = {}\nrestartWrite = {}",
            m.time_write, m.traj_write, m.restart_write
        )?;
        writeln!(
            out,
            "pdbWrite = {}\naccocDissocWrite = {}",
            m.pdb_write.map_or(-1, i128::from),
            u8::from(m.bond_log)
        )?;
        writeln!(
            out,
            "checkPoint = {}\nscaleMaxDisplace = {scale}\ntransitionWrite = {transition}",
            m.checkpoint.unwrap_or(period)
        )?;
        write!(
            out,
            "clusterOverlapCheck = {}\nRNGwrite = {}\nbondedComplexWrite = {}\n{types}",
            u8::from(m.cluster_overlap),
            u8::from(m.rng_write),
            m.bonded_write.map_or(-1, i128::from)
        )?;
        for kind in 0..types {
            let last = self
                .sites
                .transitions
                .0
                .get(kind)
                .and_then(Option::as_ref)
                .map_or(0, |t| t.last);
            write!(out, " {last}")?;
        }
        writeln!(out)
    }

    fn cpp_template(&self, out: &mut impl Write) -> io::Result<()> {
        let m = self.model;
        let n = self.model.serial_species_count();
        let mut counts = vec![0; m.templates.len()];
        let mut pools = vec![Vec::new(); m.templates.len()];
        let offsets = m.serial_state_offsets();
        let mut keep = vec![
            m.rules.population_rows.is_empty() && !m.rules.parents.active();
            m.templates.len()
        ];
        let tables = self.transition_tables();
        for (pattern, _) in &m.rules.removal {
            keep[pattern.kind] = true;
        }
        let carrier_slots = usize::from(m.uses_implicit_surface());
        counts[0] = carrier_slots;
        for i in 0..self.population() {
            let slot = self
                .removal_order
                .get(i)
                .copied()
                .unwrap_or_else(|| self.sites.point_slots.slot(i));
            let kind = self.particles[slot].kind;
            counts[kind] += 1;
            if keep[kind]
                && m.rules.pair.as_ref().is_none_or(|r| {
                    !r.population.active()
                        || r.population.deaths.iter().any(|(pat, _)| pat.kind == kind)
                            && !self.complexes.linked(self.particles[slot].id)
                })
                && !(m.bulk_population() && self.complexes.linked(self.particles[slot].id))
                && !(m.multi_anchor() && !m.rules.removal.is_empty() && self.sites.attached[slot])
            {
                pools[kind].push(self.sites.point_slots.rank(slot) + carrier_slots);
            }
        }
        // Independent bodies already use the per-type order above.
        // Only assemblies maintain a separate pool of unlinked members.
        if m.uses_assembly() && !m.rules.body_sinks.is_empty() && self.iteration > 0 {
            for &kind in m.rules.body_sinks.keys() {
                pools[kind].clear();
            }
            for &id in &self.sites.monomers {
                let slot = self.slot(id);
                pools[self.particles[slot].kind].push(slot);
            }
        }
        write!(out, "#MolTemplates\n{}", m.templates.len())?;
        for count in counts {
            write!(out, " {count}")?;
        }
        write!(out, "\n{n}")?;
        for t in &m.templates {
            for (i, s) in t.sites.iter().enumerate() {
                for _ in 0..s.states.len().max(1) {
                    write!(out, " {i}")?;
                }
            }
        }
        writeln!(out, "\n{n}")?;
        for (kind, t) in m.templates.iter().enumerate() {
            let (rod, point) = t.serial_shape();
            writeln!(
                out,
                "{kind} {}\n{} {:.20} {}",
                t.name,
                t.copies,
                t.mass,
                t.serial_radius()
            )?;
            writeln!(
                out,
                "{} {} {} {} {} {} {} {}\n0 0 0",
                u8::from(t.planar || t.implicit),
                u8::from(t.implicit),
                u8::from(rod),
                u8::from(point),
                u8::from(t.check_overlap),
                u8::from(t.transitions.is_some()),
                t.serial_transition_size(),
                m.serial_compartment_flags(kind)
            )?;
            vector(out, t.d)?;
            vector(out, t.dr)?;
            let partners = if m.implicit.is_some() {
                vec![1 - kind]
            } else if m.assembly.is_some() {
                m.serial_assembly_neighbors(kind)
            } else {
                pairs::partners(m.rules.pair.as_ref(), kind)
            };
            pairs::list(out, &partners)?;
            writeln!(out, "{}", t.bonds.len())?;
            for [a, b] in &t.bonds {
                writeln!(out, "{a} {b}")?;
            }
            writeln!(out, "{}", t.sites.len())?;
            let mut labeled = Vec::new();
            let mut absolute = offsets[kind];
            for (j, site) in t.sites.iter().enumerate() {
                writeln!(out, "{j} {}", site.name)?;
                vector(out, site.offset)?;
                writeln!(out, "{}", site.states.len().max(1))?;
                if !site.states.is_empty() {
                    labeled.push(j);
                }
                for i in 0..site.states.len().max(1) {
                    let state = site.states.get(i).map_or("\0", String::as_str);
                    writeln!(out, "{absolute} {state}")?;
                    absolute += 1;
                    let (partners, indices) = if let Some(other) = m
                        .implicit
                        .as_ref()
                        .and_then(|s| s.serial_partners(kind, j, i))
                    {
                        (other, vec![0])
                    } else if m.assembly.is_some() {
                        m.serial_assembly_site_lists(kind, j, i)
                    } else {
                        m.serial_site_lists(&offsets, kind, i)
                    };
                    pairs::list(out, &partners)?;
                    pairs::list(out, &indices)?;
                    writeln!(out, "0")?;
                    writeln!(out, "{}", m.serial_site_changes(kind, j, i))?;
                }
            }
            pairs::list(out, &labeled)?;
            write!(out, "{}", pools[kind].len())?;
            for slot in &pools[kind] {
                write!(out, " {slot}")?;
            }
            writeln!(out)?;
            if let Some(Some(table)) = tables.0.get(kind) {
                assembly::write_table(out, table, m.dt)?;
            }
        }
        Ok(())
    }

    fn cpp_component_clocks(&self, out: &mut impl Write, member: usize) -> io::Result<()> {
        let types = self.model.templates.len();
        write!(out, "{types}")?;
        for kind in 0..types {
            let value = self
                .sites
                .transitions
                .0
                .get(kind)
                .and_then(Option::as_ref)
                .map_or(0, |t| t.clocks[member]);
            write!(out, " {value}")?;
        }
        writeln!(out)
    }

    fn cpp_reactions(&self, out: &mut impl Write) -> io::Result<()> {
        if let Some(rules) = &self.model.rules.pair {
            return self.cpp_pair_rules(out, rules);
        }
        if let Some(plane) = &self.model.implicit {
            return write!(out, "#Reactions\n{}", plane.serial_rules(self.model));
        }
        if self.model.assembly.is_some() {
            return write!(
                out,
                "#Reactions\n{}",
                self.model
                    .serial_assembly_rule()
                    .map_err(io::Error::other)?
            );
        }
        let offsets = self.model.serial_state_offsets();
        let (absolute, records) = self.model.independent_records(&offsets);
        let rules = &self.model.rules;
        let changes = &rules.changes;
        let n = changes.len();
        let edits = rules.population_rows.len() + rules.parents.serial.len();
        writeln!(
            out,
            "#Reactions\n{} {n} 0 {edits} 0 {}",
            n + edits,
            self.model.serial_species_count()
        )?;
        for (index, change) in changes.iter().enumerate() {
            self.model.cpp_state_change(
                out,
                (
                    absolute[index],
                    index,
                    change.label.as_deref().unwrap_or("nonspecified"),
                ),
                offsets[change.from.kind],
                change.from,
                change.to,
                change.rates[0].rate,
            )?;
        }
        out.write_all(records.as_bytes())
    }
    fn cpp_particles(&self, out: &mut impl Write) -> io::Result<()> {
        if let Some(rules) = &self.model.rules.pair {
            return self.cpp_pair_points(out, rules);
        }
        if let Some(plane) = &self.model.implicit {
            return self.cpp_surface(out, plane);
        }
        if let Some(a) = &self.model.assembly {
            return self.cpp_assembly(out, a);
        }
        let offsets = self.model.serial_state_offsets();
        let types = self.model.templates.len();
        let n = self.population();
        writeln!(out, "#All Molecules and coordinates\n{n} {n}")?;
        for (i, p) in self.particles.iter().enumerate() {
            let kind = p.kind;
            let t = &self.model.templates[kind];
            // Recompute the current cell on the serial 4x4x4 point grid.
            // The serial reader rebuilds the cell membership on restart.
            let cell = |k: usize| {
                let fraction =
                    0.5 + p.center[k] / self.model.size[k] * if k == 2 { -1. } else { 1. };
                (fraction * 4.).floor().clamp(0., 3.) as usize
            };
            let bin = cell(0) + 4 * cell(1) + 16 * cell(2);
            writeln!(
                out,
                "{i} 0 {i} {kind} {bin}\n{:.20} {} 0 0 0 0",
                t.mass,
                u8::from(t.planar)
            )?;
            vector(out, p.center)?;
            let width = t.sites.len();
            write!(out, "{width}")?;
            for j in 0..width {
                write!(out, " {j}")?;
            }
            writeln!(out, "\n0\n0\n{width}")?;
            let mut base = offsets[kind];
            for (j, site) in t.sites.iter().enumerate() {
                let state = p.states[j];
                let absolute = base + state;
                base += site.states.len().max(1);
                let label = site.states.get(state).map_or("\0", String::as_str);
                writeln!(out, "{absolute} {j} {kind} {state} {label} 0")?;
                let pos = std::array::from_fn(|k| p.center[k] + p.offsets[j][k]);
                vector(out, pos)?;
            }
            write!(out, "{}", "0\n".repeat(6))?;
        }
        writeln!(out, "0\n#All Complexes and their components\n{n} {n}")?;
        for (i, p) in self.particles.iter().enumerate() {
            let t = &self.model.templates[p.kind];
            writeln!(
                out,
                "{i} 0 {} {:.20}\n0 0 {}\n0",
                t.serial_radius(),
                t.mass,
                u8::from(t.planar)
            )?;
            vector(out, p.center)?;
            vector(out, t.d)?;
            vector(out, t.dr)?;
            write!(out, "1 {i}\n{types}")?;
            for kind in 0..types {
                write!(out, " {}", usize::from(kind == p.kind))?;
            }
            writeln!(out, "\n{types}{}", " 0".repeat(types))?;
        }
        writeln!(out, "0\n#Observables\n{}", self.sites.switches.len())?;
        for (label, count) in &self.sites.switches {
            writeln!(out, "{label} {count}")?;
        }
        writeln!(out, "#counterArrays.NLoops .nCancels")?;
        writeln!(out, "0 0 0 0 0 0 0 0 20")?;
        for _ in 0..3 {
            writeln!(out, "0{}", " 0".repeat(19))?;
        }
        let states = self.model.serial_species_count();
        writeln!(out, "#counterArrays.bindPairList\n{states}")?;
        write!(out, "{}", "0\n\n".repeat(states))
    }
}

impl crate::Model {
    pub(crate) fn cpp_state_change(
        &self,
        out: &mut impl Write,
        (abs, rel, label): (usize, usize, &str),
        base: usize,
        source: crate::reaction::Pattern,
        to: usize,
        rate: f64,
    ) -> io::Result<()> {
        let kind = source.kind;
        let template = &self.templates[kind];
        let site = &template.sites[source.site];
        // The relative forward ID can include earlier binding rules.
        // Resolve the grouped switch for its full rate table.
        let change = if self.assembly.is_some() {
            self.rules
                .changes
                .iter()
                .position(|c| c.from == source)
                .ok_or_else(|| io::Error::other("missing assembly switch"))?
        } else {
            rel
        };
        let rates = self.serial_switch_rates(change, base, rate);
        let base = template.serial_site_base(base, source.site);
        let from = source.state.expect("compiled state change");
        // Both directions have a complete rate and state record, but
        // only a forward record carries the geometry placeholder.
        let observation = self.serial_change_observable(change);
        let flag = u8::from(observation.is_some());
        let name = observation.unwrap_or("");
        let conjugate = self.serial_change_back(change);
        if self.serial_reverse_change(change) {
            writeln!(
                out,
                "{} {}\n0 0 0 1\n{flag} {name}\n{rel}\n0",
                abs + 1,
                conjugate.unwrap()
            )?;
        } else {
            writeln!(out, "{abs} {rel} {label}\n0 0 0 1\n{flag} {name} oneStates")?;
            // The binary record comparison distinguishes geometry from IDs
            // by its decimal point, including mixed point conversions.
            if self.uses_assembly()
                || self
                    .rules
                    .pair
                    .as_ref()
                    .is_some_and(|p| p.contact_switches())
            {
                let pair = conjugate.map_or_else(|| "0 -1".to_owned(), |b| format!("1 {b}"));
                writeln!(out, "{pair} 0 1.1 1.0\n-1.0\n-1.0\n1.0 nan nan nan nan nan\n0.0 0.0 1.0\n0.0 0.0 1.0\n0\n0")?;
            } else {
                writeln!(
                    out,
                    "0 -1 0 1.1 1\n-1\n-1\n1 nan nan nan nan nan\n0 0 1\n0 0 1\n0\n0"
                )?;
            }
        }
        writeln!(out, "1 {}\n1 {}", base + from, base + to)?;
        for state in [from, to] {
            writeln!(
                out,
                "1\n{kind}\n{} {} {}\n{} 0",
                site.name,
                base + state,
                source.site,
                site.states[state]
            )?;
        }
        writeln!(out, "{}", rates.len())?;
        for (value, conditions) in rates {
            writeln!(out, "{value:.20e}\n1\n{}", conditions.len())?;
            for condition in conditions {
                writeln!(out, "{condition}")?;
            }
        }
        Ok(())
    }
}
