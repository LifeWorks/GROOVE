//! Serial front end. Keep the MPI command stream and all historical flags
//! on the established solver parser. Subcommands translate at the edge.
mod batch;
mod chart;
pub use crate::fields::csv as csv_field;
pub use chart::csv as csv_fields;
pub(crate) use chart::{escape, tick};
mod doctor;
pub(crate) use doctor::package_revision;
mod experiment;
mod model;
use crate::{analysis, cli, Result};
use std::{
    env, io,
    path::{Path, PathBuf},
    process::Command,
};

const HELP: &str = "GROOVE modeling, simulation and analysis
  groove doctor [--json]              Show the installation and optional tools
  groove model example --out DIR      Create a writable first project
  groove model show [--json] FILE     Inspect .inp and .mol files
  groove model pack FILE --out FILE.json    Save a portable model
  groove model unpack FILE.json --out DIR   Restore into a new directory
  groove model edit FILE --help       Edit an existing model
  groove experiment --help             Plan and compare independent conditions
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
  groove studio [PROJECT]             Open the native desktop when installed
  groove gui [RUN]                    Open the optional Qt workbench
  groove studio --native [PROJECT]    Model, run and analyze without Python
  groove studio --native --trajectory RUN   Inspect recorded 3D frames
  groove studio --qt [RUN]            Select the optional Qt workbench
  groove movie RUN --out RESULT.gif   Render a trajectory with the Python extra
  groove convert simularium RUN --out RESULT.simularium
  groove convert COMMAND ...          Convert trajectories or merge rank files

Use groove model --help or groove analyze --help for options.
The original simulation flags are still available.
";

/// Return the same three-file project in all installations, including CLI-only builds.
/// Keep this asset byte-for-byte aligned with the published replay example.
pub fn example_project() -> Result<crate::ModelProject> {
    crate::ModelProject::from_json(include_str!("workflow/example.json"))
}

fn program(name: &str) -> Option<PathBuf> {
    let nearby = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join(name)));
    let path = env::var_os("PATH").unwrap_or_default();
    nearby
        .into_iter()
        .chain(env::split_paths(&path).map(|d| d.join(name)))
        .flat_map(|p| {
            #[cfg(windows)]
            {
                [p.with_extension("exe"), p]
            }
            #[cfg(not(windows))]
            {
                [p]
            }
        })
        .find(|p| p.is_file())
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

fn desktop(mut args: Vec<String>) -> Result<()> {
    const INTERFACES: [&str; 3] = ["--native", "--tk", "--qt"];
    let studio = args[0] == "studio";
    let flags = &args[1..];
    if flags
        .iter()
        .filter(|s| INTERFACES.contains(&s.as_str()))
        .count()
        > 1
    {
        return Err("Choose one Studio interface per invocation.".into());
    }
    let native = flags.first().is_some_and(|s| s == "--native");
    let qt = flags.first().is_some_and(|s| s == "--qt");
    if !native
        && !qt
        && flags
            .iter()
            .any(|s| matches!(s.as_str(), "--qt" | "--native"))
    {
        return Err("Place --native or --qt immediately after studio or gui.".into());
    }
    let options = if native || qt { &flags[1..] } else { flags };
    if !native && matches!(options,[flag] if flag=="-h" || flag=="--help") {
        println!(
            "groove studio [PROJECT|MODEL.inp|MODEL.groove.json] [--out NEW_FOLDER]
groove studio --native [PROJECT|MODEL.inp]
groove studio --geometry FILE.inp   Open the model's template geometry
groove studio --trajectory PATH [--model FILE.inp] [--pdb | --xyz] [--segment] [--out NEW_FOLDER]
groove studio --qt [RUN|MODEL.inp] [--seed N] [--coordinates FILE]
groove gui [RUN|MODEL.inp] [--seed N] [--coordinates FILE]
groove gui --tk --out NEW_DIR
A display is required. groove studio prefers the installed native desktop.
The groove gui default uses the optional Python Qt workbench.
Older --seed and --coordinates invocations and Qt-only installations keep the Python route.
Use --native to require the Rust desktop. Use --qt to select Qt explicitly."
        );
        return Ok(());
    }
    let python_options = options.iter().any(|s| {
        matches!(s.as_str(), "--seed" | "--coordinates" | "--tk")
            || s.starts_with("--seed=")
            || s.starts_with("--coordinates=")
    });
    if native || (studio && !qt && !python_options) {
        if let Some(viewer) = program("groove-studio") {
            let status = Command::new(viewer)
                .args(options)
                .status()
                .map_err(|e| format!("Cannot open the native desktop. {e}"))?;
            return if status.success() {
                Ok(())
            } else {
                Err(format!("groove-studio returned {status}"))
            };
        }
        if native
            || options.iter().any(|s| {
                s.starts_with('-')
                    || Path::new(s)
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
            })
        {
            return Err("Install the optional groove-studio desktop beside groove or on PATH. Use groove inspect for a headless system.".into());
        }
        eprintln!("groove-studio was not found. Trying the optional Qt workbench. Install the native desktop for Python-free use.");
    }
    if qt {
        args.remove(1);
    }
    args[0] = "gui".into();
    optional(&args)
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
        "studio" | "gui" => return desktop(args),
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
        "doctor" => return doctor::run(tail),
        "study" => return study(tail),
        "experiment" => return experiment::run(tail),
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
