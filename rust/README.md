# Native serial NERDSS in Rust

The `nerdss-rs` package is experimental. It runs independent particles and fixed rigid groups in a reflecting rectangular box. It has no third-party Rust dependencies, GSL calls or C++ subprocesses. The Makefile, CMake build and MPI targets remain separate. See [PLAN.md](PLAN.md) for sequencing and [STATUS.md](STATUS.md) for current evidence and how to resume development.

## Quick start

Run from the repository root with Rust and Cargo on PATH. Tested with Rust 1.100.0. These small checks are suitable for a login node. Keep the explicit iteration limits in the example. The original input requests twenty million iterations.

```bash
cargo build --locked --offline -j 1
exe=target/debug/nerdss-rs
input=sample_inputs/VALIDATE_SUITE/unimolecular_reverse/uni_reverse.inp
"$exe" -f "$input" --check
work=$(mktemp -d target/demo.XXXXXX)
"$exe" -f "$input" -s 123 --until 17 --out "$work/first"
"$exe" -f "$input" -r "$work/first/restart.rsdat" --until 39 --out "$work/second"
"$exe" -f "$input" -s 123 --until 39 --out "$work/full"
cmp "$work/full/restart.rsdat" "$work/second/restart.rsdat"
```

A successful comparison prints nothing. The default output is a new directory named `DATA` in the current working directory. Its parent must exist. A pre-existing directory, even an empty one, causes an error to avoid destroying a prior run. Errors go to stderr and return a failure exit code. Each invocation creates a separate segment.

| Option | Meaning |
| --- | --- |
| `-f FILE` | Required .inp file. Resolve .mol files relative to its directory. |
| `--inspect` | Read block structure and count declarations. No template loading, rule validation or simulation. |
| `--check` | Compile the supported model and exit before initializing particles or creating output. |
| `-s`, `--seed` | Unsigned 32-bit seed. Fresh runs default to 1. Zero selects the GSL MT19937 convention. |
| `-c`, `--coordinate` | Supply centered COM positions for a fresh run. |
| `--links FILE` | Connect sites into fixed rigid groups on a fresh run. |
| `--contacts NM` | Write inter-component site pairs within the cutoff to stdout and exit at the starting iteration. |
| `-r`, `--restart` | Resume from native `restart.rsdat` with the saved random stream. |
| `--import-cpp FILE -s SEED` | Import limited legacy state using a new random stream. |
| `--until N` | Stop at absolute iteration N inclusive. The initial state is 0. Default end is nItr minus one. |
| `--out DIR` | Create a new directory for this segment. |

## Input and computation

- Block and assignment keys are case insensitive. Names and state labels are case sensitive. Comments start with `#`. CRLF and scientific notation such as `3e4` are supported. Use `start` and `end` around parameters, boundaries, molecules and optional reactions.
- Supply positive nItr, timeStep, timeWrite, trajWrite and restartWrite. Optional checkPoint and pdbWrite control additional snapshots and PDB output. Use positive intervals or omit the option. A pdbWrite of -1 disables PDB.
- Use a positive three-component waterBox in nm. Explicit xBCtype, yBCtype and zBCtype accept reflect. The center is the origin. The solver constrains the center and all sites to the box. It rejects rotations that cannot fit. It does not resolve collisions between particles.
- An entry such as `A:3(ser~P)4(ser~U)2` creates three particles in P, four in U and two in the first declared state. The file A.mol must provide Name, translational D, rotational Dr, COM at the origin and at least one site. Optional state groups use `state = ser~U~P`. Visualization bonds follow a bonds count. Mass defaults to the maximum site radius with a minimum of 0.0001.
- Step order is first-order removal, zero-order creation, internal state changes and Brownian motion. Use one-site patterns and `->` with rate or onRate3Dka. NULL denotes a source or sink. A nonnegative source sigma is accepted as metadata. Use separate one-way rules for each direction of a state change. The first successful state change per particle ends its step. Newly created particles also skip motion. Multiple outgoing changes for the same site state are rejected.
- Time steps are in µs. Each active Cartesian axis has displacement variance `2 D dt`. A first-order event with rate k per second has probability `1 - exp(-k dt 1e-6)`. Sources use Poisson mean `0.6022 V k dt 1e-6` for box volume V in nm³ and rate in M/s. The current implementation rejects means above ten million events per step. Large means are sampled in independent pieces. Binomial draws switch to independent trials for large expected counts. These choices can change the sequence relative to GSL.
- The present engine rejects unsupported options, stochastic binding and dissociation, coupled rules, explicit overlap checking, spherical and compartment models, implicit lipids, MPI and add files. Structural inspection alone never establishes execution support. Two short reference cases do not establish numerical parity for other inputs or long runs.

## Fixed groups and site distances

The following five-particle example uses a Rust-specific link file. It demonstrates a homodimer, a heterodimer and a singleton. Its links constrain the initial arrangement throughout the run. They do not imply a binding rate, alignment step, equilibrium distribution or dissociation event.

```bash
exe=target/debug/nerdss-rs
case_dir=rust/tests/fixtures/rigid
work=$(mktemp -d target/rigid.XXXXXX)
"$exe" -f "$case_dir/box.inp" --links "$case_dir/pairs.links" -s 41 --until 23 --out "$work/first"
"$exe" -f "$case_dir/box.inp" -r "$work/first/restart.rsdat" --contacts 100 >"$work/pairs.csv"
"$exe" -f "$case_dir/box.inp" -r "$work/first/restart.rsdat" --out "$work/continued"
"$exe" -f "$case_dir/box.inp" --links "$case_dir/pairs.links" -s 41 --out "$work/full"
cmp "$work/full/restart.rsdat" "$work/continued/restart.rsdat"
wc -l "$work/pairs.csv"
```

Expect 27 lines including the header. Each link row is `particle_a site_a particle_b site_b`. IDs start at zero in molecule declaration and copy order. Site numbers start at zero in .mol coordinate order and exclude COM. For example, `2 1 4 0` connects the second site of particle 2 with the first site of particle 4. Blank lines and # comments are accepted. A site has at most one partner. A single component can contain cycles and multiple links between the same two particles on distinct sites.

- Use `-c` for explicit starting centers. Otherwise initial placement is random, so links may span the box. The engine keeps the current geometry with a mass-weighted center and one rotation and translation per component. It rejects an entire move if the rotated group cannot fit between the walls. A positive mass is required for each linked member. Types with removal or internal state-change rules cannot be linked.
- In the Rust API, `Simulation::replace_links` validates a complete edge list before applying it. Replacing a list can join or split components. Use an empty list to release all constraints. Invalid edits preserve the original graph and random stream. Particle IDs are never reused within a v2 history. The smallest live member ID identifies each component. Vector slots and PDB component numbers can change after compaction.
- `--contacts NM` reads a newly initialized state, restored snapshot or imported state. It never steps or creates a run directory. Omit `--out` and `--until`. The CSV lists each pair of sites in different components once, sorted by particle and site IDs. Distances include the cutoff. A site on a fixed link can still have external contacts. `Simulation::has_site_overlap` uses strict inequality and stops at the first violation. Both operations only measure distances. Simulation steps do not enforce these cutoffs.
- The spatial index is rebuilt from live coordinates. The query examines neighboring cells in the reflecting box. Memory for a full report grows with site count plus the number of returned pairs. A cutoff spanning a large system can generate quadratic output. Use PBS for large queries.

## Files and restart behavior

| File | Contents |
| --- | --- |
| `copy_numbers_time.dat` | Time in seconds and per-site state counts, in declaration order. Fixed constraints preserve state counts. |
| `histogram_complexes_time.dat`, `mono_dimer_time.dat` | Components by composition and monomer/dimer counts by type. A homodimer counts once. |
| `trajectory.xyz` | Live coordinate row count, iteration line, centers and sites in nm. Labels use up to four characters. |
| `initial_crds.xyz`, `final_coords.xyz` | Segment endpoints with full type names. |
| `system.psf` | Initial segment topology with visualization bonds and fixed links. It becomes stale if population changes. |
| `PDB/N.pdb` | Optional frames shifted by half the box, rounded to one decimal. The B-factor column groups component members. |
| `restart.rsdat` | Most recent complete native checkpoint. |

The input PDB convention follows the C++ coordinate reader. Only ATOM records with COM at columns 13–16 are used. Names occupy columns 18–21 and x, y, z start at columns 31, 39 and 47. Records replace centers in order per type. Unspecified particles retain random positions. Unknown types, excess records and out-of-box sites fail. The output PDB uses a different origin and reduced precision. Use a checkpoint for continuation.

Each segment writes both endpoints once and uses absolute intervals between them. If merging segments, keep the shared boundary once and omit extra off-cadence segment endpoints to reproduce continuous sampling. After interruption use the iteration stored in the checkpoint. Output after that iteration may be incomplete. Retain the original segment and start a new directory.

Native writes use v2. Its first payload line stores the input fingerprint, iteration, particle count, MT19937 cursor, next particle ID and number of fixed links. The 624 RNG words precede particle rows with ID, type, center, site offsets and states. The final rows contain each fixed link once. Restore derives component membership from those links, so omit `--links` on restart. The v1 reader assigns IDs in the saved row order and starts with no links. IDs before v1 import cannot be reconstructed.

The header includes a payload checksum. FNV-1a detects accidental changes. It does not authenticate files. Keep the input and template bytes identical, including comments. Both restartWrite and checkPoint replace the same latest snapshot. Output buffers flush before writing a temporary file and renaming it on the same filesystem. A crash can leave a temporary file. Only use the published snapshot. No guarantee is made for power loss or bitwise agreement across toolchains.

Legacy import targets the serial format at commit 8159fc9. It reads the current iteration, type order, point coordinates and states, checks box, time step, diffusion, site identity, population counts and singleton membership. It requires one unbound site at each center, no empty slots, no observables and a matching reaction class count. The supplied input controls rates, rules, output and end iteration. Legacy rate values, counters, timings and external RNG files are not restored. Provide a matching input with a sufficiently large nItr and an explicit new seed. Subsequent Rust checkpoints include that new stream.

## PBS on this cluster

Use qsub from the repository root. pbsnodes reports resources and qstat reports jobs. All scripts use one job directory per PBS_JOBID. Cargo release builds, ensembles, full inputs, C++ builds and MPI belong on compute nodes.

```bash
qsub rust/pbs/validation.pbs
qsub rust/pbs/reference.pbs
input=sample_inputs/VALIDATE_SUITE/unimolecular_reverse/uni_reverse.inp
job=$(qsub -v INPUT="$input",SEED=123,UNTIL=1000 rust/pbs/run.pbs)
qstat "$job"
tail "target/pbs/$job/job.log"
```

These are independent jobs. Submit only the ones needed. The run script uses a single CPU, 4 GB and a one-hour wall limit by default. Adjust resources with qsub for the actual workload. New jobs can also use `LINKS` and `COORDINATES` for initial geometry. Omit both on restart. For a continuation supply `RESTART=target/pbs/JOBID/DATA/restart.rsdat` instead of SEED and raise UNTIL. Set restartWrite in the original input to fit the expected interruption window. An omitted UNTIL runs to the input's last iteration. Inspect job.log for exit=0 and warnings. Preserve important results outside target before using cargo clean. Routine tests use only checked-in inputs and compact reference records.

See [TESTING.md](TESTING.md) for reproduction and acceptance criteria.
