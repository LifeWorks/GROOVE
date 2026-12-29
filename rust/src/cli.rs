//! Shared command line for the serial executable and optional MPI adapter.
use crate::{
    distributed::Exchange,
    input::{InputOptions, MolSearch, SerialAdd},
    Document, Model, Simulation,
};
use std::{fs, path::PathBuf};

pub(crate) const HELP: &str = "{program} -f FILE [--check | --describe | --inspect]
{program} -f FILE [-s SEED | -r SNAPSHOT] [--until ITER] [--out DIR]
{program} -r CPP_FILE [--cpp-rng FILE | -s SEED] [--until ITER] [--out DIR]

First run and restart
  -f, --parmfile FILE     Read a model and its molecule templates
  -s, --seed N            Unsigned 32-bit seed for a new run (default 1)
  -c, --coordinate FILE   Set centered COM positions in nm from PDB, XYZ or CSV
  --links FILE            Fixed links for a new run, one pair of endpoints per row
  --until ITER            Absolute last step, inclusive (default nItr - 1)
  --out DIR               Create a new output directory (default DATA)
  -r, --restart FILE      Resume a native snapshot with -f, or load a standalone C++ archive
  -a, --add FILE          Repeat in order for schedules, rates, bulk types or surface rods
  --nerdss-1.4            Select the 1.4 profile on the first run and every continuation
  --mpi-inclusive         Use the original MPI endpoint nItr, including on restart

  {program} -f model.inp --check
  {program} -f model.inp -s 123 --until 3 --out first
  {program} -f model.inp -r first/restart.rsdat --until 10 --out second

Input and inspection
  --inspect               Parse input blocks without loading molecule files
  --check                 Validate native support without running
  --describe              Print the schedule, templates, site states and reactions
  --legacy-copies NAME=N  Supply a missing count for a historical assembly type
  --template NAME=FILE    Supply one missing molecule file by path
  --template-dir DIR      Read molecule files from DIR
  -m, --mol-dir DIR       Search DIR for molecule files in the input and additions
  -M, --mol-dir-recursive DIR  Search subdirectories too. molFiles entries take precedence
  --independent-fibers    Distinct fixed y,z coordinates identify independent axial tracks

C++ exchange
  --cpp-model CPP_FILE    Use archive declarations with -r SNAPSHOT instead of -f
  --import-cpp FILE       Import supported C++ points, bodies, assemblies, surfaces or compartments
  --cpp-rng FILE          Use the matching GSL MT19937 file with --import-cpp
  --cpp-free-counts FILE  Recorded free subtotals for unmarked point contacts
  --cpp-stage N           Rigid or contact writer, 0 for base, count only species and rate files
  --export-cpp            Serial checkpoints (JSON in 1.4, DAT with legacyRestartFormat)
  --export-cpp-json       Force 1.4 JSON and matching RNG files, retaining native snapshots
  --serial-add            Historical rod placement comparison, reuse draws, x=0 in boxes
  --serial-add-current    Current rod placement comparison, reuse draws with full box width
  --finish-serial-add     Read with the chosen placement mode, then resume ordinary motion
  --serial-neighbors      C++ pair and assembly comparison only, may omit reachable contacts

Diagnostics
  --print-system-info     Write particle and complex reports alongside count tables
  --contacts NM           List nearby sites across components at the starting iteration and exit
  --debug-force-assoc     Debug only. Select the first contact if it has positive probability
  --debug-force-dissoc    Debug only. Force implicit surface release
  -v, -vv, --verbose      Accept the legacy verbosity flags (no effect)
  -V, --version           Print the program name and version
  -h, --help              Print help";

const MPI_HELP: &str = "
MPI execution
  --local-contacts        Distribute site searches without worker population replicas
  --resident-motion       Migrate independent populations directly between owners
  --local-motion          Keep assigned motion on workers for free, fixed and implicit models
  --rank-output           Add partitioned count, histogram and CIF files
  --distributed XxYxZ     Experimental point and rigid domains with independent random streams
  --import-native FILE    With --distributed, use a serial snapshot and a new seed
                          Origins accept repeated -a FILE. Point text uses PC1 or --cpp-stage N
                          (unmarked default 0)
  --rebalance N           Repartition distributed components every N steps
  --rebalance-hierarchical N  Split y by x slab and z by column every N steps
  --profile-exchange      Time per-step distributed packing, posting, waiting and unpacking
  --profile-startup observe|sync  Measure initial output and optionally synchronize around it";

fn command_name(mpi: bool, threaded: bool) -> &'static str {
    let exe = std::env::args_os().next().map(PathBuf::from);
    let name = exe.as_deref().and_then(|p| p.file_stem()?.to_str());
    match name {
        Some("groove-mpi-native" | "nerdss-rs-mpi") => "groove-mpi-native",
        Some("groove-hybrid-native" | "nerdss-rs-hybrid") => "groove-hybrid-native",
        _ if mpi && threaded => "groove-hybrid",
        _ if mpi => "groove-mpi",
        _ if threaded => "groove-rayon",
        _ => "groove",
    }
}

// Match the optimized startup report once on the writing rank. A
// population can occupy many small complexes even for a narrow table.
fn transition_summary(model: &Model) {
    if !model.optimized {
        return;
    }
    let rules = &model.rules;
    for (kind, t) in model.templates.iter().enumerate() {
        let Some(width) = t.transitions else {
            continue;
        };
        let (name, n) = (&t.name, t.copies);
        eprintln!("Molecule {name}: counting transitions with transitionMatrixSize = {width}, system holds {n} copies.");
        if n > width {
            eprintln!("WARNING: molecule {name} has transitionMatrixSize = {width} but the system holds {n} copies. The transition table represents complexes containing up to {width} copies of {name}.");
        } else if rules.parents.can_create(kind)
            || rules
                .pair
                .as_ref()
                .is_some_and(|r| r.population.can_create(kind))
            || rules.sources.iter().any(|(p, _)| p.kind == kind)
            || rules.body_births.contains_key(&kind)
        {
            eprintln!("WARNING: molecule {name} is produced by a creation reaction. Choose transitionMatrixSize for the largest expected complex.");
        }
    }
}

/// Execute one command with arguments excluding the executable name.
/// Parallel callers must terminate the group on any error.
pub fn run(
    args: impl Iterator<Item = String>,
    world: Option<&mut dyn Exchange>,
) -> Result<(), String> {
    run_with_workers(args, world, None)
}

/// Use the same argument handling and solver with an optional local worker pool.
pub fn run_with_workers(
    args: impl Iterator<Item = String>,
    mut world: Option<&mut dyn Exchange>,
    workers: Option<std::sync::Arc<dyn crate::workers::Workers>>,
) -> Result<(), String> {
    let _report = crate::phases::start(world.as_ref().map_or(0, |w| w.rank()));
    let args: Vec<_> = args.collect();
    let writer = world.as_ref().is_none_or(|w| w.rank() == 0);
    if let Some(team) = world.as_deref_mut() {
        // Even a query or --help can otherwise leave a peer in a collective.
        let mut message = b"NRSA\x01".to_vec();
        for arg in &args {
            message.extend_from_slice(&(arg.len() as u64).to_le_bytes());
            message.extend_from_slice(arg.as_bytes());
        }
        let reports = team.gather(&message)?;
        if reports.len() != team.size() || reports.iter().any(|r| r != &message) {
            return Err("ranks disagree on command arguments".into());
        }
    }

    let mut input = None;
    let mut archived = false;
    let mut seed = None;
    let mut restart = None;
    let mut additions = Vec::new();
    let mut resolution = None;
    let mut optimized = false;
    let mut mol_dir: Option<(PathBuf, bool)> = None;
    let mut serial_add = None;
    let mut finish_serial_add = false;
    let mut coords = None;
    let mut links = None;
    let mut cpp = None;
    let mut native_origin = None;
    let mut force_assoc = false;
    let mut force_dissoc = false;
    let mut system_info = false;
    let mut export = false;
    let mut export_json = false;
    let mut cpp_rng = None;
    let mut cpp_stage = None;
    let mut cpp_free_counts = None;
    let mut out = None;
    let mut until = None;
    let mut mpi_inclusive = false;
    let mut contacts = None;
    let mut serial_neighbors = false;
    let mut independent_fibers = false;
    let mut inspect = false;
    let mut check = false;
    let mut describe = false;
    let mut distributed = None;
    let mut rebalance = None;
    let mut profiling = crate::distributed::space::RunProfile::default();
    let mut resident = false;
    let mut local_motion = false;
    let mut local_contacts = false;
    let mut rank_output = false;
    let mut args = args.into_iter();
    while let Some(raw) = args.next() {
        let (flag, inline) = match raw.split_once('=') {
            Some((flag, value))
                if matches!(
                    flag,
                    "--mol-dir" | "--mol-dir-recursive" | "--parmfile" | "--coordinate"
                ) =>
            {
                (flag.to_owned(), Some(value.to_owned()))
            }
            _ => (raw, None),
        };
        let mut value = || {
            inline
                .clone()
                .or_else(|| args.next())
                .filter(|s| !s.is_empty() && !s.starts_with('-'))
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag.as_str() {
            "-h" | "--help" | "-V" | "--version" => {
                if writer {
                    let program = command_name(world.is_some(), workers.is_some());
                    if matches!(flag.as_str(), "-V" | "--version") {
                        println!("{program} {}", env!("CARGO_PKG_VERSION"));
                    } else {
                        println!("{}", HELP.replace("{program}", program));
                        if world.is_some() {
                            println!("{MPI_HELP}");
                            println!("Experimental MPI engine. Use PBS for all MPI runs.");
                        } else {
                            println!("Experimental serial engine. Use PBS for large runs.");
                        }
                    }
                }
                return Ok(());
            }
            "-v" | "-vv" | "--verbose" => {}
            "--nerdss-1.4" if !optimized => optimized = true,
            "-f" | "--parmfile" if input.is_none() => input = Some(value()?),
            "-m" | "--mol-dir" | "-M" | "--mol-dir-recursive" => {
                let tree = matches!(flag.as_str(), "-M" | "--mol-dir-recursive");
                if mol_dir.as_ref().is_some_and(|(_, prev)| *prev != tree) {
                    return Err("choose one of -m and -M".into());
                }
                let directory = PathBuf::from(value()?);
                if !directory.is_dir() {
                    return Err(format!(
                        "expected a template directory at {}",
                        directory.display()
                    ));
                }
                mol_dir = Some((directory, tree));
            }
            "--cpp-model" if input.is_none() => {
                archived = true;
                input = Some(value()?);
            }
            "-s" | "--seed" if seed.is_none() => {
                seed = Some(value()?.parse::<u32>().map_err(|_| "invalid seed")?)
            }
            "-c" | "--coordinate" if coords.is_none() => coords = Some(value()?),
            "--template" | "--template-dir" | "--legacy-copies" if resolution.is_none() => {
                resolution = Some((flag.clone(), value()?))
            }
            "--links" if links.is_none() => links = Some(value()?),
            "--debug-force-assoc" if !force_assoc => force_assoc = true,
            "--debug-force-dissoc" if !force_dissoc => force_dissoc = true,
            "--print-system-info" if !system_info => system_info = true,
            "--export-cpp" if !export => export = true,
            "--export-cpp-json" if !export => {
                export = true;
                export_json = true;
            }
            "--import-native" if world.is_some() && native_origin.is_none() => {
                native_origin = Some(value()?)
            }
            "--cpp-rng" if cpp_rng.is_none() => cpp_rng = Some(value()?),
            "--cpp-free-counts" if cpp_free_counts.is_none() => {
                cpp_free_counts = Some(PathBuf::from(value()?));
            }
            "--cpp-stage" if cpp_stage.is_none() => {
                cpp_stage = Some(
                    value()?
                        .parse::<usize>()
                        .map_err(|_| "invalid --cpp-stage")?,
                );
            }
            "--import-cpp" if cpp.is_none() => cpp = Some(value()?),
            "-a" | "--add" => additions.push(value()?),
            "--finish-serial-add" if !finish_serial_add => finish_serial_add = true,
            "--serial-add" if serial_add.is_none() => serial_add = Some(SerialAdd::Legacy),
            "--serial-add-current" if serial_add.is_none() => serial_add = Some(SerialAdd::Current),
            "-r" | "--restart" if restart.is_none() => restart = Some(value()?),
            "--contacts" if contacts.is_none() => {
                contacts = Some(value()?.parse::<f64>().map_err(|_| "invalid site cutoff")?)
            }
            "--mpi-inclusive" if !mpi_inclusive => mpi_inclusive = true,
            "--until" if until.is_none() => {
                until = Some(value()?.parse::<u64>().map_err(|_| "invalid iteration")?)
            }
            "--out" if out.is_none() => out = Some(PathBuf::from(value()?)),
            "--independent-fibers" if !independent_fibers => independent_fibers = true,
            "--serial-neighbors" if !serial_neighbors => serial_neighbors = true,
            "--inspect" if !inspect => inspect = true,
            "--profile-exchange" if !profiling.exchange && world.is_some() => {
                profiling.exchange = true
            }
            "--profile-startup" if profiling.startup.is_none() && world.is_some() => {
                use crate::distributed::space::StartupMode;
                profiling.startup = Some(match value()?.as_str() {
                    "observe" => StartupMode::Observe,
                    "sync" => StartupMode::Sync,
                    _ => return Err("expected --profile-startup observe or sync".into()),
                });
            }
            "--rebalance" | "--rebalance-hierarchical"
                if rebalance.is_none() && world.is_some() =>
            {
                rebalance = Some(crate::distributed::space::Rebalance {
                    every: value()?
                        .parse::<u64>()
                        .ok()
                        .filter(|n| *n > 0)
                        .ok_or("invalid repartition interval")?,
                    hierarchical: flag == "--rebalance-hierarchical",
                });
            }
            "--distributed" if distributed.is_none() && world.is_some() => {
                let shape = value()?
                    .split('x')
                    .map(|s| s.parse::<usize>())
                    .collect::<std::result::Result<Vec<_>, _>>()
                    .map_err(|_| "invalid distributed grid")?;
                distributed =
                    Some(<[usize; 3]>::try_from(shape).map_err(|_| "use --distributed XxYxZ")?);
            }
            "--rank-output" if !rank_output && world.is_some() => rank_output = true,
            "--resident-motion" if !resident && world.is_some() => resident = true,
            "--local-motion" if !local_motion && world.is_some() => local_motion = true,
            "--local-contacts" if !local_contacts && world.is_some() => local_contacts = true,
            "--check" if !check => check = true,
            "--describe" if !check => {
                check = true;
                describe = true;
            }
            _ => return Err(format!("unknown or repeated argument {flag}")),
        }
    }
    if input.is_none() && (restart.is_some() || cpp.is_some()) {
        if cpp.is_none() {
            cpp = restart.take();
        }
        archived = true;
        input.clone_from(&cpp);
        if cpp_rng.is_none() && seed.is_none() && distributed.is_none() {
            let file = std::path::Path::new(cpp.as_deref().unwrap());
            let suffix = file
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.strip_prefix("restart"))
                .filter(|s| s.bytes().all(|c| c.is_ascii_digit()))
                .unwrap_or("");
            let companion = file.with_file_name(format!("rng_state{suffix}"));
            if companion.try_exists().map_err(|e| e.to_string())? {
                cpp_rng = Some(companion.to_str().ok_or("invalid RNG path")?.to_owned());
            } else {
                // As in read_rng_state(), absence of a companion means a
                // new stream. The normal Rust seed is deterministic.
                seed = Some(1);
            }
        }
    }
    if mol_dir.is_some() && (resolution.is_some() || inspect || (archived && additions.is_empty()))
    {
        return Err(
            "use -m or -M with a model or addition, without other template overrides".into(),
        );
    }
    if archived
        && (resolution.is_some()
            || inspect
            || (!check && restart.is_none() && cpp.is_none() && native_origin.is_none()))
    {
        return Err("use --cpp-model with a restart and without template overrides".into());
    }
    let path = input.ok_or("missing -f FILE, see --help")?;
    if (force_assoc || force_dissoc) && (inspect || check || contacts.is_some() || export) {
        return Err("forced events require simulation output without C++ export".into());
    }
    if system_info && (check || inspect || contacts.is_some()) {
        return Err("--print-system-info requires simulation output".into());
    }
    if rank_output && (check || inspect || contacts.is_some()) {
        return Err("--rank-output requires simulation output".into());
    }
    if (local_motion && local_contacts) || (resident && (local_motion || local_contacts)) {
        return Err("choose only one MPI worker mode".into());
    }
    let local_workers = resident || local_motion || local_contacts;
    if distributed.is_none() && native_origin.is_some() {
        return Err("--import-native requires --distributed".into());
    }
    let serial_origin = distributed.is_some() && (native_origin.is_some() || cpp.is_some());
    if serial_origin
        && (seed.is_none()
            || (native_origin.is_some() && cpp.is_some())
            || cpp_rng.is_some()
            || restart.is_some()
            || coords.is_some())
    {
        return Err("distributed import requires one serial source and a new -s SEED, without other restart options".into());
    }
    if profiling.startup.is_some() && !profiling.exchange {
        return Err("--profile-startup requires --profile-exchange".into());
    }
    if distributed.is_none() && profiling.exchange {
        return Err("--profile-exchange requires --distributed".into());
    }
    if distributed.is_none() && rebalance.is_some() {
        return Err("--rebalance requires --distributed".into());
    }
    if distributed.is_some()
        && (inspect
            || check
            || local_workers
            || serial_neighbors
            || contacts.is_some()
            || force_assoc
            || force_dissoc
            || export
            || system_info
            || links.is_some()
            || serial_add.is_some()
            || (restart.is_some() && (seed.is_some() || coords.is_some())))
    {
        return Err("unsupported distributed mode combination".into());
    }
    if local_workers && (check || inspect || contacts.is_some()) {
        return Err("local workers require simulation output".into());
    }
    if cpp_free_counts.is_some() && cpp.is_none() {
        return Err("--cpp-free-counts requires --import-cpp".into());
    }
    if cpp_stage.is_some() && cpp.is_none() {
        return Err("--cpp-stage requires --import-cpp".into());
    }
    if cpp_rng.is_some() && (cpp.is_none() || seed.is_some()) {
        return Err("--cpp-rng requires --import-cpp and excludes --seed".into());
    }
    if !additions.is_empty()
        && (inspect || (!check && restart.is_none() && cpp.is_none() && native_origin.is_none()))
    {
        return Err("-a requires -r, --import-cpp, --import-native or --check".into());
    }
    if finish_serial_add && serial_add.is_none() {
        return Err("--finish-serial-add requires --serial-add or --serial-add-current".into());
    }
    if serial_add.is_some() && (additions.is_empty() || (restart.is_none() && cpp.is_none())) {
        return Err("serial placement requires -a with -r or --import-cpp".into());
    }
    if (inspect || check)
        && (inspect
            && (check
                || mpi_inclusive
                || serial_neighbors
                || independent_fibers
                || resolution.is_some())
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
            if writer {
                println!("Historical input requires --legacy-copies {name}=N");
            }
            Ok::<_, String>(doc)
        })?;
        if writer {
            println!(
                "{} molecule declarations, {} reactions (structure only)",
                doc.molecule_count(),
                doc.reaction_count()
            );
        }
        return Ok(());
    }
    if contacts.is_some() && (out.is_some() || until.is_some() || export) {
        return Err(
            "--contacts only reads the starting state, omit --out, --until and --export-cpp".into(),
        );
    }
    let search = match mol_dir {
        Some((directory, tree)) => MolSearch::new(&directory, tree)?,
        None => MolSearch::BesideInput,
    };
    let options = InputOptions {
        templates: search,
        optimized,
    };
    let load = || Model::load_inputs(path.as_ref(), &additions, archived, &options);
    let mut model = if let Some((flag, spec)) = resolution {
        let model = match flag.as_str() {
            "--template-dir" => {
                let opts = InputOptions {
                    templates: MolSearch::new(spec.as_ref(), false)?,
                    optimized,
                };
                Model::load_inputs(path.as_ref(), &[] as &[&std::path::Path], false, &opts)?
            }
            "--template" => {
                let (name, file) = spec
                    .split_once('=')
                    .filter(|(n, f)| !n.is_empty() && !f.is_empty())
                    .ok_or("expected --template NAME=FILE")?;
                Model::load_mapped(path.as_ref(), name, file.as_ref(), &options)?
            }
            _ => {
                let (name, count) = spec
                    .split_once('=')
                    .ok_or("expected --legacy-copies NAME=N")?;
                let count = count.parse().map_err(|_| "invalid legacy copy count")?;
                Model::load_historical(path.as_ref(), name, count, &options)?
            }
        };
        additions
            .iter()
            .try_fold(model, |base, extra| base.with_schedule(extra))?
    } else {
        load()?
    };
    if mpi_inclusive {
        model = model.with_mpi_endpoint();
    }
    let interacting = model.rules.pair.is_some() || model.assembly.is_some();
    if resident && (interacting || model.implicit.is_some()) {
        return Err("--resident-motion requires independent particles or fixed links".into());
    }
    if local_motion && interacting {
        return Err("--local-motion requires independent particles, fixed links or a single implicit surface".into());
    }
    if local_contacts && !interacting {
        return Err("--local-contacts requires pair or assembly rules".into());
    }
    if export_json {
        model.exchange = crate::archive::Format::Json;
    }
    model.system_info = system_info;
    if let Some(pool) = workers {
        model = model.with_workers(pool);
    }
    if force_assoc || force_dissoc {
        model.force_events(force_assoc, force_dissoc);
        if writer {
            eprintln!("Diagnostic simulation with forced events. Repeat these flags on restart. Forced dissociation affects implicit surfaces only.");
        }
    }
    let mut placement_source = None;
    if let Some(mode) = serial_add {
        if finish_serial_add {
            // Use the diagnostic identity only for reading the source and
            // applying any remaining declarations. All ranks then use the
            // ordinary model for motion, checkpoints and subsequent imports.
            let mut source = load()?.with_rod_placement(mode)?;
            if mpi_inclusive {
                source = source.with_mpi_endpoint();
            }
            source.force_events(force_assoc, force_dissoc);
            if serial_neighbors {
                source = source.with_serial_neighbors()?;
            }
            placement_source = Some(source);
        } else {
            model = model.with_rod_placement(mode)?;
        }
        if writer {
            match mode {
                SerialAdd::Legacy => eprintln!(
                    "Historical C++ add comparison reuses placement draws and sets x=0 in boxes."
                ),
                SerialAdd::Current => eprintln!(
                    "Current C++ add comparison reuses placement draws with full box width."
                ),
            }
        }
    }
    if independent_fibers {
        model = model.with_independent_fibers()?;
    }
    if serial_neighbors {
        model = model.with_serial_neighbors()?;
        if writer {
            eprintln!("C++ serial neighbor comparison may omit reachable contacts.");
        }
    }
    if writer {
        transition_summary(&model);
        if model.uses_implicit_surface() {
            eprintln!("Experimental implicit surface. Attachment geometry and boundary behavior may differ from C++.");
        } else if model.uses_assembly() {
            eprintln!("Experimental rigid assembly. Encounter ordering, rejection and loop dynamics may differ from C++.");
        } else if model.uses_dynamic_pairs() {
            eprintln!("Experimental point pairs. Multi-particle ordering and overlap retries may differ from C++.");
        }
    }
    if check {
        if writer && describe {
            return model
                .describe(&mut std::io::stdout().lock())
                .map_err(|e| e.to_string());
        }
        if writer {
            println!(
                "native input valid, last iteration {}",
                model.last_iteration()
            );
        }
        return Ok(());
    }
    let end = until.unwrap_or(model.last_iteration());
    if end > model.last_iteration() {
        return Err(if mpi_inclusive {
            "target iteration exceeds the inclusive MPI endpoint nItr"
        } else {
            "target iteration exceeds nItr - 1"
        }
        .into());
    }
    if links.is_some() && (cpp.is_some() || restart.is_some()) {
        return Err("--links is only for new runs".into());
    }
    if writer && model.compartment.is_some() && (cpp.is_some() || export) {
        eprintln!("Use the matching compartment input and a TX1-aware C++ reader. Older C++ readers can crash on reload (#25).");
    }
    let dir = out.unwrap_or_else(|| "DATA".into());
    if let Some(shape) = distributed {
        let team = world.ok_or("distributed execution requires MPI")?;
        if writer {
            eprintln!("Experimental distributed trajectory with independent random streams and rank-local output.");
        }
        if serial_origin {
            use crate::distributed::space::{Assemblies, Dynamics};
            let seed = seed.ok_or("distributed import requires a new seed")?;
            if model.distributed_assembly() {
                if cpp_free_counts.is_some() {
                    return Err("--cpp-free-counts requires point contacts".into());
                }
                let mut state = Assemblies::from_root(&model, shape, team, seed, || {
                    if let Some(file) = native_origin {
                        Simulation::restore_rigid_origin(&model, file.as_ref())
                    } else {
                        let path = cpp.as_deref().ok_or("missing rigid origin")?;
                        Simulation::import_rigid_origin(&model, path.as_ref(), seed, cpp_stage)
                    }
                })?;
                if writer {
                    eprintln!(
                        "Imported rigid origin at step {} with new distributed streams (seed {seed}).",
                        state.iteration()
                    );
                }
                return state.run(team, end, &dir, rebalance, profiling, rank_output);
            }
            let input = writer.then(|| -> crate::Result<_> {
                let file = native_origin
                    .as_ref()
                    .or(cpp.as_ref())
                    .ok_or("missing point origin")?;
                let text = if native_origin.is_some() {
                    crate::read(file.as_ref())?
                } else {
                    let archive = crate::archive::read(file.as_ref())?;
                    archive.check(&model)?;
                    archive.text
                };
                let saved = if native_origin.is_some() {
                    Some(Simulation::native_writer(&text)?)
                } else {
                    Simulation::point_text_writer(&text)?
                };
                let prefix = model.point_writer(
                    path.as_ref(),
                    &additions,
                    saved,
                    cpp_stage,
                    archived,
                    &options,
                )?;
                Ok((prefix, text))
            });
            let first = input
                .as_ref()
                .map(|item| {
                    let (prefix, text) = item.as_ref().map_err(Clone::clone)?;
                    let source = prefix.as_ref().unwrap_or(&model);
                    if native_origin.is_some() {
                        Simulation::decode(source, text)
                    } else {
                        Simulation::import_point_origin(
                            source,
                            text,
                            seed,
                            cpp_free_counts.as_deref(),
                        )
                    }
                })
                .transpose();
            // If the file did not load, the root still reports a missing
            // source to every worker before returning its local diagnostic.
            let source = first.as_ref().ok().and_then(Option::as_ref);
            let state = Dynamics::from_simulation(&model, shape, team, seed, source);
            drop(first?);
            let mut state = state?;
            if writer {
                eprintln!(
                    "Imported point origin at step {} with new distributed streams (seed {seed}).",
                    state.iteration()
                );
            }
            return state.run(team, end, &dir, rebalance, profiling, rank_output);
        }
        if model.distributed_assembly() {
            use crate::distributed::space::Assemblies;
            let mut regions = if let Some(path) = restart {
                Assemblies::resume(&model, std::path::Path::new(&path), shape, team)?
            } else {
                let seed = seed.unwrap_or(1);
                Assemblies::from_root(&model, shape, team, seed, || match coords {
                    Some(path) => {
                        Simulation::with_coordinates(&model, seed, std::path::Path::new(&path))
                    }
                    None => Simulation::new(&model, seed),
                })?
            };
            return regions.run(team, end, &dir, rebalance, profiling, rank_output);
        }
        let mut dynamics = if let Some(path) = restart {
            crate::distributed::space::Dynamics::resume(
                &model,
                std::path::Path::new(&path),
                shape,
                team,
            )?
        } else {
            crate::distributed::space::Dynamics::start(
                &model,
                seed.unwrap_or(1),
                coords.as_deref().map(std::path::Path::new),
                shape,
                team,
            )?
        };
        return dynamics.run(team, end, &dir, rebalance, profiling, rank_output);
    }
    if local_workers && !writer {
        Simulation::run_local_workers(
            &model,
            None,
            end,
            &dir,
            world.ok_or("missing MPI world")?,
            crate::distributed::WorkerOptions {
                export,
                rank_output,
                resident,
            },
        )?;
        return Ok(());
    }
    let reader = placement_source.as_ref().unwrap_or(&model);
    let mut sim = if let Some(file) = cpp {
        if restart.is_some() || coords.is_some() {
            return Err("conflicting state inputs".into());
        }
        if let Some(rng) = cpp_rng {
            let sim = Simulation::import_with_rng(
                reader,
                file.as_ref(),
                crate::math::Rng::read_gsl(rng.as_ref())?,
                cpp_stage,
                cpp_free_counts.as_deref(),
            )?;
            if writer {
                eprintln!("Imported serial GSL state. The RNG file carries no iteration ID, so its pairing cannot be verified.");
            }
            sim
        } else {
            let seed = seed.ok_or("--import-cpp requires --cpp-rng FILE or -s SEED")?;
            let sim = Simulation::import_with_rng(
                reader,
                file.as_ref(),
                crate::math::Rng::new(seed),
                cpp_stage,
                cpp_free_counts.as_deref(),
            )?;
            if writer {
                eprintln!("Imported C++ particle state. Using input rules and a new random stream (seed {seed}).");
            }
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
            Some(file) => Simulation::restore(reader, file)?,
            None => match coords {
                Some(file) => Simulation::with_coordinates(&model, seed.unwrap_or(1), file)?,
                None => Simulation::new(&model, seed.unwrap_or(1))?,
            },
        }
    };
    if finish_serial_add {
        sim.finish_serial_add(&model)?;
        if writer {
            eprintln!("Continuing with ordinary motion. Omit both serial placement flags on subsequent restarts.");
        }
    }
    if let Some(file) = links {
        sim.load_links(file)?;
    }
    if let Some(cutoff) = contacts {
        use std::io::Write;
        let pairs = match world {
            Some(team) => sim.distributed_contacts(cutoff, team)?,
            None => sim.nearby_sites(cutoff)?,
        };
        if !writer {
            return Ok(());
        }
        let mut output = std::io::BufWriter::new(std::io::stdout().lock());
        crate::write_contacts(&mut output, &pairs).map_err(|e| e.to_string())?;
        return output.flush().map_err(|e| e.to_string());
    }
    if writer && export && model.has_independent_sources() && model.sphere_radius().is_none() {
        eprintln!("The original serial C++ restart reader places new particles at x=0. Use restart.rsdat for continuous source placement.");
    }
    if local_workers {
        let population = Simulation::run_local_workers(
            &model,
            Some(sim),
            end,
            &dir,
            world.ok_or("missing MPI world")?,
            crate::distributed::WorkerOptions {
                export,
                rank_output,
                resident,
            },
        )?;
        if writer {
            println!(
                "iteration {end}, {population} particles, output {}",
                dir.display()
            );
        }
        return Ok(());
    }
    if let Some(team) = world {
        sim.distributed_segment(end, &dir, team, export, rank_output)?;
    } else if export {
        sim.run_to_with_cpp(end, &dir)?;
    } else {
        sim.run_to(end, &dir)?;
    }
    if writer {
        println!(
            "iteration {}, {} particles, output {}",
            sim.iteration(),
            sim.population(),
            dir.display()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Worker {
        damage: usize,
        completed: bool,
    }
    impl Exchange for Worker {
        fn rank(&self) -> usize {
            1
        }
        fn size(&self) -> usize {
            2
        }
        fn gather(&mut self, data: &[u8]) -> Result<Vec<Vec<u8>>, String> {
            let mut writer = data.to_vec();
            if data.starts_with(b"NRSI") {
                writer.extend_from_slice(&3u64.to_le_bytes());
                match self.damage {
                    1 => writer[5] ^= 1,
                    2 => writer[13] ^= 1,
                    3 => writer[21] = 4,
                    4 => writer.push(1),
                    _ => {}
                }
            } else if data == 3u64.to_le_bytes() {
                self.completed = true;
            }
            Ok(vec![writer, data.to_vec()])
        }
    }
    #[test]
    fn workers_never_read_the_writers_checkpoint() {
        for damage in 0..5 {
            let mut worker = Worker {
                damage,
                completed: false,
            };
            let args = [
                "-f",
                "tests/fixtures/rigid/box.inp",
                "-r",
                "missing-on-worker.rsdat",
                "--until",
                "3",
                "--local-motion",
            ];
            let result = run(args.into_iter().map(String::from), Some(&mut worker));
            if damage == 0 {
                result.unwrap();
                assert!(worker.completed);
            } else {
                assert!(result.unwrap_err().contains(if damage <= 2 {
                    "model or target"
                } else {
                    "worker start"
                }));
                assert!(!worker.completed);
            }
        }
    }

    struct Peer(Vec<u8>);
    impl Exchange for Peer {
        fn rank(&self) -> usize {
            0
        }
        fn size(&self) -> usize {
            2
        }
        fn gather(&mut self, local: &[u8]) -> Result<Vec<Vec<u8>>, String> {
            Ok(vec![local.to_vec(), self.0.clone()])
        }
    }

    #[test]
    fn mismatched_mode_cannot_bypass_collective_on_help() {
        let mut peer = Peer(b"NRSA\x01".to_vec());
        let err = run(["--help".into()].into_iter(), Some(&mut peer)).unwrap_err();
        assert!(err.contains("ranks disagree"));
    }

    #[test]
    fn argument_boundaries_are_part_of_consensus() {
        let mut peer = Peer(b"NRSA\x01".to_vec());
        peer.0.extend_from_slice(&6u64.to_le_bytes());
        peer.0.extend_from_slice(b"--help");
        let err = run(["--he".into(), "lp".into()].into_iter(), Some(&mut peer)).unwrap_err();
        assert!(err.contains("ranks disagree"));
    }
}
