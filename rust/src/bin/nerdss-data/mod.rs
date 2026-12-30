//! Streaming readers for the simulator's analysis tables.
mod coordinates;
pub mod motion;
mod saved;
pub use saved::{saved_atoms, CenterFrame, SavedAtom, SavedXyz};
mod discovery;
mod domains;
pub use discovery::{discover, discover_until, Run};
pub use join::{join_segments, SegmentKind};
pub use tables::{
    copy_numbers, copy_numbers_until, ensemble, observables_until, sum_columns, Composition,
    CountTable, Estimate, Histogram,
};
pub use transitions::{
    difference, free_energy, statistics, transition_history, transition_snapshot, Matrix,
    SizeStatistic, Snapshot,
};
mod join;
mod restart;
mod tables;
mod transitions;
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{BufRead, BufReader, Write},
    path::PathBuf,
};

pub const HELP: &str = "nerdss-data discover [--depth N] [--json] ROOT
nerdss-data ensemble [--column NAME]... [--json] FILE FILE...
nerdss-data counts [--column NAME]... FILE...
nerdss-data observables [--column NAME]... FILE...
nerdss-data histogram [--composition [LABEL:]TYPE=N[,TYPE=N...]]... FILE...
nerdss-data clusters --type TYPE FILE...
nerdss-data sizes [--include TYPE]... [--exclude TYPE]... [--count TYPE]... FILE...
nerdss-data transitions [--type TYPE] [--window START END] [--matrix | [--temperature KT] [--no-symmetry]] FILE
nerdss-data lifetimes [--type TYPE] [--size N] FILE
nerdss-data domains --ranks N DIR
nerdss-data changes --ranks N DIR
nerdss-data dimer-events --ranks N DIR
nerdss-data mpi-wire [--topology|--merge] CAPTURE.bin [MORE...]
nerdss-data restart-edit [--remove-free [TYPE:]STATE] --out DIR SERIAL_FILE
nerdss-data xyz TRAJECTORY
nerdss-data legacy-xyz --model INPUT --counts TABLE [--restart-step ITER [--restart-time SECONDS]] TRAJECTORY
nerdss-data xyz-pdb --model INPUT --step ITER TRAJECTORY
nerdss-data centers --ranks N [--id ID] PDB_DIR
nerdss-data merge-cif --ranks N --step ITER PDB_DIR
nerdss-data join counts|observables|histogram|xyz FIRST NEXT [MORE...]
Use -V or --version to print the version. Use COMMAND --help for the command syntax.
Label each composition when selecting several in the same table.
Use ensemble for independent count tables on one time grid. Use join for consecutive segments with a shared endpoint.
Use transitions and lifetimes on one cumulative file. Select --type for multiple types.
Counts, observables, histograms, clusters and sizes combine simultaneous rank observations.
restart-edit writes new files under DIR and prints the complex fragment line count.
Other results go to stdout.";

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Input {
    path: PathBuf,
    lines: std::io::Lines<BufReader<File>>,
    number: usize,
}

impl Input {
    fn next(&mut self) -> Result<Option<String>> {
        let Some(row) = self.lines.next() else {
            return Ok(None);
        };
        self.number += 1;
        Ok(Some(row.map_err(|e| self.error(&e.to_string()))?))
    }
    fn error(&self, message: &str) -> String {
        format!("{}:{}: {message}", self.path.display(), self.number)
    }
}
fn inputs(paths: &[String]) -> Result<Vec<Input>> {
    if paths.is_empty() {
        return Err("missing input files".into());
    }
    let mut seen = HashSet::new();
    paths
        .iter()
        .map(|path| {
            let resolved = fs::canonicalize(path).map_err(|e| format!("{path}: {e}"))?;
            if !seen.insert(resolved) {
                return Err(format!("repeated input: {path}").into());
            }
            let file = File::open(path).map_err(|e| format!("{path}: {e}"))?;
            Ok(Input {
                path: path.into(),
                lines: BufReader::new(file).lines(),
                number: 0,
            })
        })
        .collect()
}
/// Run an analysis command, excluding the program name. Results are streamed
/// to the supplied sink so scripts, the workflow CLI and bindings share it.
pub fn write(args: &[String], out: &mut impl Write) -> Result<()> {
    let (mode, args) = args.split_first().ok_or(HELP)?;
    match mode.as_str() {
        "-h" | "--help" => writeln!(out, "{HELP}")?,
        "-V" | "--version" => writeln!(out, "nerdss-data {}", env!("CARGO_PKG_VERSION"))?,
        _ if matches!(args, [arg] if arg == "--help" || arg == "-h") => {
            let prefix = format!("nerdss-data {mode} ");
            let syntax = HELP
                .lines()
                .find(|line| line.starts_with(&prefix))
                .ok_or(HELP)?;
            writeln!(out, "{syntax}")?;
        }
        "discover" => discovery::run(args, out)?,
        "ensemble" => tables::run_ensemble(args, out)?,
        "counts" | "observables" | "histogram" | "clusters" | "sizes" => {
            tables::run(mode, args, out)?
        }
        "transitions" | "lifetimes" => transitions::run(mode, args, out)?,
        "domains" | "changes" | "dimer-events" => domains::run(mode, args, out)?,
        "mpi-wire" => mpi_wire(args, out)?,
        "restart-edit" => restart::run(args, out)?,
        "join" => join::run(args, out)?,
        "xyz" | "legacy-xyz" | "xyz-pdb" | "centers" | "merge-cif" => {
            coordinates::run(mode, args, out)?
        }
        _ => return Err(HELP.into()),
    }
    out.flush()?;
    Ok(())
}

fn mpi_wire(args: &[String], out: &mut impl Write) -> Result<()> {
    use crate::legacy_wire::{Member, Message, Neighborhood, Partner};
    let mode = args.first().map(String::as_str);
    let merge = mode == Some("--merge");
    let topology = mode == Some("--topology");
    let paths = &args[usize::from(topology || merge)..];
    let mut resident = Neighborhood::default();
    if paths.is_empty() {
        return Err("missing C++ neighbor message".into());
    }
    write!(out, "bytes\tmolecules\tsites\tcomplexes\tmembers")?;
    if merge {
        write!(
            out,
            "\tresident_molecules\tresident_complexes\tresident_bonds"
        )?;
    } else if topology {
        write!(
            out,
            "\tbonds\texternal_members\texternal_sites\tlipid_sites"
        )?;
    }
    writeln!(out, "\tfile")?;
    for path in paths {
        let data = fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        let message = Message::decode(&data).map_err(|e| format!("{path}: {e}"))?;
        if message.encode()? != data {
            return Err(format!("wire encoding differs: {path}").into());
        }
        let sites: usize = message.molecules.iter().map(|m| m.sites.len()).sum();
        let members: usize = message.complexes.iter().map(|g| g.members.len()).sum();
        let mut row = format!(
            "{}\t{}\t{sites}\t{}\t{members}",
            data.len(),
            message.molecules.len(),
            message.complexes.len()
        );
        if merge {
            resident
                .apply(&message)
                .map_err(|e| format!("{path}: {e}"))?;
            let endpoints = resident
                .topology()
                .partners
                .iter()
                .flatten()
                .filter(|partner| matches!(partner, Partner::Explicit { .. }))
                .count();
            row.push_str(&format!(
                "\t{}\t{}\t{}",
                resident.molecules().len(),
                resident.complexes().len(),
                endpoints / 2
            ));
        } else if topology {
            let graph = message.topology().map_err(|e| format!("{path}: {e}"))?;
            let absent = graph
                .members
                .iter()
                .flatten()
                .filter(|m| matches!(m, Member::External(_)))
                .count();
            let (mut local, mut external, mut lipid) = (0usize, 0usize, 0usize);
            for partner in graph.partners.iter().flatten() {
                match partner {
                    Partner::Free => (),
                    Partner::ImplicitLipid => lipid += 1,
                    Partner::Explicit {
                        molecule: Member::External(_),
                        ..
                    } => external += 1,
                    Partner::Explicit {
                        molecule: Member::Present(_),
                        ..
                    } => local += 1,
                }
            }
            // Each reciprocal bond has two transmitted endpoints.
            row.push_str(&format!("\t{}\t{absent}\t{external}\t{lipid}", local / 2));
        }
        writeln!(out, "{row}\t{path}")?;
    }
    Ok(())
}
