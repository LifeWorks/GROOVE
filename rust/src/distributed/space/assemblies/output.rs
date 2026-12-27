//! Per-rank rigid poses carry all endpoints, including their rotations
//! and local states. A trajectory row never references a remote bond.
use super::super::dynamics::{balance::Trace, output::RankOutput};
use super::*;
use std::{
    fs::{self, File},
    io::{self, BufWriter, Write},
    path::Path,
    time::Instant,
};

const POSES: &str = "step\tid\tkind\tx\ty\tz\tcomplex\tsites";
const EVENTS:&str="step\tparticles\tcomplexes\tbonds\tregions\tassociations\tcross\treleases\tmigrated\tmigrated_linked\treplays";

fn poses(out: &mut impl Write, sim: &Simulation<'_>) -> io::Result<()> {
    for p in &sim.particles {
        let [x, y, z] = p.center;
        let owner = sim.complexes.owner(p.id).0;
        write!(
            out,
            "{}\t{}\t{}\t{x}\t{y}\t{z}\t{}\t",
            sim.iteration, p.id.0, p.kind, owner.0
        )?;
        for (i, (&[dx, dy, dz], &state)) in p.offsets.iter().zip(&p.states).enumerate() {
            if i > 0 {
                write!(out, "|")?;
            }
            write!(out, "{dx},{dy},{dz},{state},")?;
            if let Some(q) = sim.complexes.partner(Endpoint {
                particle: p.id,
                site: i,
            }) {
                write!(out, "{},{}", q.particle.0, q.site)?;
            } else {
                write!(out, "-,-")?;
            }
        }
        writeln!(out)?;
    }
    Ok(())
}

impl Assemblies<'_> {
    pub(crate) fn run(
        &mut self,
        team: &mut dyn Exchange,
        end: u64,
        dir: &Path,
        rebalance: Option<crate::distributed::space::Rebalance>,
        profiling: crate::distributed::space::RunProfile,
        rank_output: bool,
    ) -> Result<()> {
        if end < self.step {
            return Err("final step precedes rigid checkpoint".into());
        }
        let first = self.step;
        let profile_exchange = profiling.exchange;
        let mut startup = profiling.begin(team)?;
        let error = |e: io::Error| e.to_string();
        fs::create_dir_all(dir).map_err(error)?;
        let open = |name: &str, header: &str| -> io::Result<_> {
            let mut writer = BufWriter::new(File::create_new(
                dir.join(format!("{name}-{}.tsv", self.rank)),
            )?);
            writeln!(writer, "{header}")?;
            Ok(writer)
        };
        let mut positions = (self.model.traj_write > 0)
            .then(|| open("particles", POSES))
            .transpose()
            .map_err(error)?;
        let edited = self.model.bulk_edit_kinds();
        let mixed = self.model.templates.len() > 1;
        let several_sources = self.model.rules.sources.len() > 1;
        let many = (several_sources || self.model.rules.removal.len() > 1).then(|| {
            let width = |kind: usize| self.model.templates[kind].sites.len();
            let list = |patterns: &[(crate::reaction::Pattern, f64)]| {
                if patterns.is_empty() {
                    return "-".to_string();
                }
                patterns
                    .iter()
                    .map(|(pat, _)| format!("{}:{}", pat.kind, width(pat.kind)))
                    .collect::<Vec<_>>()
                    .join(",")
            };
            let source = if several_sources {
                list(&self.model.rules.sources)
            } else {
                self.model.rules.sources.first().map_or_else(
                    || "-\t-".to_string(),
                    |(pat, _)| format!("{}\t{}", pat.kind, width(pat.kind)),
                )
            };
            let sinks = list(&self.model.rules.removal);
            format!("{source}\t{sinks}")
        });
        let field = match edited {
            _ if several_sources => "\tsources\tsinks\tbirth_counts",
            _ if many.is_some() => "\tsource_kind\tsource_sites\tsinks",
            Some((source, sink)) if source != sink => {
                "\tsource_kind\tsource_sites\tsink_kind\tsink_sites"
            }
            _ if mixed => "\tedit_kind\tsites",
            _ => "\tsites",
        };
        let variable = format!("{EVENTS}{field}\tallocated\tcreated_ids\tremoved_ids");
        let passages = self.model.compartment.as_ref().map(|c| {
            c.transfers
                .iter()
                .map(|transfer| {
                    let [a, b] = transfer.kinds;
                    let sites = self.model.templates[a].sites.len();
                    let enter = u8::from(c.active(a) && c.density > 0.);
                    let exit = u8::from(c.active(b) && c.density > 0.);
                    let destination = self.model.templates[b].sites.len();
                    if sites == destination {
                        format!("{a}:{b}:{sites}:{enter}:{exit}")
                    } else {
                        format!("{a}:{b}:{sites}:{destination}:{enter}:{exit}")
                    }
                })
                .collect::<Vec<_>>()
                .join(",")
        });
        let mut event_header = if edited.is_some() {
            variable
        } else {
            EVENTS.to_string()
        };
        if passages.is_some() {
            event_header.push_str("\tpassages\ttransfers");
        }
        let mut events = open("events", &event_header).map_err(error)?;
        let mut traffic=open("traffic","step\trounds\tmessages\tbytes\tflags\tcommunication_ns\tstep_ns\tbefore\tafter\tpartition_ns").map_err(error)?;
        let mut profile=profile_exchange.then(||open("exchange","step\talltoall_calls\tallgather_calls\tidle_routes\tpack_ns\tpost_ns\twait_ns\tunpack_ns")).transpose().map_err(error)?;
        let mut output =
            RankOutput::start(self.model, dir, self.rank, rank_output).map_err(error)?;
        let mut transitions = (self.rank == 0 && self.model.transition_write.is_some())
            .then(|| File::create_new(dir.join("transition_matrix_time.dat")))
            .transpose()
            .map_err(error)?;
        if let Some(timer) = &mut startup {
            timer.opened();
        }
        let mut e = AssemblyEvents::default();
        loop {
            let t = self.step;
            if self
                .model
                .transition_write
                .is_some_and(|n| crate::Model::transition_due(t, first, end, n))
            {
                if let Some(report) = self.transition_report(team)? {
                    transitions
                        .as_mut()
                        .unwrap()
                        .write_all(&report)
                        .map_err(error)?;
                }
            }
            let frame = self.model.frame_due(t, first, end);
            let particles = self.centers().count();
            write!(
                events,
                "{t}\t{particles}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                self.local.len(),
                self.bonds().count(),
                e.regions,
                e.associations,
                e.cross,
                e.releases,
                e.migrated,
                e.migrated_linked,
                e.replays
            )
            .map_err(error)?;
            if let Some((source, sink)) = edited {
                use super::super::dynamics::id_list;
                let width = self.model.templates[source].sites.len();
                if let Some(description) = &many {
                    write!(events, "\t{description}").map_err(error)?;
                    if several_sources {
                        let counts = if t == first {
                            vec![0; self.model.rules.sources.len()]
                        } else {
                            self.source_counts.clone()
                        };
                        write!(events, "\t{}", id_list(&counts)).map_err(error)?;
                    }
                } else if source != sink {
                    let other = self.model.templates[sink].sites.len();
                    write!(events, "\t{source}\t{width}\t{sink}\t{other}").map_err(error)?;
                } else if mixed {
                    write!(events, "\t{source}\t{width}").map_err(error)?;
                } else {
                    write!(events, "\t{width}").map_err(error)?;
                }
                let edits = |ids: &[u64]| id_list(if t == first { &[] } else { ids });
                write!(
                    events,
                    "\t{}\t{}\t{}",
                    self.next_id,
                    edits(&self.created_ids),
                    edits(&self.removed_ids)
                )
                .map_err(error)?;
            }
            if let Some(paths) = &passages {
                write!(events, "\t{paths}\t").map_err(error)?;
                if self.transfers.is_empty() {
                    write!(events, "-").map_err(error)?;
                }
                for (index, (id, from, to)) in self.transfers.iter().enumerate() {
                    let sep = if index == 0 { "" } else { "," };
                    write!(events, "{sep}{}:{from}:{to}", id.0).map_err(error)?;
                }
            }
            writeln!(events).map_err(error)?;
            let mut sim = self.simulation(self.seed, &self.local)?;
            sim.sites.switches.clone_from(&self.switches);
            if let Some(writer) = positions.as_mut().filter(|_| frame) {
                poses(writer, &sim).map_err(error)?;
            }
            if self.model.bonded_due(t, t == first, t == end) {
                super::super::groups::write(team, dir, t, self.model.optimized, |frame| {
                    for members in &sim.complexes.groups {
                        let ids = members.iter().map(|&i| sim.particles[i].id.0);
                        frame.group(ids, |out| sim.write_group(out, members))?;
                    }
                    Ok(())
                })?;
            }
            output
                .record_assembly(&sim, self.rank, dir, t == first, t == end, &self.changes)
                .map_err(error)?;
            drop(sim);
            if t == end
                || (t > first && t.is_multiple_of(self.model.restart_write))
                || ((self.model.rng_write || self.model.checkpoint.is_some())
                    && self.model.archive_due(t, first))
            {
                output
                    .flush()
                    .and_then(|_| positions.as_mut().map_or(Ok(()), Write::flush))
                    .and_then(|_| events.flush())
                    .map_err(error)?;
                self.save(team, &dir.join(format!("restart-{t}")))?;
            }
            if t == first {
                if let Some(timer) = &mut startup {
                    timer.ready(team)?;
                }
            }
            if t == end {
                break;
            }
            if profile_exchange {
                team.begin_exchange_profile()?;
            }
            let mut trace = Trace::new(team);
            let started = Instant::now();
            let result = self.step(&mut trace);
            let elapsed = started.elapsed().as_nanos();
            if let Some(file) = &mut profile {
                let cost = trace.team.finish_exchange_profile()?;
                writeln!(
                    file,
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    self.step,
                    cost.alltoall_calls,
                    cost.allgather_calls,
                    cost.idle_routes,
                    cost.pack_ns,
                    cost.post_ns,
                    cost.wait_ns,
                    cost.unpack_ns
                )
                .map_err(error)?;
            }
            e = result?;
            let before = self.centers().count();
            let mut partition = 0;
            if let Some(mode) = rebalance.filter(|m| self.step.is_multiple_of(m.every)) {
                let start = Instant::now();
                self.repartition(trace.team, mode.hierarchical)?;
                partition = start.elapsed().as_nanos();
            }
            writeln!(
                traffic,
                "{}\t{}\t{}\t{}\t{}\t{}\t{elapsed}\t{before}\t{}\t{partition}",
                self.step,
                trace.rounds,
                trace.messages,
                trace.bytes,
                trace.flags,
                trace.nanos,
                self.centers().count()
            )
            .map_err(error)?;
        }
        if let Some(mut file) = profile {
            file.flush().map_err(error)?;
        }
        if let Some(timer) = startup {
            timer.save(dir, first)?;
        }
        traffic.flush().map_err(error)
    }
}
