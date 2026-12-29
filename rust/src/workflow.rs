//! Serial front end. Keep the MPI command stream and all historical flags
//! on the established solver parser. Subcommands translate at the edge.
mod batch;
mod model;
use crate::{analysis, cli, Result};
use std::{io, path::Path};

const HELP: &str = "GROOVE modeling, simulation and analysis
  groove model show [--json] FILE     Inspect .inp and .mol files
  groove model edit FILE --help       Edit an existing model
  groove batch start FILE --out ROOT  Run independent local replicas
  groove batch status ROOT            Inspect previous attempts
  groove check FILE                   Validate a deck without starting a run
  groove run FILE -s 123 --out DIR    Start a simulation
  groove restart FILE -r SNAPSHOT --out DIR
  groove inspect [--json] ROOT        Discover runs containing DATA
  groove analyze COMMAND ...          Calculate statistics and combine outputs
  groove export COMMAND ...           Write analysis results to standard output
  groove convert COMMAND ...          Convert trajectories or merge rank files

Use groove model --help or groove analyze --help for options.
The original simulation flags are still available.
";

pub fn run(mut args: Vec<String>) -> Result<()> {
    let Some(mode) = args.first().cloned() else {
        return cli::run(args.into_iter(), None);
    };
    let tail = &args[1..];
    match mode.as_str() {
        "-h" | "--help" if tail.is_empty() => println!("{HELP}"),
        "help" if tail.is_empty() => {
            println!("{HELP}");
            args[0] = "--help".into();
        }
        "batch" => return batch::run(tail),
        "model" => return model::run(tail),
        "inspect"
            if tail.last().is_some_and(|arg| {
                Path::new(arg)
                    .extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|s| s.eq_ignore_ascii_case("inp") || s.eq_ignore_ascii_case("mol"))
            }) =>
        {
            args[0] = "show".into();
            return model::run(&args);
        }
        "analyze" | "export" | "inspect" | "convert" => {
            if mode == "inspect" {
                args[0] = "discover".into();
            } else {
                args.remove(0);
            }
            if args.is_empty() {
                args.push("--help".into());
            }
            let mut output = io::BufWriter::new(io::stdout().lock());
            return analysis::write(&args, &mut output).map_err(|e| e.to_string());
        }
        "check" | "run" | "restart" => {
            if matches!(tail,[arg] if arg=="--help"||arg=="-h") {
                println!("{}",match mode.as_str(){
                    "check"=>"groove check FILE [--nerdss-1.4] [--template-dir DIR]",
                    "restart"=>"groove restart FILE -r SNAPSHOT [--until ITER] --out DIR\nUse groove -r CPP_FILE for a historical archive.",
                    _=>"groove run FILE [-s SEED] [-c COORDINATES] [--until ITER] --out DIR",
                });
                return Ok(());
            }
            if tail.is_empty() {
                return Err(format!("missing input, try groove {mode} --help"));
            }
            if mode == "restart"
                && !tail
                    .iter()
                    .any(|s| matches!(s.as_str(), "-r" | "--restart"))
            {
                return Err("restart requires -r SNAPSHOT".into());
            }
            if tail[0].starts_with('-') {
                args.remove(0);
            } else {
                args[0] = "-f".into();
            }
            if mode == "check" {
                args.push("--check".into());
            }
        }
        _ if !mode.starts_with('-') => {
            return Err(format!("unknown command {mode}, see groove --help"))
        }
        _ => (),
    }
    cli::run(args.into_iter(), None)
}
