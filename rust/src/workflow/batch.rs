use crate::{
    batch::{self, Batch, Resume, Seeds},
    Result,
};
use std::{
    env,
    path::{Path, PathBuf},
};

const HELP: &str = "groove batch start FILE --out ROOT [--indices 1,2] [--jobs N]
                   [--seed FIRST | --seeds 12,19] [-c FILE] [--until ITER] [--nerdss-1.4]
groove batch resume ROOT --name NAME [--from NAME] [--indices 1,2] [--until ITER]
                    [--jobs N] [--legacy-restart]
groove batch status ROOT

Default index and seed are 1. Otherwise the index is the default seed.
--seed sets a consecutive series, --seeds supplies one seed per index.
--jobs controls concurrent local processes. --executable selects a binary.
The optional --legacy-restart reads a historical DATA/restart.dat.
All three commands print a JSON array of run records. A failed start or resume
also returns a nonzero exit status. No command submits a scheduler job.";

fn list(text: &str) -> Result<Vec<u32>> {
    text.split(',')
        .map(|item| {
            item.trim()
                .parse()
                .map_err(|_| format!("invalid unsigned integer {item}"))
        })
        .collect()
}

pub(super) fn run(args: &[String]) -> Result<()> {
    if args.is_empty() || args.iter().any(|s| s == "--help" || s == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let [action, path, options @ ..] = args else {
        return Err(HELP.into());
    };
    let start = match action.as_str() {
        "start" => true,
        "resume" => false,
        "status" if options.is_empty() => {
            println!("[{}]", batch::status(Path::new(path))?.join(","));
            return Ok(());
        }
        _ => return Err(HELP.into()),
    };
    let mut out = (!start).then(|| PathBuf::from(path));
    let mut exe = None;
    let mut name = None;
    let mut from = None;
    let mut indices = None;
    let mut jobs = None;
    let mut until = None;
    let mut legacy = false;
    let mut optimized = false;
    let mut coordinates = None;
    let mut seeds = Seeds::ByIndex;
    let mut it = options.iter();
    while let Some(flag) = it.next() {
        let mut value = || {
            it.next()
                .filter(|v| !v.starts_with("--"))
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag.as_str() {
            "--out" if out.is_none() => out = Some(PathBuf::from(value()?)),
            "--name" if !start && name.is_none() => name = Some(value()?.clone()),
            "--from" if !start && from.is_none() => from = Some(value()?.clone()),
            "--legacy-restart" if !start && !legacy => legacy = true,
            "--executable" if exe.is_none() => {
                exe = Some(batch::resolve(Some(Path::new(value()?)), None, true)?)
            }
            "--indices" if indices.is_none() => indices = Some(list(value()?)?),
            "--jobs" if jobs.is_none() => {
                jobs = Some(value()?.parse().map_err(|_| "invalid job limit")?)
            }
            "--until" if until.is_none() => {
                until = Some(value()?.parse().map_err(|_| "invalid final step")?)
            }
            "--nerdss-1.4" if start && !optimized => optimized = true,
            "-c" | "--coordinate" if start && coordinates.is_none() => {
                coordinates = Some(PathBuf::from(value()?))
            }
            "-s" | "--seed" if start && matches!(seeds, Seeds::ByIndex) => {
                seeds = Seeds::First(value()?.parse().map_err(|_| "invalid seed")?)
            }
            "--seeds" if start && matches!(seeds, Seeds::ByIndex) => {
                seeds = Seeds::Explicit(list(value()?)?)
            }
            _ => {
                return Err(format!(
                    "unexpected or repeated batch {action} option {flag}\n{HELP}"
                ))
            }
        }
    }
    let mut config = Batch::new(
        exe.unwrap_or(env::current_exe().map_err(|e| e.to_string())?),
        out.ok_or("missing --out ROOT")?,
    );
    config.seeds = seeds;
    if let Some(ids) = indices {
        config.indices = ids;
    }
    config.jobs = jobs.unwrap_or(1);
    config.coordinates = coordinates;
    config.until = until;
    config.optimized = optimized;
    if start {
        config.input = Some(path.into());
    } else {
        config.resume = Some(Resume {
            from,
            name: name.ok_or("missing --name NAME for continuation")?,
            legacy,
        });
    }
    let results = config.run()?;
    let records = results
        .iter()
        .map(|r| r.receipt.as_str())
        .collect::<Vec<_>>();
    println!("[{}]", records.join(","));
    let failed: Vec<_> = results
        .iter()
        .filter(|r| r.code != Some(0))
        .map(|r| format!("{} ({})", r.index, r.directory.join("output.log").display()))
        .collect();
    if !failed.is_empty() {
        return Err(format!("failed replicas, see {}", failed.join(", ")));
    }
    Ok(())
}
