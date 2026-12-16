use nerdss_rs::{Document, Model, Simulation};
use std::{env, fs, path::PathBuf, process::ExitCode};

const HELP: &str =
    "nerdss-rs -f FILE [--legacy-copies NAME=N | --template NAME=FILE] [--inspect | --check | [[-s SEED] [-c PDB] [--links FILE] | -r SNAPSHOT [-a FILE] | --import-cpp FILE (-s SEED | --cpp-rng FILE) [-a FILE]] [--contacts NM | [--until ITER] [--out DIR] [--export-cpp]]]
  --inspect       Parse input blocks only, without loading molecule files
  --check         Validate native support without running
  --legacy-copies NAME=N  Supply the missing count for one historical assembly type
  --template NAME=FILE  Supply one missing molecule file by path
  --serial-neighbors  C++ pair and assembly comparison only, may omit reachable contacts
  -s, --seed      Unsigned 32-bit seed for a new run (default 1)
  -c, --coordinate  Set initial COM positions from centered PDB records
  --links         Fixed links for a new run, one pair of endpoints per row
  -r, --restart   Native restart.rsdat from the same input
  -a, --add       Set restart schedule, change point pair rates or add one rod type
  --serial-add  C++ comparison only, reuse placement draws, x=0 in boxes
  --import-cpp    Import C++ point-particle state with -f rules
  --cpp-rng       Use the matching GSL MT19937 file with --import-cpp
  --export-cpp    Write scheduled and final C++ restart pairs for supported single-site points
  --contacts NM   List nearby sites across components at the starting iteration and exit
  --until         Absolute final iteration, inclusive (default nItr - 1)
  --out           New output directory (default DATA)
  -h, --help      Print help
Experimental serial engine. Use PBS for large runs.";

fn run() -> Result<(), String> {
    let mut input = None;
    let mut seed = None;
    let mut restart = None;
    let mut addition = None;
    let mut legacy = None;
    let mut template = None;
    let mut serial_add = false;
    let mut coords = None;
    let mut links = None;
    let mut cpp = None;
    let mut export = false;
    let mut cpp_rng = None;
    let mut out = None;
    let mut until = None;
    let mut contacts = None;
    let mut serial_neighbors = false;
    let mut inspect = false;
    let mut check = false;
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || {
            args.next()
                .filter(|s| !s.starts_with('-'))
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag.as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            "-f" if input.is_none() => input = Some(value()?),
            "-s" | "--seed" if seed.is_none() => {
                seed = Some(value()?.parse::<u32>().map_err(|_| "invalid seed")?)
            }
            "-c" | "--coordinate" if coords.is_none() => coords = Some(value()?),
            "--template" if template.is_none() && legacy.is_none() => template = Some(value()?),
            "--legacy-copies" if legacy.is_none() && template.is_none() => legacy = Some(value()?),
            "--links" if links.is_none() => links = Some(value()?),
            "--export-cpp" if !export => export = true,
            "--cpp-rng" if cpp_rng.is_none() => cpp_rng = Some(value()?),
            "--import-cpp" if cpp.is_none() => cpp = Some(value()?),
            "-a" | "--add" if addition.is_none() => addition = Some(value()?),
            "--serial-add" if !serial_add => serial_add = true,
            "-r" | "--restart" if restart.is_none() => restart = Some(value()?),
            "--contacts" if contacts.is_none() => {
                contacts = Some(value()?.parse::<f64>().map_err(|_| "invalid site cutoff")?)
            }
            "--until" if until.is_none() => {
                until = Some(value()?.parse::<u64>().map_err(|_| "invalid iteration")?)
            }
            "--out" if out.is_none() => out = Some(PathBuf::from(value()?)),
            "--serial-neighbors" if !serial_neighbors => serial_neighbors = true,
            "--inspect" if !inspect => inspect = true,
            "--check" if !check => check = true,
            _ => return Err(format!("unknown or repeated argument {flag}")),
        }
    }
    let path = input.ok_or("missing -f FILE, see --help")?;
    if cpp_rng.is_some() && (cpp.is_none() || seed.is_some()) {
        return Err("--cpp-rng requires --import-cpp and excludes --seed".into());
    }
    if addition.is_some() && (inspect || (!check && restart.is_none() && cpp.is_none())) {
        return Err("-a requires -r, --import-cpp or --check".into());
    }
    if serial_add && (addition.is_none() || restart.is_none()) {
        return Err("--serial-add requires -r and -a".into());
    }
    if (inspect || check)
        && (inspect && (check || serial_neighbors || legacy.is_some() || template.is_some())
            || seed.is_some()
            || export
            || cpp.is_some()
            || links.is_some()
            || coords.is_some()
            || restart.is_some()
            || contacts.is_some()
            || until.is_some()
            || out.is_some())
    {
        return Err("use inspection and validation separately from run options".into());
    }
    if inspect {
        let text = fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
        let doc = Document::parse(&text).or_else(|original| {
            let (name, doc) = Document::parse_legacy(&text).map_err(|_| original)?;
            println!("Historical input requires --legacy-copies {name}=N");
            Ok::<_, String>(doc)
        })?;
        println!(
            "{} molecule declarations, {} reactions (structure only)",
            doc.molecule_count(),
            doc.reaction_count()
        );
        return Ok(());
    }
    if contacts.is_some() && (out.is_some() || until.is_some() || export) {
        return Err(
            "--contacts only reads the starting state, omit --out, --until and --export-cpp".into(),
        );
    }
    let mut model = if let Some(spec) = template {
        let (name, file) = spec
            .split_once('=')
            .filter(|(n, f)| !n.is_empty() && !f.is_empty())
            .ok_or("expected --template NAME=FILE")?;
        let model = Model::load_with_template(&path, name, file)?;
        if let Some(extra) = addition {
            model.with_schedule(extra)?
        } else {
            model
        }
    } else if let Some(spec) = legacy {
        let (name, count) = spec
            .split_once('=')
            .ok_or("expected --legacy-copies NAME=N")?;
        let count = count.parse().map_err(|_| "invalid legacy copy count")?;
        let model = Model::load_legacy(&path, name, count)?;
        if let Some(extra) = addition {
            model.with_schedule(extra)?
        } else {
            model
        }
    } else if let Some(extra) = addition {
        Model::load_with_add(&path, extra)?
    } else {
        Model::load(&path)?
    };
    if serial_add {
        model = model.with_serial_add()?;
        eprintln!("C++ add comparison reuses placement draws and sets x=0 in boxes.");
    }
    if serial_neighbors {
        model = model.with_serial_neighbors()?;
        eprintln!("C++ serial neighbor comparison may omit reachable contacts.");
    }
    if model.uses_implicit_surface() {
        eprintln!("Experimental implicit surface. Attachment geometry and boundary behavior may differ from C++.");
    } else if model.uses_assembly() {
        eprintln!("Experimental rigid assembly. Encounter ordering, rejection and loop dynamics may differ from C++.");
    } else if model.uses_dynamic_pairs() {
        eprintln!("Experimental point pairs. Multi-particle ordering and overlap retries may differ from C++.");
    }
    if check {
        println!(
            "native input valid, last iteration {}",
            model.last_iteration()
        );
        return Ok(());
    }
    let end = until.unwrap_or(model.last_iteration());
    if end > model.last_iteration() {
        return Err("target iteration exceeds nItr - 1".into());
    }
    if links.is_some() && (cpp.is_some() || restart.is_some()) {
        return Err("--links is only for new runs".into());
    }
    let mut sim = if let Some(file) = cpp {
        if restart.is_some() || coords.is_some() {
            return Err("conflicting state inputs".into());
        }
        if let Some(rng) = cpp_rng {
            let sim = Simulation::import_cpp_with_rng(&model, file, rng)?;
            eprintln!("Imported serial GSL state. The RNG file carries no iteration ID, so its pairing cannot be verified.");
            sim
        } else {
            let seed = seed.ok_or("--import-cpp requires --cpp-rng FILE or -s SEED")?;
            let sim = Simulation::import_cpp(&model, file, seed)?;
            eprintln!("Imported C++ particle state. Using input rules and a new random stream (seed {seed}).");
            sim
        }
    } else {
        match restart {
            Some(_) if seed.is_some() => {
                return Err("restart already includes RNG state, omit --seed".into())
            }
            Some(_) if coords.is_some() => {
                return Err("restart already includes coordinates".into())
            }
            Some(file) => Simulation::restore(&model, file)?,
            None => match coords {
                Some(file) => Simulation::with_coordinates(&model, seed.unwrap_or(1), file)?,
                None => Simulation::new(&model, seed.unwrap_or(1))?,
            },
        }
    };
    if let Some(file) = links {
        sim.load_links(file)?;
    }
    if let Some(cutoff) = contacts {
        use std::io::Write;
        let pairs = sim.nearby_sites(cutoff)?;
        let mut output = std::io::BufWriter::new(std::io::stdout().lock());
        writeln!(output, "particle_a,site_a,particle_b,site_b,distance_nm")
            .map_err(|e| e.to_string())?;
        for pair in pairs {
            writeln!(
                output,
                "{},{},{},{},{}",
                pair.a.particle.0, pair.a.site, pair.b.particle.0, pair.b.site, pair.distance
            )
            .map_err(|e| e.to_string())?;
        }
        return output.flush().map_err(|e| e.to_string());
    }
    let dir = out.unwrap_or_else(|| "DATA".into());
    if export {
        if model.has_independent_sources() {
            eprintln!("The original serial C++ restart reader places new particles at x=0. Use restart.rsdat for continuous source placement.");
        }
        sim.run_to_with_cpp(end, &dir)?;
    } else {
        sim.run_to(end, &dir)?;
    }
    println!(
        "iteration {}, {} particles, output {}",
        sim.iteration(),
        sim.population(),
        dir.display()
    );
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("nerdss-rs: {e}");
            ExitCode::FAILURE
        }
    }
}
