//! Per-type component size changes. Clocks are stored in steps to avoid
//! rounding elapsed times on a continuation.
use crate::{output::decimal, Model, Result, Simulation};
use std::io::{self, Write};

#[derive(Clone, Default)]
pub(crate) struct Transitions(pub Vec<Option<Table>>);

#[derive(Clone)]
pub(crate) struct Table {
    pub last: u64,
    pub clocks: Vec<u64>,
    pub matrix: Vec<Vec<u64>>,
    pub lifetimes: Vec<Vec<u64>>,
}

impl Transitions {
    pub fn new(model: &Model, count: usize) -> Self {
        Self(
            model
                .templates
                .iter()
                .map(|t| {
                    t.transitions.map(|size| Table {
                        last: 0,
                        clocks: vec![0; count],
                        matrix: vec![vec![0; size]; size],
                        lifetimes: vec![vec![]; size],
                    })
                })
                .collect(),
        )
    }
}

impl Table {
    // The serial writer uses fixed-point seconds with 20 fractional digits.
    // Reject ambiguous durations instead of silently rounding to a different tick.
    pub(crate) fn serial_steps(seconds: f64, dt: f64, last: u64) -> Result<u64> {
        let tick = dt / 1e6;
        let tolerance = 5e-21 + 4. * f64::EPSILON * seconds.abs();
        let steps = (seconds / tick).round();
        if seconds < 0.
            || !steps.is_finite()
            || tolerance >= tick * 0.5
            || steps as u64 > last
            || (steps * tick - seconds).abs() > tolerance
        {
            return Err("invalid or ambiguous assembly lifetime".into());
        }
        Ok(steps as u64)
    }

    // The current step counts as a transition, not a stay. When several
    // events occur in one step, the first scan already counted a stay
    // for every untouched component. Remove it for each later departure.
    fn departure(&mut self, size: usize, elapsed: u64) -> Result<()> {
        if size == 0 {
            return Ok(());
        }
        if elapsed == 0 {
            let v = &mut self.matrix[size - 1][size - 1];
            *v = v.checked_sub(1).ok_or("missing transition diagonal")?;
            Ok(())
        } else {
            self.add(size, size, elapsed - 1)
        }
    }

    fn add(&mut self, to: usize, from: usize, n: u64) -> Result<()> {
        if from == 0 || to == 0 {
            return Ok(());
        }
        let cell = self
            .matrix
            .get_mut(to - 1)
            .and_then(|row| row.get_mut(from - 1))
            .ok_or("transition matrix size exceeded")?;
        *cell = cell.checked_add(n).ok_or("transition counter overflow")?;
        Ok(())
    }
}

impl Simulation<'_> {
    /// Update after the link graph has changed. The retained component is
    /// on the left, and the newly attached or detached group on the right.
    pub(crate) fn record_change(
        &mut self,
        left: &[usize],
        right: &[usize],
        merge: bool,
    ) -> Result<()> {
        self.sites.transitions.record(
            &self.particles,
            &self.complexes,
            self.iteration,
            (left, right),
            merge,
            self.model.optimized,
        )
    }
}

impl Transitions {
    // Point events within one step have disjoint endpoints. Only the
    // first size change per type scans other groups. At that point every
    // other group's size for this type still matches the pre-step graph.
    pub(crate) fn record(
        &mut self,
        particles: &[crate::simulation::Particle],
        complexes: &crate::complex::Complexes,
        now: u64,
        (left, right): (&[usize], &[usize]),
        merge: bool,
        optimized: bool,
    ) -> Result<()> {
        for (kind, table) in self.0.iter_mut().enumerate() {
            let Some(table) = table else { continue };
            let count =
                |group: &[usize]| group.iter().filter(|&&i| particles[i].kind == kind).count();
            let (a, b) = (count(left), count(right));
            let sum = a + b;
            if sum > table.matrix.len() {
                return Err("transition matrix size exceeded".into());
            }
            let mut clock = table.clocks[left[0]];
            if b > 0 {
                let elapsed = now - table.last;
                if merge {
                    table.lifetimes[b - 1].push(now - table.clocks[right[0]]);
                    if a > 0 {
                        table.lifetimes[a - 1].push(now - clock);
                        clock = now;
                    }
                    for size in [a, b] {
                        table.add(sum, size, 1)?;
                        table.departure(size, elapsed)?;
                    }
                    // The departures above cover both participating groups.
                    // Only the historical replay counts the former right
                    // component once more. 1.4 follows live groups (#622).
                    if !optimized {
                        table.add(b, b, elapsed)?;
                    }
                } else {
                    table.lifetimes[sum - 1].push(now - clock);
                    clock = now;
                    table.add(a, sum, 1)?;
                    table.add(b, sum, 1)?;
                    table.departure(sum, elapsed)?;
                }
                if elapsed != 0 {
                    let owners = [left[0], right[0]].map(|i| complexes.owner(particles[i].id));
                    for (i, p) in particles.iter().enumerate() {
                        let owner = complexes.owner(p.id);
                        if owner.0 != p.id || owners.contains(&owner) {
                            continue;
                        }
                        let size = complexes
                            .members(p.id)
                            .map_or(usize::from(particles[i].kind == kind), count);
                        table.add(size, size, elapsed)?;
                    }
                }
                table.last = now;
            }
            for &i in left {
                table.clocks[i] = clock;
            }
            for &i in right {
                table.clocks[i] = if merge { clock } else { now };
            }
        }
        Ok(())
    }
}

impl Simulation<'_> {
    pub(crate) fn transition_tables(&self) -> std::borrow::Cow<'_, Transitions> {
        // Independent particles have no join/split events. As in write_transition,
        // emit the requested zero matrices and empty lifetime bins at every
        // observation, including after a native restart. No clocks are needed.
        if !self.model.uses_assembly()
            && self.model.rules.pair.is_none()
            && self.model.records_transitions()
        {
            std::borrow::Cow::Owned(Transitions::new(self.model, 0))
        } else {
            std::borrow::Cow::Borrowed(&self.sites.transitions)
        }
    }

    pub(crate) fn write_transitions(&self, out: &mut impl Write) -> io::Result<()> {
        self.transition_tables()
            .write(self.model, self.time_seconds(), out)
    }
}

impl Transitions {
    pub(crate) fn write(&self, model: &Model, time: f64, out: &mut impl Write) -> io::Result<()> {
        self.write_owned(model, time, out, true)
    }
    pub(crate) fn write_owned(
        &self,
        model: &Model,
        time: f64,
        out: &mut impl Write,
        owner: bool,
    ) -> io::Result<()> {
        let seconds = |steps: u64| decimal(steps as f64 * model.dt * 1e-6);
        writeln!(out, "time: {}", decimal(time))?;
        writeln!(out, "transition matrix for each mol type: ")?;
        for (template, table) in model.templates.iter().zip(&self.0) {
            if let Some(table) = table {
                writeln!(out, "{}", template.name)?;
                for row in &table.matrix {
                    for value in row {
                        write!(out, " {}", if owner { *value } else { 0 })?;
                    }
                    writeln!(out)?;
                }
            }
        }
        writeln!(out, "lifetime for each mol type: ")?;
        for (template, table) in model.templates.iter().zip(&self.0) {
            if let Some(table) = table {
                writeln!(out, "{}", template.name)?;
                for (size, times) in table.lifetimes.iter().enumerate() {
                    writeln!(out, "size of the cluster:{}", size + 1)?;
                    for &steps in times.iter().filter(|_| owner) {
                        write!(out, " {}", seconds(steps))?;
                    }
                    writeln!(out)?;
                }
            }
        }
        Ok(())
    }
}
