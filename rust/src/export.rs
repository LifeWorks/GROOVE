//! Serial text checkpoint output for state changes on independent points.
//! Use the field order in src/io/write_restart.cpp at the serial baseline.
use crate::{input::Vec3, Result, Simulation};
use std::{
    fs,
    io::{self, BufWriter, Write},
    path::Path,
};

fn vector(out: &mut impl Write, [x, y, z]: Vec3) -> io::Result<()> {
    writeln!(out, "{x:.20} {y:.20} {z:.20}")
}

impl Simulation<'_> {
    /// Run a segment with the usual native checkpoint and a final serial
    /// restart.dat plus matching LP64 GSL rng_state. Both files are needed
    /// for C++ continuation. Also publish numbered pairs at checkPoint
    /// intervals. Supports a single type of unlinked stateful points.
    pub fn run_to_with_cpp(&mut self, end: u64, dir: impl AsRef<Path>) -> Result<()> {
        self.check_cpp_export()?;
        self.run_segment(end, dir.as_ref(), true)
    }

    fn check_cpp_export(&self) -> Result<()> {
        let m = self.model;
        let [t] = m.templates.as_slice() else {
            return Err("C++ export requires one point type".into());
        };
        if m.uses_dynamic_pairs()
            || self.complexes.len() != 0
            || !m.rules.sources.is_empty()
            || !m.rules.removal.is_empty()
            || m.rules.changes.is_empty()
            || self.population() == 0
            || t.copies != self.population()
            || t.sites.len() != 1
            || t.sites[0].offset != [0.; 3]
            || t.sites[0]
                .states
                .iter()
                .any(|v| v.len() != 1 || !v.is_ascii())
            || self
                .particles
                .iter()
                .enumerate()
                .any(|(i, p)| p.id.0 != i as u64)
        {
            return Err("C++ export requires unlinked, single-site state-change points with single-character labels".into());
        }
        Ok(())
    }

    pub(crate) fn publish_cpp(&self, dir: &Path, numbered: bool) -> io::Result<()> {
        let (dir, suffix) = if numbered {
            let archive = dir.join("RESTARTS");
            fs::create_dir_all(&archive)?;
            (archive, self.iteration.to_string())
        } else {
            (dir.to_owned(), String::new())
        };
        let tmp = dir.join(format!("restart{suffix}.dat.tmp"));
        let mut out = BufWriter::new(fs::File::create(&tmp)?);
        self.cpp_parameters(&mut out)?;
        self.cpp_template(&mut out)?;
        self.cpp_reactions(&mut out)?;
        self.cpp_particles(&mut out)?;
        out.flush()?;
        drop(out);
        // A numbered restart is made visible only after its own stream.
        // No earlier checkpoint uses either of these final names.
        self.rng.save_gsl(&dir, &format!("rng_state{suffix}"))?;
        fs::rename(tmp, dir.join(format!("restart{suffix}.dat")))
    }

    fn cpp_parameters(&self, out: &mut impl Write) -> io::Result<()> {
        let m = self.model;
        let count = self.population();
        let n = m.templates[0].sites[0].states.len();
        let period = (m.n / 10).max(1);
        let time = self.iteration as f64 * m.dt * 1e-6;
        writeln!(out, "#Parameters--update these for restart")?;
        writeln!(
            out,
            "numItr = {}\ncurrItr = {}\ncurrSimTime (s) = {time:.20e}",
            m.n, self.iteration
        )?;
        writeln!(
            out,
            "numMolTypes = 1\nnumTotalSpecies = {n}\nnumComplexs = {count}"
        )?;
        writeln!(
            out,
            "numTotalUnits = {}\nnumLipids = 0\ntimestep = {:.20}\nmax2DRxns = 10000",
            2 * count,
            m.dt
        )?;
        write!(out, "simulDimensions = ")?;
        vector(out, m.size)?;
        let (area, geometry) = match m.sphere_radius() {
            Some(r) => (4. * std::f64::consts::PI * r * r, format!("0 1 {r:.20}")),
            None => (m.size[0] * m.size[1], "1 0 0".to_string()),
        };
        writeln!(out, "membrane = -1 0 0 0 0 {area:.20}")?;
        writeln!(
            out,
            "implicitLipidStates =\nimplicitLipidsParams = 0 0 {geometry} 0 0"
        )?;
        writeln!(out, "ifaceOverlapSepLimit = 0.1\nrMaxLimit = 0")?;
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
            "checkPoint = {}\nscaleMaxDisplace = 100\ntransitionWrite = {period}",
            m.checkpoint.unwrap_or(period)
        )?;
        writeln!(
            out,
            "clusterOverlapCheck = 0\nRNGwrite = {}\nbondedComplexWrite = {}\n1 0",
            u8::from(m.rng_write),
            m.bonded_write.map_or(-1, i128::from)
        )
    }

    fn cpp_template(&self, out: &mut impl Write) -> io::Result<()> {
        let t = &self.model.templates[0];
        let site = &t.sites[0];
        let n = site.states.len();
        let count = self.population();
        writeln!(out, "#MolTemplates\n1 {count}\n{n}{}\n{n}", " 0".repeat(n))?;
        writeln!(out, "0 {}\n{count} {:.20} 0.0001", t.name, t.mass)?;
        writeln!(out, "0 0 0 1 0 0 500 0 0 0 -1\n0 0 0")?;
        vector(out, t.d)?;
        vector(out, t.dr)?;
        writeln!(out, "0\n{}", t.bonds.len())?;
        for [a, b] in &t.bonds {
            writeln!(out, "{a} {b}")?;
        }
        writeln!(out, "1\n0 {}\n0 0 0\n{n}", site.name)?;
        for (i, state) in site.states.iter().enumerate() {
            writeln!(out, "{i} {state}\n0\n0\n0")?;
            // The compiler enforces at most one outgoing rule per state.
            if let Some(index) = self
                .model
                .rules
                .changes
                .iter()
                .position(|c| c.from.state == Some(i))
            {
                writeln!(out, "1 {index} -1")?;
            } else {
                writeln!(out, "0")?;
            }
        }
        write!(out, "1 0\n{count}")?;
        for i in 0..count {
            write!(out, " {i}")?;
        }
        writeln!(out)
    }

    fn cpp_reactions(&self, out: &mut impl Write) -> io::Result<()> {
        let site = &self.model.templates[0].sites[0];
        let changes = &self.model.rules.changes;
        let n = changes.len();
        writeln!(out, "#Reactions\n{n} {n} 0 0 0 {}", site.states.len())?;
        for (index, change) in changes.iter().enumerate() {
            let from = change.from.state.expect("compiled state change");
            let to = change.to;
            // One-way unimolecular change, no binding geometry or coupling.
            writeln!(out, "{index} {index} nonspecified\n0 0 0 1\n0  oneStates")?;
            writeln!(
                out,
                "0 -1 0 1.1 1\n-1\n-1\n1 nan nan nan nan nan\n0 0 1\n0 0 1\n0\n0"
            )?;
            writeln!(out, "1 {from}\n1 {to}")?;
            for state in [from, to] {
                writeln!(
                    out,
                    "1\n0\n{} {state} 0\n{} 0",
                    site.name, site.states[state]
                )?;
            }
            writeln!(out, "1\n{:.20e}\n1\n0", change.rate)?;
        }
        Ok(())
    }

    fn cpp_particles(&self, out: &mut impl Write) -> io::Result<()> {
        let t = &self.model.templates[0];
        let n = self.population();
        writeln!(out, "#All Molecules and coordinates\n{n} {n}")?;
        for (i, p) in self.particles.iter().enumerate() {
            // Recompute the current cell on the serial 4x4x4 point grid.
            // The serial reader rebuilds the cell membership on restart.
            let cell = |k: usize| {
                let fraction =
                    0.5 + p.center[k] / self.model.size[k] * if k == 2 { -1. } else { 1. };
                (fraction * 4.).floor().clamp(0., 3.) as usize
            };
            let bin = cell(0) + 4 * cell(1) + 16 * cell(2);
            writeln!(out, "{i} 0 {i} 0 {bin}\n{:.20} 0 0 0 0 0", t.mass)?;
            vector(out, p.center)?;
            let state = p.states[0];
            writeln!(
                out,
                "1 0\n0\n0\n1\n{state} 0 0 {state} {} 0",
                t.sites[0].states[state]
            )?;
            vector(out, p.center)?;
            write!(out, "{}", "0\n".repeat(6))?;
        }
        writeln!(out, "0\n#All Complexes and their components\n{n} {n}")?;
        for (i, p) in self.particles.iter().enumerate() {
            writeln!(out, "{i} 0 0.0001 {:.20}\n0 0 0\n0", t.mass)?;
            vector(out, p.center)?;
            vector(out, t.d)?;
            vector(out, t.dr)?;
            writeln!(out, "1 {i}\n1 1\n1 0")?;
        }
        writeln!(out, "0\n#Observables\n0\n#counterArrays.NLoops .nCancels")?;
        writeln!(out, "0 0 0 0 0 0 0 0 20")?;
        for _ in 0..3 {
            writeln!(out, "0{}", " 0".repeat(19))?;
        }
        let states = t.sites[0].states.len();
        writeln!(out, "#counterArrays.bindPairList\n{states}")?;
        write!(out, "{}", "0\n\n".repeat(states))
    }
}
