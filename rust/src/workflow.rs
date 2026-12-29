//! Serial front end. Keep the MPI command stream and all historical flags
//! on the established solver parser. Subcommands translate at the edge.
mod batch;
mod chart;
mod model;
use crate::{analysis, cli, Result};
use std::{
    env, io,
    path::{Path, PathBuf},
    process::Command,
};

const HELP: &str = "GROOVE modeling, simulation and analysis
  groove doctor                       Show the installation and optional tools
  groove model show [--json] FILE     Inspect .inp and .mol files
  groove model edit FILE --help       Edit an existing model
  groove batch start FILE --out ROOT  Run independent local replicas
  groove batch status ROOT            Inspect previous attempts
  groove study --help                 Manage packaged studies with groove-study
  groove check FILE                   Validate a deck without starting a run
  groove run FILE -s 123 --out DIR    Start a simulation
  groove restart FILE -r SNAPSHOT --out DIR
  groove inspect [--json] ROOT        Discover runs containing DATA
  groove analyze COMMAND ...          Calculate statistics and combine outputs
  groove export COMMAND ...           Write analysis results to standard output
  groove plot FILE --y NAME --out FIGURE.svg
  groove migrate inspect PROJECT       Review scripts and notebooks without running them
  groove gui [RUN]                    Open GROOVE Studio (alias: groove studio)
  groove studio --native PROJECT      Explore saved results without Python
  groove movie RUN --out RESULT.gif   Render a trajectory with the Python extra
  groove convert simularium RUN --out RESULT.simularium
  groove convert COMMAND ...          Convert trajectories or merge rank files

Use groove model --help or groove analyze --help for options.
The original simulation flags are still available.
";

fn program(name: &str) -> Option<PathBuf> {
    let nearby = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join(name)));
    let path = env::var_os("PATH").unwrap_or_default();
    nearby
        .into_iter()
        .chain(env::split_paths(&path).map(|d| d.join(name)))
        .find(|p| p.is_file())
}

fn doctor(args: &[String]) -> Result<()> {
    if matches!(args,[s] if s=="-h"||s=="--help") {
        println!(
            "groove doctor\nList available tools. Use groove study doctor for package checks."
        );
        return Ok(());
    }
    if !args.is_empty() {
        return Err("usage: groove doctor".into());
    }
    let here = env::current_exe().map_err(|e| e.to_string())?;
    println!(
        "groove {} ({}-{}) {}",
        env!("CARGO_PKG_VERSION"),
        env::consts::ARCH,
        env::consts::OS,
        here.display()
    );
    println!("Built in: serial simulation, batch, model, analysis, SVG");
    for name in [
        "nerdss-data",
        "groove-study",
        "groove-rayon",
        "groove-mpi",
        "groove-hybrid",
        "mpiexec",
        "python3",
    ] {
        let found = program(name)
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "not found".into());
        println!("Optional {name}: {found}");
    }
    Ok(())
}

fn study(args: &[String]) -> Result<()> {
    let Some(driver) = program("groove-study") else {
        return Err("groove-study was not found. Install the optional study driver in bin or on PATH, or use groove batch --help".into());
    };
    let status = Command::new(&driver)
        .args(args)
        .status()
        .map_err(|e| format!("{}: {e}", driver.display()))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("groove-study returned {status}"))
    }
}

fn optional(args: &[String]) -> Result<()> {
    let python = env::var_os("GROOVE_PYTHON").unwrap_or_else(|| "python3".into());
    let mut command = Command::new(&python);
    if args.first().is_some_and(|arg| arg == "gui") {
        command.env(
            "GROOVE_DESKTOP_ENGINE",
            env::current_exe().map_err(|e| e.to_string())?,
        );
    }
    let migration = args.first().is_some_and(|arg| arg == "migrate");
    if migration {
        // Do not load Python files from the project being inspected.
        command.arg("-IB");
    }
    let status = command.args(["-m", "groove"]).args(args).status()
        .map_err(|e| format!("cannot start {python:?}: {e}. Set GROOVE_PYTHON to your virtual environment's Python executable."))?;
    if status.success() {
        Ok(())
    } else if migration && status.code() == Some(1) && args.get(1).is_some_and(|s| s == "check") {
        Err("Migration check needs attention. Review the report or interpreter error.".into())
    } else {
        Err(format!("{python:?} returned {status}. Check the arguments above and install the matching GROOVE wheel and optional dependencies in that environment."))
    }
}

pub fn run(mut args: Vec<String>) -> Result<()> {
    let Some(mode) = args.first().cloned() else {
        return cli::run(args.into_iter(), None);
    };
    let tail = &args[1..];
    match mode.as_str() {
        "-h" | "--help" | "help" if tail.is_empty() => {
            // Preserve the historical command synopsis before the new workflows.
            let solver = cli::HELP.replace("{program}", "groove");
            let (usage, flags) = solver.split_once("\n\n").unwrap_or((&solver, ""));
            println!("{usage}\n\n{HELP}\n{flags}");
            return Ok(());
        }
        "migrate" => {
            if tail.is_empty() || matches!(tail, [flag] if flag=="-h" || flag=="--help") {
                println!("groove migrate [inspect|report|check] PATH [--json]\ngroove migrate convert PATH --out NEW_PATH [--profile NAME] [--json]\nReads scripts, notebooks and project dependencies without running them.\nInstall the GROOVE base wheel and set GROOVE_PYTHON to its interpreter.");
                return Ok(());
            }
            return optional(&args);
        }
        "studio" | "gui" => {
            if tail.first().is_some_and(|s| s == "--native") {
                let Some(viewer) = program("groove-studio") else {
                    return Err("Install the optional groove-studio explorer beside groove or on PATH. Use groove inspect for a headless system.".into());
                };
                let status = Command::new(viewer)
                    .args(&tail[1..])
                    .status()
                    .map_err(|e| format!("Cannot open the native explorer. {e}"))?;
                return if status.success() {
                    Ok(())
                } else {
                    Err(format!("groove-studio returned {status}"))
                };
            }
            if matches!(tail, [flag] if flag=="-h" || flag=="--help") {
                println!("groove gui [RUN|MODEL.inp] [--seed N] [--coordinates FILE]\ngroove gui --tk --out NEW_DIR\ngroove studio --native [PROJECT] [--out NEW_FOLDER]\nRequires a display. Choose the optional Python desktop components or the native results explorer.");
                return Ok(());
            }
            args[0] = "gui".into();
            return optional(&args);
        }
        "movie" => {
            if tail.is_empty() || matches!(tail, [flag] if flag=="-h" || flag=="--help") {
                println!("groove movie RUN --out FILE.gif|FILE.mp4 [--model FILE] [--source auto|pdb|xyz]\n    [--fps FPS] [--size WIDTH HEIGHT] [--stride N] [--frames-dir DIR]\n    [--view AZ EL] [--legend] [--no-box] [--no-time]\nRequires the Python wheel with the movie extra. MP4 also requires ffmpeg.");
                return Ok(());
            }
            return optional(&args);
        }
        "convert" if tail.first().is_some_and(|s| s == "simularium") => {
            if tail.len() == 1 || matches!(tail, [_,flag] if flag=="-h" || flag=="--help") {
                println!("groove convert simularium RUN --out FILE.simularium [--model FILE] [--json]\nRequires the Python wheel with the simularium extra.");
                return Ok(());
            }
            return optional(&args);
        }
        "plot" => return chart::run(tail),
        "doctor" => return doctor(tail),
        "study" => return study(tail),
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
            if matches!(args.as_slice(),[flag]|[_,flag] if flag=="-h"||flag=="--help") {
                let mut buf = Vec::new();
                analysis::write(&args, &mut buf)
                    .map_err(|_| format!("unknown {mode} command, try groove {mode} --help"))?;
                let text = String::from_utf8(buf).map_err(|e| e.to_string())?;
                if mode == "inspect" {
                    println!(
                        "{}groove inspect [--json] FILE.inp|FILE.mol",
                        text.replace("nerdss-data discover ", "groove inspect ")
                    );
                } else {
                    if mode == "convert" && args.len() == 1 {
                        println!("groove convert simularium RUN --out FILE.simularium [--model FILE] [--json]");
                    }
                    print!(
                        "{}",
                        text.replace("nerdss-data ", &format!("groove {mode} "))
                    );
                }
                return Ok(());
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
