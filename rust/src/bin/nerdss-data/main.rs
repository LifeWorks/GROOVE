//! Streaming readers for the simulator's analysis tables.
mod coordinates;
mod join;
mod tables;
use std::{
    collections::HashSet,
    env,
    fs::{self, File},
    io::{self, BufRead, BufReader, Write},
    path::PathBuf,
    process::ExitCode,
};

const HELP: &str = "nerdss-data counts [--column NAME]... FILE...
nerdss-data histogram [--composition [LABEL:]TYPE=N[,TYPE=N...]]... FILE...
nerdss-data clusters --type TYPE FILE...
nerdss-data xyz TRAJECTORY
nerdss-data xyz-pdb --model INPUT --step ITER TRAJECTORY
nerdss-data centers --ranks N [--id ID] PDB_DIR
nerdss-data merge-cif --ranks N --step ITER PDB_DIR
nerdss-data join counts|histogram|xyz FIRST NEXT [MORE...]
Label each composition when selecting several in the same table.
Use join for consecutive segments with a shared endpoint.
Other table commands combine simultaneous observations from different ranks.
Results go to stdout.";

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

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
fn run() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let (mode, args) = args.split_first().ok_or(HELP)?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    match mode.as_str() {
        "-h" | "--help" => writeln!(out, "{HELP}")?,
        "counts" | "histogram" | "clusters" => tables::run(mode, args, &mut out)?,
        "join" => join::run(args, &mut out)?,
        "xyz" | "xyz-pdb" | "centers" | "merge-cif" => coordinates::run(mode, args, &mut out)?,
        _ => return Err(HELP.into()),
    }
    out.flush()?;
    Ok(())
}
fn main() -> ExitCode {
    if let Err(e) = run() {
        eprintln!("nerdss-data: {e}");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
