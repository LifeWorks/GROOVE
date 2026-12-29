//! Print compiled declarations without constructing particles or consuming random draws.
use crate::reaction::{Pattern, ReleaseAction};
use crate::Model;
use std::io::{self, Write};

fn label(name: &Option<String>) -> &str {
    name.as_deref().unwrap_or("-")
}

impl Model {
    pub(crate) fn describe(&self, out: &mut impl Write) -> io::Result<()> {
        writeln!(out, "Iterations {}  timeStep {} us", self.n, self.dt)?;
        if self.optimized {
            writeln!(out, "NERDSS optimized 1.4 conventions")?;
        }
        let auto = self.automatic_period();
        writeln!(
            out,
            "Periods timeWrite={} trajWrite={} restartWrite={} checkPoint={} transitionWrite={}",
            self.time_write,
            self.traj_write,
            self.restart_write,
            self.checkpoint.unwrap_or(auto),
            self.transition_write.unwrap_or(auto)
        )?;
        let period = |n: Option<u64>| n.map_or(-1, i128::from);
        writeln!(
            out,
            "Outputs pdbWrite={} bondedComplexWrite={} RNGwrite={} assocDissocWrite={}",
            period(self.pdb_write),
            period(self.bonded_write),
            self.rng_write,
            self.bond_log
        )?;
        if self.histogram_mol_states {
            writeln!(out, "Outputs histogramMolStates=true")?;
        }
        if self.initial_stream {
            writeln!(
                out,
                "Fresh input fromRestart=true (optional rng_state after placement)"
            )?;
        }
        if let Some(r) = self.sphere_radius() {
            writeln!(out, "Sphere radius={r} nm")?;
        } else {
            writeln!(out, "Box size={:?} nm", self.size)?;
        }
        if let Some(c) = &self.compartment {
            writeln!(
                out,
                "Compartment radius={} nm diffusion={} density={}",
                c.radius, c.diffusion, c.density
            )?;
        }
        let (sep, scale) = self
            .assembly
            .as_ref()
            .map_or(self.point_limits, |r| (r.separation, r.max_move));
        writeln!(
            out,
            "Association overlapSepLimit={sep} scaleMaxDisplace={scale} clusterOverlapCheck={}",
            self.cluster_overlap
        )?;
        let offsets = self.serial_state_offsets();
        for (k, t) in self.templates.iter().enumerate() {
            let (rod, point) = t.serial_shape();
            writeln!(
                out,
                "\nTemplate {k} {} copies={} mass={} radius={} nm",
                t.name,
                t.copies,
                t.mass,
                t.serial_radius()
            )?;
            writeln!(out, "  D={:?} nm^2/us Dr={:?} rad^2/us", t.d, t.dr)?;
            write!(
                out,
                "  point={point} rod={rod} promoter={} lipid={} implicit={}",
                t.fiber,
                t.planar || t.implicit,
                t.implicit
            )?;
            if let Some(c) = &self.compartment {
                write!(out, " insideCompartment={}", c.interior(k))?;
            }
            writeln!(
                out,
                "\n  checkOverlap={} countTransition={} transitionMatrixSize={}",
                t.check_overlap,
                t.transitions.is_some(),
                t.serial_transition_size()
            )?;
            for (i, site) in t.sites.iter().enumerate() {
                let base = t.serial_site_base(offsets[k], i);
                write!(out, "  Site {i} {} offset={:?} nm", site.name, site.offset)?;
                if site.states.is_empty() {
                    write!(out, " absolute={base}")?;
                } else {
                    for (j, state) in site.states.iter().enumerate() {
                        write!(out, " {state}={}", base + j)?;
                    }
                }
                writeln!(out)?;
            }
        }
        writeln!(out, "\nReactions in declaration order (compiled rates)")?;
        for (i, (_, row)) in self.reaction_descriptions().into_iter().enumerate() {
            writeln!(out, "  {i} {row}")?;
        }
        Ok(())
    }

    fn endpoint(&self, p: Pattern) -> String {
        let t = &self.templates[p.kind];
        let site = &t.sites[p.site];
        let state = p
            .state
            .and_then(|s| site.states.get(s))
            .map_or_else(String::new, |state| format!("~{state}"));
        format!("{}({}{state})", t.name, site.name)
    }

    fn endpoints(&self, patterns: &[Pattern]) -> String {
        patterns
            .iter()
            .map(|&p| self.endpoint(p))
            .collect::<Vec<_>>()
            .join(" + ")
    }

    fn reaction_descriptions(&self) -> Vec<(usize, String)> {
        let mut rows = Vec::new();
        for c in &self.rules.changes {
            let mut row = format!(
                "state {} -> {} label={} observe={}",
                self.endpoint(c.from),
                self.endpoint(Pattern {
                    state: Some(c.to),
                    ..c.from
                }),
                label(&c.label),
                label(&c.observable)
            );
            for rate in &c.rates {
                row.push_str(&format!("\n    rate={}", rate.rate));
                if !rate.conditions.is_empty() {
                    row.push_str(&format!(" requires {}", self.endpoints(&rate.conditions)));
                }
            }
            rows.push((c.line, row));
        }
        for p in &self.rules.population_rows {
            let t = &self.templates[p.kind];
            let name = if p.state.is_some() {
                self.endpoint(Pattern {
                    kind: p.kind,
                    site: 0,
                    state: p.state,
                })
            } else {
                t.name.clone()
            };
            let (mut row, target) = if let Some(r) = p.source_radius {
                (
                    format!("source NULL -> {name} radius={r}"),
                    self.rules.target_sources.contains(&p.kind),
                )
            } else {
                (
                    format!("sink {name} -> NULL"),
                    self.rules.target_sinks.contains(&p.kind),
                )
            };
            if target {
                row.push_str(&format!(" target={}", t.copies));
            }
            if let Some(states) = self
                .rules
                .body_births
                .get(&p.kind)
                .filter(|_| p.source_radius.is_some())
            {
                for (s, &v) in t.sites.iter().zip(states) {
                    if let Some(value) = s.states.get(v) {
                        row.push_str(&format!(" {}~{value}", s.name));
                    }
                }
            }
            if let Some(states) = self
                .rules
                .body_sinks
                .get(&p.kind)
                .filter(|_| p.source_radius.is_none())
            {
                for (s, v) in t.sites.iter().zip(states) {
                    if let Some(value) = v.and_then(|i| s.states.get(i)) {
                        row.push_str(&format!(" {}~{value}", s.name));
                    }
                }
            }
            rows.push((
                p.line,
                format!("{row} rate={} observe={}", p.rate, label(&p.observable)),
            ));
        }
        for set in std::iter::once(&self.rules.parents)
            .chain(self.rules.pair.iter().map(|rules| &rules.population))
        {
            for edit in &set.serial {
                let parent = self.endpoints(&edit.parents);
                let row = match edit.child {
                    Some(c) if edit.parents.is_empty() => {
                        format!("source NULL -> {}", self.endpoint(c))
                    }
                    Some(c) => format!("creation {parent} -> {parent} + {}", self.endpoint(c)),
                    None => format!("sink {parent} -> NULL"),
                };
                rows.push((
                    edit.line,
                    format!(
                        "{row} rate={} radius={} observe={}",
                        edit.rate,
                        edit.radius,
                        label(&edit.observable)
                    ),
                ));
            }
        }
        if let Some(pair) = &self.rules.pair {
            for c in pair.serial_changes() {
                let to = match c.action {
                    ReleaseAction::Change(s) => self.endpoint(Pattern {
                        state: Some(s),
                        ..c.source
                    }),
                    ReleaseAction::Remove => "NULL".to_owned(),
                };
                rows.push((
                    c.line,
                    format!(
                        "free {} -> {to} rate={} label={} observe={}",
                        self.endpoint(c.source),
                        c.free_rate,
                        c.label,
                        label(&c.observable)
                    ),
                ));
            }
            for r in &pair.entries {
                let reactants = self.endpoints(&r.reactants);
                let mut row = if let Some(p) = r.state_product {
                    let way = if r.reverse_switch {
                        "reverse contact"
                    } else {
                        "contact"
                    };
                    format!("{way} {reactants} -> {}", self.endpoint(p))
                } else {
                    let arrow = if r.reversible { "<->" } else { "->" };
                    format!("binding {reactants} {arrow} {}", r.product)
                };
                row.push_str(&format!(
                    " sigma={} on={} off={} label={} observe={}",
                    r.kernel.radius(),
                    r.serial_rates[0],
                    r.serial_rates[1],
                    label(&r.label),
                    label(&r.observable)
                ));
                row.push_str(&format!(
                    " bindRadSameCom={} length3Dto2D={} area3Dto1D={}",
                    r.same_complex_radius, r.surface_length, r.capture_area
                ));
                if let Some(c) = &r.coupling {
                    row.push_str(&format!(" coupled={} probability={}", c.label, c.chance));
                }
                rows.push((r.line, row));
            }
        }
        if let Some(a) = &self.assembly {
            for p in &a.products {
                let ends: [Pattern; 2] = std::array::from_fn(|i| Pattern {
                    kind: p.kinds[i],
                    site: p.sites[i],
                    state: p.states[i],
                });
                let mut row = if let Some(change) = p.contact_change {
                    format!(
                        "contact {} -> {}",
                        self.endpoints(&ends),
                        self.endpoint(Pattern {
                            state: Some(change.target),
                            ..ends[change.side]
                        })
                    )
                } else {
                    format!("binding {} <-> bond", self.endpoints(&ends))
                };
                row.push_str(&format!(
                    " sigma={} label={} observe={} length3Dto2D={} loopCutoff={}",
                    p.radius,
                    p.label,
                    label(&p.observable),
                    p.surface_length,
                    p.loop_cutoff
                ));
                let angles = p.angles;
                let values = [
                    angles.theta[0],
                    angles.theta[1],
                    angles.phi[0],
                    angles.phi[1],
                    angles.omega,
                ]
                .map(|v| v.map_or_else(|| "nan".to_owned(), |v| v.to_string()));
                row.push_str(&format!(
                    "\n    angles=[{}] normals={:?}",
                    values.join(", "),
                    angles.normals
                ));
                for ([on, off], sides) in p.serial_rates() {
                    row.push_str(&format!("\n    on={on} off={off}"));
                    for (i, sites) in sides.into_iter().enumerate() {
                        for (site, bound, state) in sites {
                            let requirement = self.endpoint(Pattern {
                                kind: p.kinds[i],
                                site,
                                state,
                            });
                            row.push_str(&format!(
                                " requires[{}]={requirement}:{}",
                                i + 1,
                                if bound { "bound" } else { "free" }
                            ));
                        }
                    }
                }
                if let Some(c) = &p.switch_on_release {
                    row.push_str(&format!(" coupled={} probability={}", c.label, c.chance));
                }
                rows.push((p.line, row));
            }
        }
        if let Some(surface) = &self.implicit {
            let a = &self.templates[0];
            let b = &self.templates[1];
            let mut row = format!(
                "implicit {}({}) + {}({})",
                a.name, a.sites[0].name, b.name, b.sites[surface.site].name
            );
            if let Some(change) = &surface.change {
                let states = &a.sites[0].states;
                row.push_str(&format!(
                    " {} -> {} observe={}",
                    states[change.source],
                    states[change.target],
                    label(&change.label)
                ));
            } else {
                row.push_str(&format!(" <-> {}", surface.product));
            }
            rows.push((
                0,
                format!(
                    "{row} sigma={} on={} off={} capacity={} length3Dto2D={}",
                    surface.radius,
                    surface.serial_rates[0],
                    surface.serial_rates[1],
                    surface.capacity,
                    surface.surface_length
                ),
            ));
        }
        if let Some(c) = &self.compartment {
            for r in &c.transfers {
                let ends: [String; 2] = std::array::from_fn(|i| {
                    self.endpoint(Pattern {
                        kind: r.kinds[i],
                        site: r.sites[i],
                        state: r.states[i],
                    })
                });
                rows.push((
                    r.line,
                    format!(
                        "transfer {} <-> {} sigma={} inward={} outward={}",
                        ends[0], ends[1], r.contact, r.rates[0], r.rates[1]
                    ),
                ));
            }
        }
        rows.sort_by_key(|(line, _)| *line);
        rows
    }
}

// Match the optimized startup report once on the writing rank. A
// population can occupy many small complexes even for a narrow table.
fn transition_summary(model: &Model, lines: &mut Vec<String>) {
    if !model.optimized {
        return;
    }
    let rules = &model.rules;
    for (kind, t) in model.templates.iter().enumerate() {
        let Some(width) = t.transitions else {
            continue;
        };
        let (name, n) = (&t.name, t.copies);
        lines.push(format!("Molecule {name}: counting transitions with transitionMatrixSize = {width}, system holds {n} copies."));
        if n > width {
            lines.push(format!("WARNING: molecule {name} has transitionMatrixSize = {width} but the system holds {n} copies. The transition table represents complexes containing up to {width} copies of {name}."));
        } else if rules.parents.can_create(kind)
            || rules
                .pair
                .as_ref()
                .is_some_and(|r| r.population.can_create(kind))
            || rules.sources.iter().any(|(p, _)| p.kind == kind)
            || rules.body_births.contains_key(&kind)
        {
            lines.push(format!("WARNING: molecule {name} is produced by a creation reaction. Choose transitionMatrixSize for the largest expected complex."));
        }
    }
}

impl Model {
    /// Shared CLI and desktop notices for an already compiled model.
    pub fn compatibility_notes(&self) -> Vec<String> {
        let model = self;
        let mut lines = vec![];
        transition_summary(model, &mut lines);
        if model.uses_implicit_surface() {
            lines.push("Experimental implicit surface. Attachment geometry and boundary behavior may differ from C++.".to_owned());
        } else if model.uses_assembly() {
            lines.push("Experimental rigid assembly. Encounter ordering, rejection and loop dynamics may differ from C++.".to_owned());
        } else if model.uses_dynamic_pairs() {
            lines.push("Experimental point pairs. Multi-particle ordering and overlap retries may differ from C++.".to_owned());
        }
        lines
    }
}
