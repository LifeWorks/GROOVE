mod histogram;
pub(crate) use histogram::Histogram;
mod ranks;
mod system;
mod xyz;
use crate::{Result, Simulation};
use std::{
    fs::{self, File},
    io::{self, BufWriter, Write},
    path::Path,
};
pub use xyz::XyzLayout;

// Match defaultfloat with six significant digits for legacy tables.
pub(crate) fn decimal(x: f64) -> String {
    let scientific = format!("{x:.5e}");
    let (mantissa, exponent) = scientific.split_once('e').unwrap();
    let exponent: i32 = exponent.parse().unwrap();
    let trim = |s: String| {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_owned()
        } else {
            s
        }
    };
    if (-4..6).contains(&exponent) {
        trim(format!("{:.*}", (5 - exponent) as usize, x))
    } else {
        format!("{}e{exponent:+03}", trim(mantissa.to_string()))
    }
}

impl crate::Model {
    pub(crate) fn bonded_due(&self, step: u64, first: bool, last: bool) -> bool {
        self.bonded_write
            .is_some_and(|period| last || (!first && step.is_multiple_of(period)))
    }

    pub(crate) fn archive_due(&self, step: u64, start: u64) -> bool {
        let period = self.checkpoint.unwrap_or_else(|| self.automatic_period());
        step > start && period > 0 && step.is_multiple_of(period)
    }

    pub(crate) fn automatic_period(&self) -> u64 {
        (self.n / 10).max(u64::from(!self.optimized))
    }

    pub(crate) fn frame_due(&self, step: u64, first: u64, last: u64) -> bool {
        self.traj_write > 0
            && (step == first || step == last || step.is_multiple_of(self.traj_write))
    }

    pub(crate) fn transition_due(step: u64, first: u64, last: u64, period: u64) -> bool {
        step == first || (period > 0 && (step == last || step.is_multiple_of(period)))
    }

    pub(crate) fn rank_cif_due(&self, step: u64, first: bool, last: bool) -> bool {
        (first && !self.optimized)
            || self
                .pdb_write
                .is_some_and(|n| first || last || step.is_multiple_of(n))
    }

    fn dimer_header(&self, out: &mut impl Write) -> io::Result<()> {
        write!(out, "TIME (s) \t")?;
        for t in &self.templates {
            if t.implicit {
                continue;
            }
            write!(out, "MONO:{}\tDIMERS W:{}\t", t.name, t.name)?;
        }
        writeln!(out)
    }

    pub(crate) fn header(&self, out: &mut impl Write) -> io::Result<()> {
        write!(out, "Time (s)")?;
        for t in &self.templates {
            for s in &t.sites {
                if s.states.len() <= 1 {
                    write!(out, ",{}({})", t.name, s.name)?
                } else {
                    for state in &s.states {
                        write!(out, ",{}({}~{})", t.name, s.name, state)?
                    }
                }
            }
        }
        if let Some(rules) = &self.rules.pair {
            for rule in rules
                .entries
                .iter()
                .filter(|rule| rule.state_product.is_none())
            {
                write!(out, ",{}", rule.product)?;
            }
        }
        if let Some(rule) = self.implicit.as_ref().filter(|p| p.change.is_none()) {
            write!(out, ",{}", rule.product)?;
        }
        if let Some(rule) = &self.assembly {
            for product in rule.products.iter().filter(|p| p.contact_change.is_none()) {
                write!(out, ",{}", product.label)?;
            }
        }
        writeln!(out)
    }
}

impl Simulation<'_> {
    /// All members of a rank-local assembly belong to this output shard.
    pub(crate) fn local_counts(
        &self,
        out: &mut impl Write,
        histogram: &mut impl Write,
    ) -> io::Result<()> {
        self.counts(out, histogram, &mut io::sink(), None)
    }

    fn counts(
        &self,
        out: &mut impl Write,
        histogram: &mut impl Write,
        dimers: &mut impl Write,
        selection: Option<ranks::Selection<'_>>,
    ) -> io::Result<()> {
        let include = |i: usize| selection.is_none_or(|s| s.includes(i));
        let pool = |free| {
            if selection.is_none_or(|s| s.rank == 0) {
                free
            } else {
                0
            }
        };
        let time = decimal(self.time_seconds());
        write!(out, "{time}")?;
        writeln!(histogram, "Time (s): {time}")?;
        write!(dimers, "{time}\t")?;
        let templates = &self.model.templates;
        if let Some(plane) = &self.model.implicit {
            let n = selection.map_or_else(|| self.population(), |s| s.len());
            let bound = self
                .sites
                .attached
                .iter()
                .enumerate()
                .filter(|(i, v)| include(*i) && **v)
                .count();
            let free = n - bound;
            let capacity = pool(plane.capacity - self.surface_bound());
            let [a, b] = [&templates[0].name, &templates[1].name];
            if capacity > 0 {
                writeln!(histogram, "{capacity}\t{a}: 1.")?;
            }
            if self.model.histogram_mol_states {
                let mut frame = Histogram::default();
                for (i, x) in self
                    .particles
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| include(*i))
                {
                    frame.add(
                        self.model,
                        [(x.kind, x.states.as_slice())],
                        usize::from(self.sites.attached[i]),
                    );
                }
                frame.write(self.model, histogram)?;
            } else {
                if free > 0 {
                    writeln!(histogram, "{free}\t{b}: 1. ")?;
                }
                if bound > 0 {
                    writeln!(histogram, "{bound}\t{a}: 1. {b}: 1. ")?;
                }
            }
            writeln!(dimers, "{n}\t0\t")?;
            if let Some(c) = &plane.change {
                for value in c.populations(self.sites.lipid_conversions) {
                    write!(out, ",{}", pool(value))?;
                }
                for _ in &templates[1].sites {
                    write!(out, ",{n}")?;
                }
                return writeln!(out);
            }
            if templates[1].sites.len() == 1 {
                return writeln!(out, ",{capacity},{free},{bound}");
            }
            write!(out, ",{capacity}")?;
            for site in 0..templates[1].sites.len() {
                write!(out, ",{}", if site == plane.site { free } else { n })?;
            }
            return writeln!(out, ",{bound}");
        }
        let mut monomers = vec![0usize; templates.len()];
        let mut pairs = vec![0usize; templates.len()];
        let mut counts: Vec<Vec<Vec<usize>>> = templates
            .iter()
            .map(|t| {
                t.sites
                    .iter()
                    .map(|s| vec![0; s.states.len().max(1)])
                    .collect()
            })
            .collect();
        let plane = self.model.reservoir();
        let shared = plane.is_some();
        let mut histogram_counts = Histogram::default();
        if shared {
            let free = pool(self.surface_free().unwrap());
            if self.model.lipid_network() {
                for (count, &n) in counts[0][0].iter_mut().zip(&self.sites.free_lipids) {
                    *count = pool(n);
                }
            } else {
                counts[0][0][0] = free;
            }
            if free > 0 {
                writeln!(histogram, "{free}\t{}: 1.", templates[0].name)?;
            }
        }
        for (i, x) in self.particles.iter().enumerate() {
            if !include(i) {
                continue;
            }
            let attached = shared && self.sites.attached[i];
            if !self.complexes.linked(x.id) {
                if attached || self.model.histogram_mol_states {
                    let anchors = if attached { self.anchors(&[i]) } else { 0 };
                    histogram_counts.add(self.model, [(x.kind, x.states.as_slice())], anchors);
                }
                monomers[x.kind] += 1;
            } else if self.model.rules.pair.is_some() {
                continue;
            }
            for (site, &state) in x.states.iter().enumerate() {
                if attached && plane.is_some_and(|s| self.surface_occupied(s, i, site)) {
                    continue;
                }
                if self.model.uses_assembly()
                    && self
                        .partner(crate::Endpoint {
                            particle: x.id,
                            site,
                        })
                        .is_some()
                {
                    continue;
                }
                counts[x.kind][site][state] += 1
            }
        }
        for group in &self.complexes.groups {
            if !include(group[0]) {
                continue;
            }
            if let [left, right] = group.as_slice() {
                let a = self.particles[*left].kind;
                let b = self.particles[*right].kind;
                pairs[a] += 1;
                if a != b {
                    pairs[b] += 1;
                }
            }
            let anchors = if shared { self.anchors(group) } else { 0 };
            let members = group.iter().map(|&i| {
                let x = &self.particles[i];
                (x.kind, x.states.as_slice())
            });
            histogram_counts.add(self.model, members, anchors);
        }
        for (i, t) in templates.iter().enumerate() {
            if t.implicit {
                continue;
            }
            let n = monomers[i];
            let nfree = if shared {
                n - self
                    .particles
                    .iter()
                    .enumerate()
                    .filter(|(idx, p)| {
                        include(*idx)
                            && p.kind == i
                            && self.sites.attached[*idx]
                            && !self.complexes.linked(p.id)
                    })
                    .count()
            } else {
                n
            };
            if nfree > 0 && !self.model.histogram_mol_states {
                writeln!(histogram, "{nfree}\t{}: 1. ", t.name)?;
            }
            write!(dimers, "{n}\t{}\t", pairs[i])?;
        }
        histogram_counts.write(self.model, histogram)?;
        for c in counts.iter().flatten().flatten() {
            write!(out, ",{c}")?
        }
        if let Some(rules) = &self.model.rules.pair {
            let mut products = vec![0usize; rules.entries.len()];
            for (a, b) in self.links() {
                if !include(self.slot(a.particle)) {
                    continue;
                }
                let index = rules
                    .index(
                        &self.particles[self.slot(a.particle)],
                        &self.particles[self.slot(b.particle)],
                    )
                    .expect("validated dynamic bond");
                products[index] += 1;
            }
            for (rule, n) in rules.entries.iter().zip(products) {
                if rule.state_product.is_none() {
                    write!(out, ",{n}")?;
                }
            }
        }
        if let Some(rule) = &self.model.assembly {
            let mut counts = vec![0usize; rule.products.len()];
            if let Some(plane) = plane {
                for (i, (p, &attached)) in
                    self.particles.iter().zip(&self.sites.attached).enumerate()
                {
                    if !include(i) {
                        continue;
                    }
                    if plane.multi() {
                        for &site in &self.sites.anchor_sites[i] {
                            counts[plane
                                .for_site(p.kind, site)
                                .expect("validated surface site")] += 1;
                        }
                    } else if attached {
                        counts[plane.bound_product(self, i)] += 1;
                    }
                }
            }
            for (a, b) in self.links() {
                if !include(self.slot(a.particle)) {
                    continue;
                }
                counts[rule.index(self, [a, b]).expect("validated product")] += 1;
            }
            for (product, n) in rule.products.iter().zip(counts) {
                if product.contact_change.is_none() {
                    write!(out, ",{n}")?;
                }
            }
        }
        writeln!(dimers)?;
        writeln!(out)
    }
    fn frame(&self, out: &mut impl Write, trajectory: bool, scheduled: bool) -> io::Result<()> {
        let count: usize = self.particles.iter().map(|p| p.offsets.len() + 1).sum();
        writeln!(out, "{count}")?;
        if trajectory {
            writeln!(out, "iteration: {}", self.iteration)?
        } else {
            writeln!(out, "mol output final")?
        }
        for i in 0..self.population() {
            let slots = &self.sites.point_slots;
            let p = &self.particles[if scheduled {
                slots.frame_slot(i)
            } else {
                slots.slot(i)
            }];
            let name = &self.model.templates[p.kind].name;
            let name = if trajectory {
                &name[..name.len().min(4)]
            } else {
                name
            };
            let [x, y, z] = p.center;
            for &[a, b, c] in std::iter::once(&[0.; 3]).chain(&p.offsets) {
                writeln!(
                    out,
                    "{name:>4} {:12.6} {:12.6} {:12.6}",
                    x + a,
                    y + b,
                    z + c
                )?;
            }
        }
        Ok(())
    }
    /// Write one self-contained segment to a new directory. Both endpoints
    /// are emitted exactly once, including when the segment has zero steps.
    pub fn run_to(&mut self, end: u64, dir: impl AsRef<Path>) -> Result<()> {
        self.run_segment(end, dir.as_ref(), false)
    }

    pub(crate) fn run_segment(&mut self, end: u64, dir: &Path, export_cpp: bool) -> Result<()> {
        self.run_segment_by(end, dir, export_cpp, None, Self::step)
    }

    pub(crate) fn run_segment_by(
        &mut self,
        end: u64,
        dir: &Path,
        export_cpp: bool,
        rank_count: Option<usize>,
        mut step: impl FnMut(&mut Self) -> Result<()>,
    ) -> Result<()> {
        if end < self.iteration || end > self.model.last_iteration() {
            return Err("target iteration out of range".into());
        }
        let io_err = |e: io::Error| format!("{}: {e}", dir.display());
        let setup = crate::phases::measure("output_setup");
        fs::create_dir(dir).map_err(|e| match e.kind() {
            io::ErrorKind::AlreadyExists => {
                format!(
                    "{}. Choose a new --out directory for each segment",
                    io_err(e)
                )
            }
            io::ErrorKind::NotFound => {
                format!("{}. Create the parent directory of --out first", io_err(e))
            }
            _ => io_err(e),
        })?;
        if self.model.rng_write {
            fs::create_dir(dir.join("RESTARTS")).map_err(io_err)?;
        }
        if self.model.bonded_write.is_some() {
            fs::create_dir(dir.join("COMPLEXES")).map_err(io_err)?;
        }
        if self.model.pdb_write.is_some() || (!self.model.optimized && rank_count.is_some()) {
            fs::create_dir(dir.join("PDB")).map_err(io_err)?;
        }
        if let Some(n) = rank_count {
            self.start_rank_output(dir, n).map_err(io_err)?;
        }
        let mut system_info = self
            .model
            .system_info
            .then(|| File::create(dir.join("system_information.dat")).map(BufWriter::new))
            .transpose()
            .map_err(io_err)?;
        let mut events = crate::events::EventTables::new(dir, self).map_err(io_err)?;
        let mut counts =
            BufWriter::new(File::create(dir.join("copy_numbers_time.dat")).map_err(io_err)?);
        let mut traj = (self.model.traj_write > 0)
            .then(|| File::create(dir.join("trajectory.xyz")).map(BufWriter::new))
            .transpose()
            .map_err(io_err)?;
        let mut psf = BufWriter::new(File::create(dir.join("system.psf")).map_err(io_err)?);
        self.psf(&mut psf).map_err(io_err)?;
        psf.flush().map_err(io_err)?;
        let mut histogram =
            BufWriter::new(File::create(dir.join("histogram_complexes_time.dat")).map_err(io_err)?);
        let mut dimers =
            BufWriter::new(File::create(dir.join("mono_dimer_time.dat")).map_err(io_err)?);
        self.model.dimer_header(&mut dimers).map_err(io_err)?;
        self.model.header(&mut counts).map_err(io_err)?;
        let mut transitions = self
            .model
            .transition_write
            // C++ emits time and section headers even for inputs without
            // recorded types. Native-only output keeps its existing default.
            .or_else(|| export_cpp.then(|| self.model.automatic_period()))
            .map(|period| {
                File::create(dir.join("transition_matrix_time.dat"))
                    .map(|file| (period, BufWriter::new(file)))
            })
            .transpose()
            .map_err(io_err)?;
        let mut rank_tables = Vec::new();
        if let Some(n) = rank_count.filter(|_| self.model.optimized) {
            for rank in 0..n {
                rank_tables.push(
                    ranks::RankTables::open(dir, self, rank, transitions.is_some())
                        .map_err(io_err)?,
                );
            }
        }
        drop(setup);
        let start = self.iteration;
        loop {
            let writing = crate::phases::measure("output");
            let i = self.iteration;
            let edge = i == start || i == end;
            let transition_due = transitions
                .as_ref()
                .is_some_and(|(p, _)| crate::Model::transition_due(i, start, end, *p));
            if let Some((_, writer)) = transitions.as_mut().filter(|_| transition_due) {
                self.write_transitions(writer).map_err(io_err)?;
            }
            if edge || i.is_multiple_of(self.model.time_write) {
                if let Some(writer) = &mut system_info {
                    self.write_system_information(writer).map_err(io_err)?;
                }
                events.record(self).map_err(io_err)?;
                self.counts(&mut counts, &mut histogram, &mut dimers, None)
                    .map_err(io_err)?
            }
            if let Some(n) = rank_count {
                let tables = edge || i.is_multiple_of(self.model.time_write);
                let cif = self.model.rank_cif_due(i, i == start, i == end);
                let changes = i != start && self.model.bond_log && !self.bond_changes.is_empty();
                if tables || cif || (!rank_tables.is_empty() && (transition_due || changes)) {
                    self.rank_output(
                        dir,
                        n,
                        ranks::Frame {
                            counts: tables,
                            cif,
                            transitions: transition_due,
                            changes,
                        },
                        &mut rank_tables,
                    )?;
                }
            }
            if let Some(writer) = traj
                .as_mut()
                .filter(|_| self.model.frame_due(i, start, end))
            {
                self.frame(writer, true, i != start).map_err(io_err)?
            }
            if edge {
                for (emit, file) in [
                    (i == start, "initial_crds.xyz"),
                    (i == end, "final_coords.xyz"),
                ] {
                    if emit {
                        let mut out = BufWriter::new(File::create(dir.join(file)).map_err(io_err)?);
                        self.frame(&mut out, false, false).map_err(io_err)?;
                        out.flush().map_err(io_err)?;
                    }
                }
            }
            if self
                .model
                .pdb_write
                .is_some_and(|n| edge || i.is_multiple_of(n))
            {
                let mut pdb =
                    BufWriter::new(File::create(dir.join(format!("PDB/{i}.pdb"))).map_err(io_err)?);
                self.pdb(&mut pdb).map_err(io_err)?;
                pdb.flush().map_err(io_err)?;
            }
            if self.model.bonded_due(i, i == start, i == end) {
                self.write_bonded(&dir.join("COMPLEXES")).map_err(io_err)?;
            }
            let archive = self.model.archive_due(i, start);
            if archive && self.model.rng_write && !export_cpp {
                self.rng
                    .save_gsl(&dir.join("RESTARTS"), &format!("rng_state{i}"))
                    .map_err(io_err)?;
            }
            if edge
                || i.is_multiple_of(self.model.restart_write)
                || (archive && (export_cpp || self.model.checkpoint.is_some()))
            {
                if let Some((_, writer)) = &mut transitions {
                    writer.flush().map_err(io_err)?;
                }
                if let Some(writer) = &mut system_info {
                    writer.flush().map_err(io_err)?;
                }
                events.flush().map_err(io_err)?;
                for local in &mut rank_tables {
                    local.flush().map_err(io_err)?;
                }
                dimers.flush().map_err(io_err)?;
                histogram.flush().map_err(io_err)?;
                counts.flush().map_err(io_err)?;
                if let Some(writer) = traj.as_mut() {
                    writer.flush().map_err(io_err)?;
                }
                if self.model.rng_write
                    && !(export_cpp && i == end)
                    && (edge || i.is_multiple_of(self.model.restart_write))
                {
                    self.rng.save_gsl(dir, "rng_state").map_err(io_err)?;
                }
                let _saving = crate::phases::measure("checkpoint");
                self.save(dir).map_err(io_err)?;
            }
            if export_cpp && archive {
                self.publish_cpp(dir, true).map_err(io_err)?;
            }
            if i == end {
                if export_cpp {
                    self.publish_cpp(dir, false).map_err(io_err)?;
                }
                break;
            }
            drop(writing);
            let computing = crate::phases::measure("step");
            step(self)?;
            drop(computing);
            events.record_changes(self).map_err(io_err)?;
        }
        if rank_count.is_some() {
            // The committed global tables already represent the exact
            // merge. Keep stable same-step order in the association log.
            let mut names = vec!["copy_numbers_time.dat", "histogram_complexes_time.dat"];
            if self.model.optimized {
                names.extend([
                    "bound_pair_time.dat",
                    "mono_dimer_time.dat",
                    "event_counters_time.dat",
                    "observables_time.dat",
                ]);
                if self.model.bond_log {
                    names.push("assoc_dissoc_time.dat");
                }
                if transitions.is_some() {
                    names.push("transition_matrix_time.dat");
                }
            }
            for name in names {
                fs::copy(dir.join(name), dir.join("mergeOUT").join(name)).map_err(io_err)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::decimal;
    #[test]
    fn legacy_precision() {
        for (x, expected) in [
            (0., "0"),
            (1.95e-5, "1.95e-05"),
            (0.0001, "0.0001"),
            (100000., "100000"),
            (1e6, "1e+06"),
            (0.123456789, "0.123457"),
        ] {
            assert_eq!(decimal(x), expected);
        }
    }
}
