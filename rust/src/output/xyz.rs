//! Match a copy-number table to the explicit particles of a serial XYZ trajectory.
use super::decimal;
use crate::{Model, Result};
use std::collections::BTreeMap;

/// Column mapping for a single model and the matching copy-number header.
/// Free sites contribute once, and each bond contributes both endpoints.
pub struct XyzLayout<'a> {
    model: &'a Model,
    columns: Vec<(usize, Option<usize>)>,
    types: BTreeMap<&'a str, (usize, usize)>,
    sites: usize,
    iterations: bool,
    time_origin: crate::simulation::TimeOrigin,
    removal_widths: Vec<usize>,
}

impl Model {
    /// Match the entire copy-number header, including state and product order.
    pub fn xyz_layout(&self, header: &str) -> Result<XyzLayout<'_>> {
        let mut canonical = Vec::new();
        self.header(&mut canonical).map_err(|e| e.to_string())?;
        let iterations = header.starts_with("Itr,");
        let expected = if iterations {
            header.replacen("Itr,", "Time (s),", 1)
        } else {
            header.to_owned()
        };
        if canonical.strip_suffix(b"\n") != Some(expected.as_bytes()) {
            return Err("copy-number header does not match the XYZ model".into());
        }
        let mut columns = Vec::new();
        let mut offsets = Vec::new();
        let mut types = BTreeMap::new();
        let mut sites = 0;
        for t in &self.templates {
            offsets.push(sites);
            if !t.implicit {
                let label = &t.name[..t.name.len().min(4)];
                if types.insert(label, (sites, t.sites.len())).is_some() {
                    return Err(format!("ambiguous XYZ type {label}"));
                }
            }
            for site in &t.sites {
                columns.extend(std::iter::repeat_n((sites, None), site.states.len().max(1)));
                sites += 1;
            }
        }
        let mut removal_widths: Vec<_> = self
            .rules
            .removal
            .iter()
            .map(|(p, _)| self.templates[p.kind].sites.len() + 1)
            .collect();
        if let Some(pairs) = &self.rules.pair {
            for rule in pairs.entries.iter().filter(|r| r.state_product.is_none()) {
                let [a, b] = rule.reactants.map(|p| offsets[p.kind] + p.site);
                columns.push((a, Some(b)));
            }
            removal_widths.extend(
                pairs
                    .population
                    .deaths
                    .iter()
                    .map(|(p, _)| self.templates[p.kind].sites.len() + 1),
            );
        }
        if let Some(plane) = self.implicit.as_ref().filter(|s| s.change.is_none()) {
            columns.push((offsets[0], Some(offsets[1] + plane.site)));
        }
        if let Some(assembly) = &self.assembly {
            for p in assembly
                .products
                .iter()
                .filter(|p| p.contact_change.is_none())
            {
                columns.push((
                    offsets[p.kinds[0]] + p.sites[0],
                    Some(offsets[p.kinds[1]] + p.sites[1]),
                ));
            }
        }
        Ok(XyzLayout {
            model: self,
            columns,
            types,
            sites,
            iterations,
            time_origin: None,
            removal_widths,
        })
    }
}

impl<'a> XyzLayout<'a> {
    /// Match a serial time column to a restart with elapsed seconds
    /// accumulated under a previous timestep.
    pub fn with_time_origin(mut self, step: u64, seconds: f64) -> Result<Self> {
        if self.iterations {
            return Err("--restart-time requires a time column in seconds".into());
        }
        self.time_origin = crate::simulation::check_origin(self.model, step, step, seconds)?;
        Ok(self)
    }

    /// Absolute step of the next regular copy-number observation.
    pub fn next_observation(&self, step: u64) -> Option<u64> {
        let period = self.model.time_write;
        if period == 0 {
            return None;
        }
        step.checked_add(period - step % period)
    }

    /// Return the particle count and number of XYZ rows per particle for
    /// each visible label. A point at its center still has two rows.
    pub fn population(
        &self,
        step: u64,
        stamp: &str,
        counts: &[u64],
    ) -> Result<BTreeMap<&'a str, (usize, usize)>> {
        if self.time_origin.is_some_and(|(start, _)| step < start) {
            return Err("XYZ frame precedes restart time origin".into());
        }
        let expected = if self.iterations {
            step.to_string()
        } else {
            decimal(crate::simulation::elapsed_seconds(
                self.model,
                step,
                self.time_origin,
            ))
        };
        if step > self.model.last_iteration() || stamp != expected {
            return Err(format!(
                "copy-number time does not match XYZ iteration {step}"
            ));
        }
        if counts.len() != self.columns.len() {
            return Err("wrong copy-number column count".into());
        }
        let mut totals = vec![0usize; self.sites];
        for (&n, &(first, second)) in counts.iter().zip(&self.columns) {
            let n = usize::try_from(n).map_err(|_| "unrepresentable copy number")?;
            for endpoint in std::iter::once(first).chain(second) {
                totals[endpoint] = totals[endpoint]
                    .checked_add(n)
                    .ok_or("invalid site total")?;
            }
        }
        self.types
            .iter()
            .map(|(&name, &(start, size))| {
                let site_totals = &totals[start..start + size];
                let &copies = site_totals
                    .first()
                    .ok_or("XYZ type without a counted site")?;
                if !site_totals.iter().all(|&total| total == copies) {
                    return Err(format!("inconsistent copy numbers for XYZ type {name}"));
                }
                Ok((name, (copies, size + 1)))
            })
            .collect()
    }

    /// The old serial writer can include whole removed particles in the
    /// declared length. Require a matching removal channel and row width.
    pub fn permits_extra_rows(&self, extra: usize) -> bool {
        self.removal_widths
            .iter()
            .any(|&width| extra.is_multiple_of(width))
    }
}
