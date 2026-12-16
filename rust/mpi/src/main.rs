mod transport;

use nerdss_rs::{distributed::Exchange, Model, Simulation};
use std::{collections::BTreeMap, env, process::ExitCode};

const USAGE: &str =
    "nerdss-rs-mpi -f FILE [[-s SEED] [-c PDB] [--links FILE] | -r SNAPSHOT] [--contacts NM | [--until ITER] [--out DIR]]";

fn execute(world: &mut transport::World) -> Result<(), String> {
    let mut args = env::args().skip(1);
    let mut options = BTreeMap::new();
    while let Some(flag) = args.next() {
        if flag == "--help" {
            if world.rank() == 0 {
                println!("{USAGE}");
            }
            return Ok(());
        }
        if !matches!(
            flag.as_str(),
            "-f" | "-s" | "-c" | "--links" | "-r" | "--out" | "--until" | "--contacts"
        ) {
            return Err(format!("unknown option {flag}\n{USAGE}"));
        }
        let value = args
            .next()
            .ok_or_else(|| format!("missing value for {flag}"))?;
        if options.insert(flag.clone(), value).is_some() {
            return Err(format!("duplicate {flag}"));
        }
    }
    let input = options.get("-f").ok_or(USAGE)?;
    let model = Model::load(input)?;
    let end = options
        .get("--until")
        .map(|v| v.parse::<u64>().map_err(|_| "invalid endpoint"))
        .transpose()?
        .unwrap_or_else(|| model.last_iteration());
    let mut sim = if let Some(path) = options.get("-r") {
        if options.contains_key("-s")
            || options.contains_key("-c")
            || options.contains_key("--links")
        {
            return Err("cannot replace RNG, positions or links on restart".into());
        }
        Simulation::restore(&model, path)?
    } else {
        let seed = options
            .get("-s")
            .map(|s| s.parse::<u32>().map_err(|_| "invalid seed"))
            .transpose()?
            .unwrap_or(1);
        if let Some(path) = options.get("-c") {
            Simulation::with_coordinates(&model, seed, path)?
        } else {
            Simulation::new(&model, seed)?
        }
    };
    if let Some(path) = options.get("--links") {
        sim.load_links(path)?;
    }
    if let Some(cutoff) = options.get("--contacts") {
        if options.contains_key("--until") || options.contains_key("--out") {
            return Err("--contacts is a query only".into());
        }
        let cutoff = cutoff.parse::<f64>().map_err(|_| "invalid cutoff")?;
        let pairs = sim.distributed_contacts(cutoff, world)?;
        if world.rank() == 0 {
            use std::io::Write;
            let mut output = std::io::BufWriter::new(std::io::stdout().lock());
            nerdss_rs::write_contacts(&mut output, &pairs).map_err(|e| e.to_string())?;
            output.flush().map_err(|e| e.to_string())?;
        }
        return Ok(());
    }
    let dir = options.get("--out").map(String::as_str).unwrap_or("DATA");
    sim.run_distributed(end, dir, world)?;
    if world.rank() == 0 {
        println!(
            "iteration {end}, {} particles, {} ranks, output {dir}",
            sim.population(),
            world.size()
        );
    }
    Ok(())
}
fn main() -> ExitCode {
    if let Err(e) = transport::run(execute) {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
