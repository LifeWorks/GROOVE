//! Partitioned output from committed local groups. Ghosts never contribute.
use super::{BondChange, Dynamics, Model};
use crate::output::decimal;
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, BufWriter, Write},
    path::Path,
};

type Writer = BufWriter<File>;

pub(in crate::distributed::space) struct RankOutput<'a> {
    tables: Option<(Writer, Writer)>,
    labels: BTreeMap<&'a str, i128>,
    observations: Option<Writer>,
    changes: Option<(Writer, Vec<BondChange>)>,
}

impl<'a> RankOutput<'a> {
    pub(in crate::distributed::space) fn start(
        model: &'a Model,
        dir: &Path,
        rank: usize,
        enabled: bool,
    ) -> io::Result<Self> {
        let labels: BTreeMap<_, _> = model
            .rules
            .pair
            .iter()
            .flat_map(|r| &r.entries)
            .filter_map(|r| Some((r.observable.as_deref()?, 0)))
            .chain(
                model
                    .assembly
                    .iter()
                    .flat_map(|r| &r.products)
                    .filter_map(|p| Some((p.observable.as_deref()?, 0))),
            )
            .chain(
                model
                    .rules
                    .state_observations()
                    .chain(model.rules.population_observations())
                    .map(|(_, name, _, _)| (name, 0)),
            )
            .collect();
        if enabled || !labels.is_empty() || model.bond_log {
            fs::create_dir_all(dir.join("DATA"))?;
        }
        if model.bonded_write.is_some() {
            fs::create_dir_all(dir.join("COMPLEXES"))?;
        }
        let open = |name: &str| {
            File::create_new(dir.join(format!("DATA/{name}_time_{rank}.dat"))).map(BufWriter::new)
        };
        let tables = if enabled {
            fs::create_dir_all(dir.join("PDB"))?;
            let mut counts = open("copy_numbers")?;
            model.header(&mut counts)?;
            Some((counts, open("histogram_complexes")?))
        } else {
            None
        };
        let observations = if labels.is_empty() {
            None
        } else {
            let mut out = open("observables")?;
            write!(out, "Time (s)")?;
            for name in labels.keys() {
                write!(out, ",{name}")?;
            }
            writeln!(out)?;
            Some(out)
        };
        let changes = if model.bond_log {
            Some((open("assoc_dissoc")?, vec![]))
        } else {
            None
        };
        Ok(Self {
            tables,
            labels,
            observations,
            changes,
        })
    }

    pub(super) fn pending(&mut self) -> Option<&mut Vec<BondChange>> {
        self.changes.as_mut().map(|(_, log)| log)
    }

    pub(super) fn record(
        &mut self,
        run: &Dynamics<'a>,
        dir: &Path,
        first: bool,
        last: bool,
    ) -> io::Result<()> {
        let t = run.step;
        let domain = &run.domain;
        let rank = domain.rank;
        let m = run.model;
        if let Some((out, changes)) = &mut self.changes {
            for change in changes.drain(..) {
                change.write(out, m, t)?;
            }
        }
        if m.bonded_due(t, first, last) {
            run.write_groups(&dir.join(format!("COMPLEXES/{rank}_{t}.json")))?;
        }
        if self.tables.is_some()
            && (first || m.pdb_write.is_some_and(|p| last || t.is_multiple_of(p)))
        {
            let mut points: Vec<_> = domain.owned().flat_map(|g| g.members()).collect();
            points.sort_unstable_by_key(|p| p.id);
            let mut out =
                BufWriter::new(File::create_new(dir.join(format!("PDB/{rank}_{t}.cif")))?);
            m.rank_cif(
                &mut out,
                rank,
                t,
                points.into_iter().map(|p| {
                    (
                        p.id,
                        p.kind,
                        p.position,
                        std::slice::from_ref(&m.templates[p.kind].sites[0].offset),
                    )
                }),
            )?;
            out.flush()?;
        }
        if (self.tables.is_none() && self.observations.is_none())
            || !(first || last || t.is_multiple_of(m.time_write))
        {
            return Ok(());
        }
        let time = decimal(run.time_seconds());
        let mut free = m
            .templates
            .iter()
            .map(|t| vec![0usize; t.sites[0].states.len().max(1)])
            .collect::<Vec<_>>();
        let mut products = vec![0usize; run.rules.map_or(0, |r| r.0.entries.len())];
        let mut state_histogram = crate::output::Histogram::default();
        for g in domain.owned() {
            if self.tables.is_some() && m.histogram_mol_states {
                // Point components have one interface per member, including
                // bound particles whose state is absent from the free counts.
                let states = [
                    g.state(0),
                    if g.members().len() == 2 {
                        g.state(1)
                    } else {
                        0
                    },
                ];
                state_histogram.add(
                    m,
                    g.members()
                        .iter()
                        .zip(&states)
                        .map(|(p, s)| (p.kind, std::slice::from_ref(s))),
                    0,
                );
            }
            match g.members() {
                [p] => free[p.kind][g.state(0)] += 1,
                [_, _] => {
                    let rule = run
                        .rules
                        .and_then(|r| r.dimer(g))
                        .ok_or_else(|| io::Error::other("missing point product"))?;
                    products[rule.index] += 1;
                }
                _ => return Err(io::Error::other("unexpected distributed component")),
            }
        }
        for (key, n) in &mut self.labels {
            *n = run.switches.get(*key).copied().unwrap_or(0).into();
        }
        let mut dimers = BTreeMap::new();
        if let Some(rules) = run.rules {
            for (rule, &n) in rules.0.entries.iter().zip(&products) {
                if n == 0 {
                    continue;
                }
                if let Some(label) = &rule.observable {
                    *self.labels.get_mut(label.as_str()).expect("compiled label") += n as i128;
                }
                if self.tables.is_some() && !m.histogram_mol_states {
                    let mut composition = BTreeMap::new();
                    for p in rule.reactants {
                        *composition.entry(p.kind).or_insert(0usize) += 1;
                    }
                    *dimers.entry(composition).or_insert(0usize) += n;
                }
            }
        }
        if let Some(out) = self
            .observations
            .as_mut()
            .filter(|_| t != 0 || self.labels.len() == 1)
        {
            write!(out, "{time}")?;
            // A mixed contact label starts its output at zero even if
            // the first declaration initializes a live switch count.
            // Independent sources and sinks report the initial live count.
            let initial = t == 0
                && run.rules.is_some_and(|r| r.0.contact_switches())
                && !m.initial_switches().is_empty();
            for &n in self.labels.values() {
                let value = if initial { 0 } else { n };
                write!(out, ",{value}")?;
            }
            writeln!(out)?;
        }
        if let Some((counts, hist)) = &mut self.tables {
            write!(counts, "{time}")?;
            for n in free.iter().flatten() {
                write!(counts, ",{n}")?;
            }
            if let Some(rules) = run.rules {
                for (rule, n) in rules.0.entries.iter().zip(&products) {
                    if rule.state_product.is_none() {
                        write!(counts, ",{n}")?;
                    }
                }
            }
            writeln!(counts)?;
            writeln!(hist, "Time (s): {time}")?;
            if m.histogram_mol_states {
                return state_histogram.write(m, hist);
            }
            for (kind, states) in free.iter().enumerate() {
                let n = states.iter().sum::<usize>();
                if n != 0 {
                    writeln!(hist, "{n}\t{}: 1. ", m.templates[kind].name)?;
                }
            }
            for (composition, n) in dimers {
                write!(hist, "{n}\t")?;
                for (kind, value) in composition {
                    write!(hist, "{}: {value}. ", m.templates[kind].name)?;
                }
                writeln!(hist)?;
            }
        }
        Ok(())
    }

    pub(in crate::distributed::space) fn record_assembly(
        &mut self,
        sim: &crate::Simulation<'_>,
        rank: usize,
        dir: &Path,
        first: bool,
        last: bool,
        changes: &[BondChange],
    ) -> io::Result<()> {
        let (model, t) = (sim.model, sim.iteration);
        if let Some((out, _)) = &mut self.changes {
            for change in changes {
                change.write(out, model, t)?;
            }
        }
        if model.bonded_due(t, first, last) {
            let file = File::create_new(dir.join(format!("COMPLEXES/{rank}_{t}.json")))?;
            let mut out = BufWriter::new(file);
            sim.write_bonded_json(&mut out)?;
            out.flush()?;
        }
        if self.tables.is_some()
            && (first
                || model
                    .pdb_write
                    .is_some_and(|period| last || t.is_multiple_of(period)))
        {
            let file = File::create_new(dir.join(format!("PDB/{rank}_{t}.cif")))?;
            let mut out = BufWriter::new(file);
            model.rank_cif(
                &mut out,
                rank,
                t,
                sim.particles
                    .iter()
                    .map(|p| (p.id.0, p.kind, p.center, p.offsets.as_slice())),
            )?;
            out.flush()?;
        }
        if first || last || t.is_multiple_of(model.time_write) {
            if let Some((counts, hist)) = &mut self.tables {
                sim.local_counts(counts, hist)?;
            }
            if let Some(out) = self
                .observations
                .as_mut()
                .filter(|_| t != 0 || self.labels.len() == 1)
            {
                for (name, n) in &mut self.labels {
                    *n = sim.sites.switches.get(*name).copied().unwrap_or(0).into();
                }
                if let Some((name, n)) = sim.plane_state_observation() {
                    *self.labels.get_mut(name).expect("compiled plane product") += i128::from(n);
                }
                let rule = model.assembly.as_ref().unwrap();
                for &(a, b) in &sim.complexes.dynamic_bonds {
                    if let Some(label) = rule
                        .lookup(sim, [a, b])
                        .and_then(|p| p.observable.as_deref())
                    {
                        *self.labels.get_mut(label).expect("compiled rigid product") += 1;
                    }
                }
                write!(out, "{}", decimal(sim.time_seconds()))?;
                for &n in self.labels.values() {
                    let value = if t == 0 && !sim.sites.switches.is_empty() {
                        0
                    } else {
                        n
                    };
                    write!(out, ",{value}")?;
                }
                writeln!(out)?;
            }
        }
        Ok(())
    }

    pub(in crate::distributed::space) fn flush(&mut self) -> io::Result<()> {
        if let Some((counts, hist)) = &mut self.tables {
            counts.flush()?;
            hist.flush()?;
        }
        if let Some(out) = &mut self.observations {
            out.flush()?;
        }
        if let Some((out, _)) = &mut self.changes {
            out.flush()?;
        }
        Ok(())
    }
}

impl Dynamics<'_> {
    fn write_groups(&self, path: &Path) -> io::Result<()> {
        let mut out = BufWriter::new(File::create_new(path)?);
        write!(out, "[")?;
        let mut first_group = true;
        for group in self.domain.owned() {
            let &[a, b] = group.members() else { continue };
            if !first_group {
                write!(out, ",")?;
            }
            first_group = false;
            let points = [a, b];
            let templates = &self.model.templates;
            let names = points.map(|p| templates[p.kind].name.as_str());
            let coords =
                points.map(|p| std::array::from_fn(|k| p.position[k] + 0.5 * self.model.size[k]));
            let rules = self
                .rules
                .ok_or_else(|| io::Error::other("dimer without point rules"))?;
            let rule = rules
                .dimer(group)
                .ok_or_else(|| io::Error::other("missing point bond"))?;
            let entry = &rules.0.entries[rule.index];
            let label = &entry.product;
            let types = BTreeMap::from([(
                label.clone(),
                (entry.kernel.radius(), crate::AssociationAngles::default()),
            )]);
            let [first, second] = rule.order;
            let site = |i: usize| templates[points[i].kind].sites[0].name.as_str();
            let edges = vec![(first, second, site(first), site(second), label.clone())];
            // An axial lever arm is fixed in the template frame.
            let rotations = [[1., 0., 0., 0.]; 2];
            crate::bonded::write_component(&mut out, types, edges, &coords, &names, &rotations)?;
        }
        writeln!(out, "]")?;
        out.flush()
    }
}
