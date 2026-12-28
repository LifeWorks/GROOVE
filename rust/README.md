# GROOVE in Rust

**[Download GROOVE v0.4.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.4.0)** for serial, Open MPI 4, Open MPI 5 or offline source builds. The [release notes](releases/v0.4.0.md) include the package checksums and a short example. The [optimization report](PERFORMANCE_OPTIMIZATION_REPORT.md) and [scaling tables](PARALLEL_SCALING_REPORT.md) explain reduced contact work and smaller temporary halos. Use the [tuning guide](MPI_TUNING_GUIDE.md) for model selection, CPU layout and Bash, Fish and PBS examples. Use `groove` for serial and `groove-rayon` for threads. The [rsmpi adapter](RSMPI_INSTALLATION.md) supplies `groove-mpi` and `groove-hybrid`. Open MPI 5.0.8 is the default in a clean Kodiak environment. The [command table](MPI_COMPATIBILITY.md#command-names) lists direct fallbacks and all compatibility names. The [evaluation](RSMPI_EVALUATION_REPORT.md) and [decision](MPI_BACKEND_DECISION.md) distinguish the MPI implementation, the Rust interface and the actual network. No MPI development files are needed for the serial build.

The previous [GROOVE Rust 0.3.1](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.1) includes separate serial, Open MPI 4 and Open MPI 5 archives for Linux x86-64 and offline parallel source. For new builds see the [version selector and PBS examples](MPI_COMPATIBILITY.md), [timing comparison](MPI_BENCHMARK_REPORT.md) and [release notes](releases/v0.3.1.md). The 0.3.1 release uses `nerdss-rs` and defaults to Open MPI 4.1.8 on Kodiak. Both 4.1.8 and 5.0.8 are supported with their matching runtime.

[GROOVE Rust 0.3.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.0) includes the optimized CPU solver,
Linux x86-64 packages for serial and Open MPI 4 runs, and an offline
parallel source bundle. See the [download and verification instructions](https://github.com/LifeWorks/GROOVE/blob/v0.3.0/rust/releases/v0.3.0.md).

The [single-core comparison](reports/9agj/README.md) measured 45.63%, 44.57%
and 68.58% less elapsed time than 0.2.0 for the planar, sphere and catalyst
examples. These results apply to the three recorded models. The
[functional checks](reports/9agi/README.md) cover restart, numerical behavior
and parallel execution.

## Try the 1.4 profile

GROOVE 0.3.0 keeps the reviewed set of changes from the optimized NERDSS
1.4 development line at `64827a11`. The original execution profile is still
the default. On a development machine build from the checkout root.
Use PBS for builds and simulations on Kodiak.

```bash
cargo build --locked --offline --release --bins --target-dir target
bin=target/release
input=rust/tests/fixtures/pair/short.inp
out=$(mktemp -d target/near-contact.XXXXXX)
"$bin/groove" --nerdss-1.4 -f "$input" -s 123 --until 4 --export-cpp --out "$out/first"
"$bin/groove" --nerdss-1.4 -f "$input" -r "$out/first/restart.rsdat" --out "$out/last"
"$bin/nerdss-data" counts "$out/last/copy_numbers_time.dat"
```

In a binary package use `bin=bin`, `input=example/short.inp` and a fresh
output directory outside the package. Keep the profile and model on a
native restart. For supported serial exchanges, `--export-cpp` also
produces `restart.json` with `rng_state` under the 1.4 profile. Keep
these files together. Use `groove -r restart.json --out continued`
to load the archive declarations and companion stream directly. Keep the
native file for exact continuation within GROOVE.

See [compatibility notes](UPSTREAM_COMPATIBILITY.md) for model directories,
coordinates, disabled periods, state labels, numerical controls, archive
limits and rank output. The [register](UPSTREAM_TRACKING.tsv) links each
decision to the source and the available evidence. For future upstream
changes follow [the review guide](UPSTREAM.md). See the [acceptance report](FINAL_ACCEPTANCE_REPORT.md)
and [package checks](https://github.com/LifeWorks/GROOVE/blob/v0.3.0/rust/reports/9agk/README.md) for the tested revisions.

## Historical references

Rust is the maintained implementation on `main`. Start with the [short
serial example](../README.md#build-and-run). The [legacy C++ guide](../docs/legacy-cpp.md)
explains the archived builds and reference revisions. The serial Rust
workspace builds from a source archive without Git history or a C++ engine.

The [maintenance report](POST_REWRITE_REPORT.md) links the 0.1.0
[package checks](reports/9ack/README.md), [CPU measurements](reports/9ach/README.md)
and [optional MPI comparison](reports/9aci/README.md).
The [CUDA probe](cuda/README.md) is a separate experiment. The packaged
runners use the CPU.

For the original MPI loop's final iteration, pass `--mpi-inclusive` on the initial run and on restart. The default last iteration on every runner is `nItr - 1`. The [MPI entry point guide](mpi/LEGACY_ENTRY.md) explains rank files and the [downstream guide](DOWNSTREAM.md#serial-checkpoint-fragments) covers serial fragment editing.

Start with the [acceptance report](FINAL_ACCEPTANCE_REPORT.md),
[source audit](FEATURE_PARITY_AUDIT.md), [compatibility notes](COMPATIBILITY.md)
and [checkpoint versions](CHECKPOINT_MATRIX.md). The [frozen candidate](reports/9va/README.md)
has an [input register](reports/9va/inputs.tsv), [P0–P11 index](reports/9va/priorities.tsv)
and [parallel results](reports/9aca/README.md). For specific regressions,
see the [verification guide](TESTING.md) and [issue ledger](ISSUE_RESOLUTION_AUDIT.md).

Choose the [serial runner](#quick-start) for a dependency-free reference.
The [Rayon adapter](rayon/README.md) uses a private thread pool.
The [hybrid runner](hybrid/README.md) combines that pool with Open MPI 4 or 5.
Use PBS for parallel runs and measurements on Kodiak.

For supported point models in boxes and spheres, [distributed MPI](mpi/README.md#opt-in-distributed-point-runs)
is a separate opt-in mode with independent random streams, rank-local
output and sharded restarts. Use [exchange timing](mpi/README.md#exchange-timing)
for per-step costs on each rank. Use the deterministic runners for exact
comparisons with serial MT19937 trajectories.

The [rigid spatial solver](reports/9iq/README.md) supports successive
rate changes, [added soluble templates](mpi/README.md#adding-soluble-rigid-templates),
[turnover of a selected rigid type](mpi/README.md#sources-and-removal-of-soluble-rigid-bodies),
ordered worker proposals and cross-rank restarts on supported models.
See the [two-node timings](reports/9va/rigid/summary.tsv).
For spatial point and rigid runs, `--rebalance-hierarchical N`
[adapts cuts within each slab](mpi/README.md#conditional-cuts).
The [512-particle test](reports/9iu/README.md) includes restoring
a bonded component on a different grid.

See the [compatibility and release evidence](COMPATIBILITY.md) for tested workflows and outstanding differences.

The `groove` package runs independent particles, fixed rigid groups, reversible point pairs and restricted rigid assembly models in a reflecting rectangular box. Independent particles, fixed groups, soluble point pairs, bulk rigid assemblies and a finite implicit surface also support spherical containers. It has no third-party Rust dependencies, GSL calls or C++ subprocesses. The Makefile, CMake build and MPI targets remain separate. See [PLAN.md](PLAN.md) for sequencing and [STATUS.md](STATUS.md) for current evidence and how to resume development.

See the [MPI runner](mpi/README.md) for distributed independent and fixed-group motion, parallel contact searches with optional worker-local site data for point pairs and rigid assemblies, native checkpoint exchange and scheduled tests.

The [downstream guide](DOWNSTREAM.md) covers the separate `nerdss-data` executable for combining rank tables, [extracting multiple series](DOWNSTREAM.md#extracting-multiple-series), joining consecutive restart segments, reading trajectories and [extracting a PDB frame](DOWNSTREAM.md#converting-a-trajectory-frame-to-pdb).

### Optional MPI implementation

The [rsmpi workspace](rsmpi/README.md) builds ordinary MPI and MPI + Rayon
executables against Open MPI 4, Open MPI 5 or MPICH. See the [0.3.1
cross-version checks](reports/9agn/README.md) and the [earlier portable
comparison](reports/9aci/README.md).

## Local release archives

See the [candidate archive digests](reports/9aca/selected/packages.sha256),
[package checks](reports/9aca/README.md) and the earlier
[upgrade test](reports/8c938223ce1d/README.md). Compare the [six preferred PBS queues](TESTING.md#queue-selection) and set Q to
the least busy eligible one before each submission.

Submit from the repository root. Set `REVISION` to a full commit hash to pin the archive. Without this option the build uses the checked-out commit at **job start**. Uncommitted files are excluded. The archive is local to the PBS run and leaves the existing C++ installation and default commands unchanged.

```bash
rev=$(git rev-parse HEAD)
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$Q" -v REVISION="$rev",INCLUDE_MPI=0 rust/pbs/package.pbs
qsub -o target/pbs-logs/ -q "$Q" -v REVISION="$rev",INCLUDE_MPI=1,GROOVE_OPENMPI=4 rust/pbs/package.pbs
qsub -o target/pbs-logs/ -q "$Q" -v REVISION="$rev",INCLUDE_MPI=1,GROOVE_OPENMPI=5 rust/pbs/package.pbs
qsub -o target/pbs-logs/ -q "$Q" -v REVISION="$rev",GROOVE_OPENMPI=5 rust/pbs/thread_package.pbs
```

To rebuild the optional runners from source without registry access,
use the last command after preparing the optional cache. The separate source archive contains all five CPU workspaces, the
locked dependency sources and their licenses, a test input and
`REBUILD.md`. It requires a local Rust toolchain and Open MPI 4 or 5 for
the MPI binaries. Keep the extracted directory as the working directory
so Cargo can find the vendored source configuration.

All three binary variants include release binaries for the serial solver and reader, their build sources, the license, eight small examples and the Rust library API. The two MPI variants add `groove-mpi` and `groove-hybrid` with rsmpi plus the `-native` fallbacks. Each includes locked vendored sources for both adapters. Load the matching major version on every host and run `bash check-mpi.sh` from the extracted root before using it. Use a compatible Linux host. Check the target, compiler and revision in `BUILD.txt`. The complete regression suite and larger sample data stay in the checkout.

The job extracts a private copy and verifies a short serial run, a split run, and joined counts and trajectory. It then imports planar and rotating multi-site C++ checkpoints with their RNG files and checks native and C++ continuations. The MPI build also tests a replicated continuation, a local contact search and merging rank coordinates. The archive includes a worked command in `README.txt` for each example. Only successful runs produce the final archive and checksum. To verify and try the serial archive, substitute a completed job ID below. Use a fresh destination.

```bash
run="target/pbs/${SERIAL_JOB:?set the completed serial package job including its server suffix}"
(cd "$run" && sha256sum --check *.tar.gz.sha256)
dest=$(mktemp -d target/try-archive.XXXXXX)
tar -xzf "$run"/*.tar.gz -C "$dest"
(
    cd "$dest"/groove-*
    sha256sum --check --quiet SHA256SUMS
    bin/groove -f example/short.inp -c example/contact.txt -s 123 --out demo
    bin/nerdss-data counts demo/copy_numbers_time.dat
)
```

Use PBS for large runs, recompilation and all MPI operations. The checksums detect changes to a trusted local build. They do not authenticate an archive from a third party.

## Quick start

Run from the repository root with Rust and Cargo on PATH. Tested with Rust 1.100.0. These small checks are suitable for a login node. Keep the explicit iteration limits in the example. The original input requests twenty million iterations.

```bash
cargo build --locked --offline -j 1
exe=target/debug/groove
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
| `--describe` | Print the effective model after loading templates and additions. Includes site and state indices, rate conditions, compartment transfers and output periods. No placement, draws or simulation files. |
| `--template NAME=FILE` | [Supply one missing template](#supplying-a-missing-template). |
| `--template-dir DIR` | [Select a complete template directory](#selecting-a-complete-template-directory). |
| `--legacy-copies NAME=N` | Supply the missing population of a historical single-type assembly input. |
| `--check` | Compile the supported model and exit before initializing particles or creating output. |
| `-s`, `--seed` | Unsigned 32-bit seed. Fresh runs default to 1. Zero selects the GSL MT19937 convention. |
| `-c`, `--coordinate` | Supply centered COM positions for a fresh run. |
| `--serial-neighbors` | Restrict point and rigid assembly candidates to neighboring serial cells for comparisons. This can omit reachable contacts. Also reproduce the projected mixed-pair sweep described below. |
| `--links FILE` | Connect sites into fixed rigid groups on a fresh run. |
| `--contacts NM` | Write inter-component site pairs within the cutoff to stdout and exit at the starting iteration. |
| `-r`, `--restart` | Resume from native `restart.rsdat` with the saved random stream. |
| `-a`, `--add FILE` | Repeat for schedules and for rate or species changes on supported centered points and fixed rigid assemblies. A finite implicit surface accepts several rod types per file and repeated files in chronological order. Validate with `--check`. |
| `--debug-force-assoc` | Diagnostic only. Choose the first contact if it has positive probability. |
| `--debug-force-dissoc` | Diagnostic only. Force release of bound implicit surface sites. |
| `--print-system-info` | Write a detailed `system_information.dat` at the start, every count sample and the end. |
| `--export-cpp` | Write a serial text restart and paired GSL state for supported points, independent bodies, reversible pairs, selected fixed multisite and rod assemblies, v18 turnover with RX1, tested clock, stateful plane, two-source and spherical models, single-rule implicit surfaces, fixed implicit dimers and selected v14 networks. |
| `--import-cpp FILE --cpp-rng FILE` | Restore those serial models with their GSL stream. |
| `--cpp-stage N` | Select the writer for an ambiguous serial rigid assembly or point conversion. Count species and rate files applied before the save, starting at 0. [MPI point import](mpi/README.md#point-imports-with-pending-edits) recognizes PC1 automatically. |
| `--cpp-free-counts FILE` | Supply [independent free counts](#independent-free-counts-for-shared-point-observables) for unmarked point contacts. |
| `--import-cpp FILE -s SEED` | Import limited legacy state using a new random stream. |
| `--until N` | Stop at absolute iteration N inclusive. The initial state is 0. Default end is nItr minus one. |
| `--out DIR` | Create a new directory for this segment. |

## Continue from a C++ archive without the input

For a self-contained current serial archive, `-r` without `-f` reads the
parameters, template definitions and reaction lists before importing
particles, bonds, counters, encounter history and elapsed time. Use the
matching GSL generator. With the existing pair from the repository root
the following commands continue to step five and then step ten.

```bash
case_dir=rust/tests/fixtures/labeled_pair
target/debug/groove -r "$case_dir/bound.txt" --cpp-rng "$case_dir/bound.bin" --until 5 --out first
target/debug/groove --cpp-model "$case_dir/bound.txt" -r first/restart.rsdat --until 10 --out second
```

Keep the original archive as the declaration source for future native
segments. Repeat any `-a FILE` edits in their original order on each
segment. A native cut includes its own stream. For a serial input the
default companion of `restart.dat` is the adjacent `rng_state` and that
of `restart17.dat` is `rng_state17`. Without a companion the standalone
command warns and starts a new stream with seed one. Use `--cpp-rng`
explicitly for reproducible continuation or `-s` for a new stream.
The stream file itself does not identify its step.

The file must include all information needed by the physical model.
The [inventory](reports/9wu/README.md) includes TX1 transfers, conditions,
parked surface contacts and subsequent edits. Four unmarked compartment
cuts lack the selected site and wall data. For those files use
`groove -f MODEL.inp --import-cpp CUT --cpp-rng STATE --out next`.
Supply the original model and edits for a marked history that references
earlier schedules. Use the same neighbor mode, and supply
`--cpp-free-counts` when a separate free-count table is required.

The older three archives bundled alongside `newRates.inp` in the fourth
sample stage omit schedule and geometry fields required by the current
C++ reader ([#459](https://github.com/LifeWorks/GROOVE/issues/459)).
Keep the originals. To apply this edit first obtain a compatible complete
cut and its generator from the same model, then run
`groove -r CUT --cpp-rng STATE -a newRates.inp --out next`.
The edit does not supply missing template or trajectory information.

## Input and computation

Arrays accept matched square brackets or parentheses, including waterBox, D, Dr, norm1, norm2 and assocAngles. Use three entries for vectors and five for angles. `pi` and `M_PI` are case insensitive and denote π. Use `nan` only for an unconstrained angle where the model allows one. The Rust angle parser also retains `-M_PI`. The stock serial reader does not recognize this negative literal. Use a decimal value when sharing negative angles. Array constants do not apply to scalars or coordinate rows.

- Keep all site coordinates together after COM in each `.mol` file. Put `bonds` and `state` declarations below the coordinates. The serial reader ignores additional sites after these declarations ([#169](https://github.com/LifeWorks/GROOVE/issues/169)).
- Block and assignment keys are case insensitive. Names and state labels are case sensitive except for the initial single-letter fallback below. Comments start with `#`. CRLF and scientific notation such as `3e4` are supported. Use `start` and `end` around parameters, boundaries, molecules and optional reactions.
- Supply positive nItr and timeStep. timeWrite, trajWrite and restartWrite each default to 10. At a molecules block restartWrite rounds down to whole timeWrite periods, with a minimum of one period. A parameter-only update and a saved schedule retain their specified periods.
- checkPoint and transitionWrite accept a positive interval or -1 for max(1, floor(nItr / 10)). A -1 on pdbWrite or bondedComplexWrite disables that output. Set bondedComplexWrite to a positive interval for [bonded groups](#bonded-complex-json). C++ export writes empty transition sections even when no type records a table.
- The loader warns about ignored annotations in the top-level parameter and boundary blocks. Known physical settings, template declarations and reaction fields are validated. Global name and mass do not override template properties. Inventory counts come from the actual types, states and copies.
- For a fresh serial input, `fromRestart=true` reads a working-directory `rng_state` after placement if available. A missing file leaves the seeded stream in effect. Supply a valid LP64 GSL MT19937 state. Use `-r` to restore an entire system. A continuation keeps its own stream. See [the original comparisons](reports/9aax/README.md).
- For a box use a positive three-component waterBox in nm. For a sphere see [spherical confinement](#spherical-confinement). Explicit xBCtype, yBCtype and zBCtype accept reflect. The center is the origin. The solver constrains the center and all sites to the box. It rejects rotations that cannot fit. Only the dynamic point-pair model enforces a minimum distance between free sites that can react with each other.
- An entry such as `A:3(ser~P)4(ser~U)2` creates three particles in P, four in U and two in the first declared state. You can separate count groups with commas. For C++ compatibility write every state group explicitly, e.g. `A:3(ser~P),4(ser~U),2(ser~U)`. Rust accepts a trailing bare count, but the serial reader can crash on this form. An initial lowercase ASCII state letter can match an uppercase label when no exact match exists. The file A.mol must provide Name, translational D, rotational Dr, COM at the origin and at least one site. Optional state groups use `state = ser~U~P`. Visualization bonds follow a bonds count. Mass defaults to the maximum site radius with a minimum of 0.0001.
- Step order is first-order removal, parent-dependent creation, zero-order creation, internal state changes and Brownian motion. Use `->` with rate or onRate3Dka. Independent state changes can include [conditions on other sites](#conditional-state-changes-on-independent-molecules). NULL denotes a source or sink. A nonnegative source sigma is accepted as metadata. Use separate one-way rules for each direction of a state change. The first successful state change per particle ends its step. Newly created particles also skip motion. Multiple outgoing changes for the same site state are rejected.
- Time steps are in µs. Each active Cartesian axis has displacement variance `2 D dt`. A first-order event with rate k per second has probability `1 - exp(-k dt 1e-6)`. Sources use Poisson mean `0.6022 V k dt 1e-6` for container volume V in nm³ and rate in M/s. The current implementation rejects means above ten million events per step. Large Poisson means are sampled in independent pieces and can change the sequence relative to GSL. Binomial draws use inversion below `n min(p, 1-p) = 14` and BTPE rejection sampling at and above that threshold.
- Use [the feature audit](FEATURE_PARITY_AUDIT.md) for the supported execution paths. Structural inspection alone cannot establish execution support. Use `--check` to compile or `--describe` to inspect the resulting model. An affirmative implicitLipid boundary flag requires the first template to declare the reservoir. A positive compartmentR selects the compartment when hasCompartment is omitted.
- For centered points, checkOverlap enables post-association center checks against other flagged types. The default overlapSepLimit is 0.1 nm. The displacement scale defaults to 100. A canceled selection leaves the peer eligible for its own visit. [The original cases](reports/9aat/README.md) distinguish partner, third-body and displacement cancellations. Native v55 stores these nonzero counters. countTransition is independent of checkOverlap and defaults to a matrix width of 500 when enabled.

### Continuing a point model with contact rules

Use `-r parent/restart.rsdat` followed by one `-a FILE` per edit, in the
original order. Subsequent resumes need the same prefix of edit files.
For a supported C++ parent, `--import-cpp restart.dat --cpp-rng rng_state`
can precede the same edits. The parent must qualify for serial exchange.
Keep the native checkpoint or export the complete PC1 record and matching
random stream for contact changes. A [self-contained PC1 cut](reports/9aaz/README.md) can supply its own declarations when the writer and encounter history use the same rate set. If the history names an earlier rate set, supply the original input and ordered edits. A new native cut from a standalone start requires the same original file with `--cpp-model`.

An addition can introduce new centered point types and contact rules involving
a new type. Put the template beside the file that adds it. Existing
transition tables keep their clocks. A newly recorded type starts at
the addition step. The parent transition output interval continues unless
a schedule supplies `transitionWrite`. For an uncoupled reversible rule,
repeat the exact expression with a new on/off rate pair. A zero reverse
rate disables the channel and retires its pending encounters. See the
[136 sequences](reports/9dc/README.md) for ordering and numerical limits.

A fixed population addition may declare a free state change on a new
type alongside its contact rule. For example, this creates three C
particles in P with a free return to U and a contact with A.

```text
start molecules
C : 3 (s~P)
end molecules
start reactions
C(s~P) -> C(s~U)
rate = 1e6
observeLabel = returned
A(s) + C(s~U) -> A(s) + C(s~P)
onRate3Dka = 988.19
sigma = 2
length3Dto2D = 10
observeLabel = extra
end reactions
```

Use `C.mol` with a centered site s and state list `s~U~P`. For this
order, the return observable starts at three because it produces the
first listed state. A shared name uses the first declaration's initial
count. You can also add just a free return to already declared points
in a separate file, then set its rate in a later file. When its label
was first declared by a contact, its initial count stays zero. With a
separate label for the return to the first state, the initial count is
the number of copies. See [the two schedules](reports/9wh/README.md).

To change the contact rate later, copy just the reaction
expression and `onRate3Dka` into a separate reactions block. Soluble
three-dimensional pairs can also use `onRate3Dmacro`. Each explicit
arrow has its own rate. Verify [both directions](reports/9td/README.md)
and [changed layouts](reports/9tf/README.md) separately.

When both planar and soluble types are present, each free conversion
uses its own pair of diffusion coefficients. Bonding rules in a mixed
model still require exactly one planar participant. See the
[addition tests](reports/9tk/README.md) and [rank continuations](reports/9tm/README.md).

## Experimental reversible point pairs

The example below uses two points initially at contact. It exercises native v4 restart. The original rev_3D validation input has 2,000 points and 700,000 iterations. Use PBS for that input.

```bash
exe=target/debug/groove
case_dir=rust/tests/fixtures/pair
work=$(mktemp -d target/pair.XXXXXX)
"$exe" -f "$case_dir/short.inp" -s 123 -c "$case_dir/contact.txt" --until 3 --out "$work/first"
"$exe" -f "$case_dir/short.inp" -r "$work/first/restart.rsdat" --out "$work/continued"
"$exe" -f "$case_dir/short.inp" -s 123 -c "$case_dir/contact.txt" --out "$work/full"
cmp "$work/full/restart.rsdat" "$work/continued/restart.rsdat"
cmp "$work/full/trajectory.xyz" "$case_dir/ordinary-frames.txt"
```

A symmetric example uses a single type and a single site. Run it from the same repository root.

```bash
exe=target/debug/groove
d=rust/tests/fixtures/symmetric
work=$(mktemp -d target/symmetric.XXXXXX)
"$exe" -f "$d/short.inp" -s 123 -c "$d/contact.txt" --until 4 --out "$work/first"
"$exe" -f "$d/short.inp" -r "$work/first/restart.rsdat" --out "$work/rest"
"$exe" -f "$d/short.inp" -s 123 -c "$d/contact.txt" --out "$work/full"
cmp "$work/full/restart.rsdat" "$work/rest/restart.rsdat"
```

- Use one or more reversible rules of the form `A(a) + R(r) <-> A(a!1).R(r!1)` or `A(a) + A(a) <-> A(a!1).A(a!1)` for identical sites. Each type must have one site at COM, positive mass, positive isotropic D and isotropic Dr. Nonzero Dr is supported for soluble points in bulk. The intrinsic onRate3Dka is in nm³/µs, offRatekb in s⁻¹ and sigma in nm. Optional norm1 and norm2 accept [0,0,1], assocAngles accepts five NaNs. bindRadSameCom is inactive because both sites become occupied in a dimer. Declare an explicit state for every site with named states. A type can participate in several rules or diffuse as a spectator. Each unordered combination of types and states must select at most one rule. Each label must identify one change or removal. Several products may invoke that declaration on release. Fixed links are rejected. For recorded point tables, see [serial exchange](reports/9cy/README.md). Retain [native checkpoints](CHECKPOINT_MATRIX.md) for switches and point cases with recorded tables and removal.
- A [contact state change](tests/fixtures/gui/state/convert.inp) uses
  `A(s) + B(s~U) -> A(s) + B(s~P)` with two distinct soluble types.
  Preserve the order and change one site. Both points remain free.
  For the [reversible form](tests/fixtures/gui/state/reverse.inp),
  `offRatekb` supplies the numeric encounter rate for the opposite
  direction. Zero disables it. A change restores the original mass
  center at contact. The next direction may need the previous encounter
  history. Use a native restart. Coupled actions and observables on
  these rules are unsupported. See the [reference differences](reports/9cx/README.md).
- The alternative pair of fields is onRate3DMacro in µM⁻¹ s⁻¹ and offRateMacro in s⁻¹. Always use both macro fields together. For a symmetric pair, the radial calculation doubles the intrinsic on-rate. When using macro rates it instead doubles the macro on-rate before the distinct-type conversion. Supply the original input rates without any manual adjustment. Rust rejects rates at or above the diffusion limit, where a finite intrinsic rate cannot be inferred. Check a complete example with `target/debug/groove -f run_code_tests/BimolecularTest3D/parms3d.inp --check`. Use PBS for its full population.
- `PairKernel3D` uses relative diffusion D equal to the sum of the two diffusivities. The encounter zone ends at `sigma + 3 sqrt(6 D dt)`. A surviving pair carries its previous separation and accumulated density ratio into the next calculation. Leaving the zone or binding drops this history. A probability outside [0,1] fails the step and preserves the previous state.
- Within the pair pass, dissociation is sampled first. Newly released and newly bound points skip diffusion that step. Association moves the endpoints along their connecting line to sigma in proportion to their diffusivities. Existing dimers undergo rigid translation and rotate when rotational diffusion is enabled. On release the first endpoint moves 1e-9 nm along x away from its partner, limited by the wall. Free sites that can react must stay apart by sigma, allowing 1e-10 relative roundoff. Initial placement scans ordered pairs and updates the grid after each relocation. Remaining conflicts after 50 passes fail explicitly.
- Candidates use serial cell and neighbor order. Particle visits follow storage order. Existing dimers draw their displacement at their first member. The public `--contacts` query still sorts by stable ID.
- Each mobile point retries an overlapping proposal up to ten times from its original center. Later mobile partners can be redrawn together. Already visited points and newly formed dimers stay fixed during these retries. A third point can move away from a newly released site. If a compatible free pair still overlaps after the sweep, Rust restores the free centers and cancels any releases that would still expose an overlap. This last check also catches long jumps from outside the candidate zone. It goes beyond the original C++ sweep.
- Bound sites and incompatible types have no general excluded volume. **Thin boxes can diverge from C++ starting on the first step.** In the tested 5 nm box the reference missed a free pair closer than sigma. Rust retains all candidates in radial range across grid layers and enforces separation. The tested 500-step runs do not establish long-run equilibrium or production performance.

### Soluble point pairs in a sphere

Use the bulk rules above with `isSphere = true` and positive `sphereR`. Each contact distance must be smaller than the diameter. Sites are centered, with isotropic translation and optional isotropic rotation of bound pairs. The wall reflects free points and the furthest end of an existing dimer. Association contracts a chord between the two centers. If the small x adjustment on release would cross the wall, the endpoint stays at contact. The model uses the bulk encounter kernel even close to a curved wall. Native v4 restart retains the encounter weights.

The following six-particle comparison requires the restricted neighborhood to match the serial grid. Omit the option consistently for ordinary runs. Even in comparison mode the final overlap check covers all compatible free points.

```bash
exe=target/debug/groove
work=$(mktemp -d target/sphere-pair.XXXXXX)
cp rust/tests/fixtures/pair/*.mol "$work/"
cp rust/tests/fixtures/sphere_pair/many.inp "$work/"
"$exe" -f "$work/many.inp" -c rust/tests/fixtures/sphere_pair/many.txt -s 123 --serial-neighbors --until 5 --out "$work/first"
"$exe" -f "$work/many.inp" -r "$work/first/restart.rsdat" --serial-neighbors --out "$work/last"
"$exe" -f "$work/many.inp" -c rust/tests/fixtures/sphere_pair/many.txt -s 123 --serial-neighbors --out "$work/full"
cmp "$work/full/restart.rsdat" "$work/last/restart.rsdat"
cmp "$work/full/bound_pair_time.dat" rust/tests/fixtures/sphere_pair/many-pairs.txt
```

### Independent points on the lower plane

For one or more independent point types with fixed copy counts, use `isLipid = true`, equal positive x and y diffusion, zero z diffusion and no rotation. The single site must be centered. Internal state changes are supported. Centers stay at z = −Lz/2. Off-plane input, incompatible checkpoints, sources and removal are rejected. Try `target/debug/groove -f rust/tests/fixtures/flat_free/states.inp -s 123 --out planar-run`. The same input works in replicated MPI and local motion mode.

### Independent mixed point populations

In a reflecting box, combine the lower-face types above with centered
bulk point types. Use a fixed population with no links, sources or
removal. Each planar particle must lie at the lower boundary and has
no vertical motion. Bulk particles can move in three dimensions. The
same state rules and checkpoint flags apply regardless of template
order. The following command uses a bulk B template between two planar
types and resumes the serial step 5 checkpoint.

```bash
work=$(mktemp -d)
base=rust/tests/fixtures/flat_many
cp "$base/A.mol" "$base/C.mol" rust/tests/fixtures/point_types/B.mol "$work/"
target/debug/groove -f "$base/states.inp" --template-dir "$work" --import-cpp "$base/mixed-5.txt" --cpp-rng "$base/mixed-5.bin" --export-cpp --out "$work/out"
```

See [mixed independent controls](TESTING.md#independent-bulk-and-planar-points).
For association across the interface use the explicit mixed pair rules below.

### Explicit planar point pairs

The original planar validation example can be checked without allocating its 1,600 particles. Use PBS for the simulation.

```bash
target/debug/groove -f sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_2D/parms2D.inp --check
```

Set isLipid to true, D to [d,d,0] with positive d and Dr to zero for each template. Use one centered site and reversible intrinsic rates. With fixed counts, explicit states support [free or release-triggered changes](reports/9ib/README.md). The center remains on the lower box face at z = −Lz/2, including in centered COM input and native restarts. The surface rate equals the intrinsic on-rate divided by length3Dto2D in nm, which defaults to twice sigma. Identical reactants double this rate. These pairs exclude sources, removal, implicit sites and planar macro rates.

The solver rounds the sum of in-plane diffusivities to the serial table resolution for encounters. It rounds bound surface mobility to the same resolution. The radial cutoff is `sigma + 7 sqrt(D dt)`. The supported interval for `sigma / sqrt(D dt)` is 0.1 through 10,000. The native algorithm computes the sink flux and density in Rust. Numerical differences from C++ can affect individual decisions near a probability threshold. See [TESTING.md](TESTING.md) for the separate mass balance and direct integration comparisons.

The [original planar returns](reports/9jq/README.md) agree on all 16
count sequences, final coordinate files and 112 subsequent generator
states. The C++ reference used cached values and computed 286 additional
values on demand. The timeouts of the original full-table calculation
are still recorded in [#222](https://github.com/LifeWorks/GROOVE/issues/222).

Repeated encounters can give a finite selection threshold above one.
For a live explicit planar point pair, Rust consumes the ordinary random
draw and selects the contact with certainty, as in the serial scan.
Such a contact cannot remain in the next step's survival history.
The native reader rejects impossible survivors. Nonfinite thresholds
and invalid weights still fail. This also applies to live 3D point selection, including mixed
encounters ([#207](reports/9fd/README.md)). The standalone probability
API remains strict. Two supplied point coordinates use the same
relative contact tolerance of 1e−10 as released pairs. Randomly sampled
placements retain the strict comparison ([#206](reports/9fd/README.md)).
See the [step 95 comparison](TESTING.md#planar-point-selection-and-longer-continuation).

### Explicit solution-to-plane pairs

Use `target/debug/groove -f sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_3Dto2D/parms3dto2d.inp --check` for the 3,850-particle example. A mixed bond connects one explicit planar point to one solution point. Both have a single site at the center. Either partner can carry an explicit state for free or release-triggered changes. Use intrinsic rates without a length conversion for this bond.

The same box can include solution pairs and pairs on the lower face.
Each rule uses the geometry of its two endpoints. The
[association counters](reports/9tt/README.md) use the order
`3D`, `3Dto2D`, `2D`. Release leaves them unchanged. A free conversion
does not add a dimer. With multiple bond classes a native v52 file
records the point layout followed by three cumulative totals after
the model identifier. Older single-class layouts are unchanged.
The C++ text format already has three histogram rows. Use
`Simulation::point_association_counts()` for the three totals.

The mixed encounter uses the radial 3D kernel with the three-axis mean relative diffusivity and twice the intrinsic association rate, following the serial half-space convention. Each coordinate contracts in proportion to mobility on that axis. Only the solution particle moves along z during binding. In a bound pair the height stays fixed and the in-plane mobility is the rounded reciprocal sum of drags. After release the solution point can move in three dimensions again. The event table uses `3Dto2D dimers` for this class.

### Competing reversible rules

The partial release fixture uses two different radii, two off-rates and a shared particle type. Each point can bind only once. The encounter search uses the largest cutoff, then checks the applicable rule for each pair. Dissociation samples each product population separately in input order. Within a population the order follows bond formation.

```bash
exe=target/debug/groove
d=rust/tests/fixtures/network
work=$(mktemp -d target/network.XXXXXX)
"$exe" -f "$d/partial.inp" -s 123 -c "$d/partial.txt" --until 3 --out "$work/first"
"$exe" -f "$d/partial.inp" -r "$work/first/restart.rsdat" --out "$work/rest"
"$exe" -f "$d/partial.inp" -s 123 -c "$d/partial.txt" --out "$work/full"
cmp "$work/full/restart.rsdat" "$work/rest/restart.rsdat"
```

### State-dependent release

The original michaelis_menten example uses one state-specific binding rule and a labeled state change. A release can change the state of one partner. That endpoint then stops participating in the original rule. Each state has its own free-count column. Use short segments on the login node. The original file requests 20 million iterations.

```bash
exe=target/debug/groove
d=sample_inputs/VALIDATE_SUITE/michaelis_menten
work=$(mktemp -d target/coupled.XXXXXX)
"$exe" -f "$d/michaelis.inp" -s 123 --until 4 --out "$work/first"
"$exe" -f "$d/michaelis.inp" -r "$work/first/restart.rsdat" --until 10 --out "$work/rest"
"$exe" -f "$d/michaelis.inp" -s 123 --until 10 --out "$work/full"
cmp "$work/full/restart.rsdat" "$work/rest/restart.rsdat"
```

Use intrinsic rates and two distinct reactant patterns. A single point type can supply both partners when its two states differ. For example, `A(ser~P) + A(ser~U)` uses the ordinary association rate. The symmetric factor of two applies only to identical reactant patterns.

Supply `coupledRxnLabel` and a nonnegative `kcat` on the reversible rule. The one-way change can appear before, between or after the binding declarations. It must have the same `rxnLabel`, a nonnegative independent rate and an explicit change of state on one of the original sites. The total release rate is `offRatekb + kcat` and must be finite and positive. The conditional probability of changing state is `kcat / (offRatekb + kcat)`. A release without a change leaves the original states available for later events. Both v3 and v4 store the required states.

[Two partners](reports/9hw/README.md) can use the same change or removal.
Each product has its own release probability and selects its own endpoint.
The independent rate is sampled once per eligible free site. It also
contributes to the observable just once, regardless of the number of
products. Use [these examples](pbs/shared_points.py) for the reaction
order and observables.

With `--serial-neighbors`, point pairs with removal and no births retain
the serial visit order after a tail particle fills a vacancy. Native v47
stores that order separately from the stable IDs in bonds and encounters.
Scheduled XYZ precedes compaction. Final coordinates and serial exports
use the new order. Retain RX1 for ambiguous survivor IDs. A stock
checkpoint can also be read for distinct single-copy survivors in
a different order. The [comparison](reports/9hw/gates.tsv) keeps
stale C++ XYZ counts and missing sphere output visible.

Free state changes use the same [visit order](reports/9id/README.md)
as motion. In a model without births, a removal can be declared before,
between or after a binding and its [state change](reports/9ie/README.md).
At the first step, an untagged serial file may still use the former tail
index in an encounter. The reader can recover one deletion of a known
type with the exact remaining single-copy order. Use RX1 when the
identities cannot be deduced.

Free sites are checked in particle order after release. A matching site consumes a random draw even if the independent rate is zero. A site that changes independently skips motion and binding for the rest of the step. Newly released sites skip the independent change pass. Two labels cannot schedule separate free changes from the same state.

To reproduce a controlled two-point trajectory from the repository root, run

```bash
work=$(mktemp -d)
cp sample_inputs/VALIDATE_SUITE/unimolecular_reverse/A.mol "$work/"
cp rust/tests/fixtures/state_pair/chance.{inp,txt} "$work/"
target/debug/groove -f "$work/chance.inp" -c "$work/chance.txt" -s 123 --until 3 --out "$work/first"
target/debug/groove -f "$work/chance.inp" -r "$work/first/restart.rsdat" --out "$work/rest"
target/debug/groove -f "$work/chance.inp" -c "$work/chance.txt" -s 123 --out "$work/full"
cmp "$work/full/restart.rsdat" "$work/rest/restart.rsdat"
```

With seed 123 the independent change occurs immediately after the split at iteration 3.

### Population changes in point models

A free parent can create a particle without a binding channel. The
[GUI example](tests/fixtures/gui/parent.inp) declares `A(s) -> A(s) + B(s)`
with a first-order `rate` in s⁻¹. Use one centered site per soluble type.
The optional `creationRadius` defaults to 1 nm. The parent and its new
particle skip movement for this step. A parent selected earlier in the
same step is ineligible. Centered independent points can exchange serial
checkpoints with parent creation, sources, removals and one-character
state changes. Keep the native restart to retain exact particle identity
and placement across all splits.
A unique `rxnLabel` names a rule. Use `observeLabel` for a supported
counter and `coupledRxnLabel` for a release action. See the
[GUI and MPI comparisons](reports/9cw/README.md).

The `clock_model` input exercises several pair types, creation and loss. Its original duration is 20 million iterations. Use PBS for longer work. This small example tests restart from the unmodified input.

```bash
exe=target/debug/groove
d=sample_inputs/VALIDATE_SUITE/clock_model
work=$(mktemp -d target/clock.XXXXXX)
"$exe" -f "$d/clock_model.inp" -s 123 --until 5 --out "$work/first"
"$exe" -f "$d/clock_model.inp" -r "$work/first/restart.rsdat" --until 10 --out "$work/rest"
"$exe" -f "$d/clock_model.inp" -s 123 --until 10 --out "$work/full"
cmp "$work/full/restart.rsdat" "$work/rest/restart.rsdat"
```

- Free removal `A(a) -> NULL` samples unbound matching sites before creation. A labeled removal can also be selected on release through `coupledRxnLabel` and `kcat`. Its independent rate still applies to free particles.
- Use `NULL -> A(a)` with a nonnegative `rate` for an independent point source, including a model with binding. A free source runs after dissociation and before contact selection. It places a new particle in the volume without a parent.
- For a free source or sink, `rate = -1` sets the initial copy number of that type as the free monomer target. A sink removes an excess and a source fills a deficit. A bound copy does not count. A surviving partner released on the same step counts towards a source. Other negative rates are invalid. For an example, see the [point cases](reports/9yw/README.md), [serial returns](reports/9zd/README.md) and [owner changes](reports/9zf/README.md).
- A free parent can create a point through `A(a) -> A(a) + B(b)`. For an intact pair, use `A(a!*).R(r!*) -> A(a!*).R(r!*) + B(b)`. Both parent expressions must stay identical across the arrow. A matching binding rule must exist. The lower-ID partner is the anchor.
- Each parent-dependent creation samples a direction uniformly on a sphere with radius `creationRadius` in nm, default 1. Reject outside positions and overlaps of compatible free points. If 1,024 attempts fail the step returns an error and preserves the starting state. A newborn skips motion and further creation until the next step. Free parents skip motion on the birth step. An intact bound parent can still translate.
- For these edits, `observeLabel` adds one for a successful birth and
  subtracts one for removal, including a coupled release. The first
  declaration chooses the initial value. A pair rule starts at zero.
  A creation starts at the initial number of children of that type,
  including births from a bound pair. A removal starts at its original
  type count. A shared label also counts the currently bound pairs.
  See [serial differences and native v38](reports/9de/README.md).
- Native IDs increase with each birth. Compaction retains survivor order and can leave gaps in the IDs. The original C++ executable can reuse removed slots, so trajectories after removal and replacement may differ. The public contacts API and native snapshots report persistent IDs. Use a native restart to preserve the allocation cursor and the contact history. The v3 and v4 readers verify the original and newly created types and resolve both ends of each history by live ID.

## Fixed groups and site distances

The following five-particle example uses a Rust-specific link file. It demonstrates a homodimer, a heterodimer and a singleton. Its links constrain the initial arrangement throughout the run. They do not imply a binding rate, alignment step, equilibrium distribution or dissociation event.

```bash
exe=target/debug/groove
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
- Point-pair queries with at most 128 particles compare each site with earlier sites directly. Larger populations and assemblies rebuild a grid from live coordinates and examine neighboring cells. Both paths include the cutoff boundary and sort by endpoint IDs. Memory for a full report grows with site count plus the number of returned pairs. A cutoff spanning a large system can generate quadratic output. Use PBS for large queries.

### Oriented fixed links in Rust

`Simulation::orient_and_link` joins two free endpoints in separate bulk components. It takes the desired site separation in nm and an `AssociationAngles` value. Each target is optional. Supply theta in [0, π] and signed phi and omega in [−π, π]. The defaults leave all angles unconstrained. A normal used by the solver requires two non-collinear offsets in the corresponding molecule template.

```rust
use nerdss_rs::{AssociationAngles, Endpoint, Model, Simulation};
let model = Model::load("tests/fixtures/rigid/box.inp")?;
let mut sim = Simulation::new(&model, 123)?;
let angles = AssociationAngles {
    theta: [Some(2.3), Some(1.9)],
    phi: [Some(0.35), Some(-0.7)],
    omega: Some(-0.4),
    ..Default::default()
};
sim.orient_and_link([Endpoint::new(0, 0), Endpoint::new(1, 0)], 0.5, angles)?;
assert_eq!(sim.complex_count(), 4);
# Ok::<(), String>(())
```

The operation moves every member of both components, preserves existing links and consumes no random numbers. An invalid axis, inconsistent constraint, occupied endpoint or wall crossing leaves the simulation unchanged. This API applies fixed constraints and does not check overlap with other components. The resulting pose and link are stored in native v2 snapshots. The two-site solver below uses the same rotations with its own event and overlap tests.

## Experimental two-site assembly

```bash
target/debug/groove -f sample_inputs/VALIDATE_SUITE/homoTrimer/parmTri6.inp --check
target/debug/groove -f sample_inputs/VALIDATE_SUITE/closed_homoTrimer/parmTri6.inp --check
target/debug/groove -f sample_inputs/VALIDATE_SUITE/hexamer/parms_phex.inp --check
target/debug/groove -f sample_inputs/VALIDATE_SUITE/hetTrimer/parm_autodiff_hetTri.inp --check
target/debug/groove -f sample_inputs/VALIDATE_SUITE/trimer/parm_autodiff_hetTri.inp --check
target/debug/groove -f sample_inputs/VALIDATE_SUITE/trimer/parm_hetTri.inp --check
```

These examples request up to a billion iterations. Submit simulations through PBS. The measured comparisons cover ten steps.

- Use isotropic 3D types with two sites away from COM and positive mass. A rule within one such type can join complementary sites or the same site on two different molecules with matching active states. Different types can use different site offsets, site indices and diffusion coefficients. Supply onRate3Dka with offRatekb, or onRate3DMacro with offRateMacro or offRatekb. Use positive sigma, two normals and five angles. The optional loopCoopFactor defaults to 1. The parser accepts M_PI and nan. Set overlapSepLimit explicitly. The default scaleMaxDisplace is 100. The optional bindRadSameCom defaults to 1.1.
- The active product sites carry !1. Listing the other site requires it to be free, adding !* requires it to be occupied, and omitting it imposes no condition. Conditional rules for the same unordered endpoints share a product count, geometry and release probability. The first intrinsic off rate sets that probability. Other intrinsic off rates must be within 1% of the first after conversion. A zero first rate requires all zeros. Serial files preserve each value. See the [conditional rate checks](reports/9eh/README.md). Overlapping conditions require identical forward and closure rates. Loop release uses the smallest correction for this product.
- [Two partners](reports/9ja/README.md) can share a catalytic action. For example, let `A(a1~U,a2~U)` and `A(a1~U,a2~P)` bind B at different rates and compete with C. Give both A+B conditions the same release action on a1, including its target, probability and label. The A+C product can have its own release probability. Reversing the order of the endpoints in one condition leaves the selected site unchanged. Changing a2 while bound affects future associations. The existing bond keeps its original product and [can still release](reports/9jb/README.md).
- Set countTransition = true per tracked type. An optional transitionMatrixSize from 1 to 1024 overrides the default of 500. The transition file contains cumulative matrices and lifetimes in seconds. Rows represent destination sizes and columns represent source sizes. Updates follow serial merge and split events. The transitionWrite interval defaults to max(1, floor(nItr / 10)). Each segment also writes its initial and final state. Size overflow stops the step.
- For comparison only, pass `--serial-neighbors` to restrict encounters to adjacent C++ center cells. These cells can be too thin to cover every possible encounter. The default retains all reachable candidates. Use the same option when resuming a comparison run. The option changes the model fingerprint. In single-product two-site boxes it also enables the original random placement check against all destination sites, including same-named sites that cannot react. Supplied coordinates retain the reactive-site overlap check.
- For rigid assemblies, set `checkOverlap = true` on each template whose center participates in the `overlapSepLimit` check. The default is false. Both templates must enable the check for a center pair to cancel a proposed join, including checks against a third component. The flag does not disable site exclusion, wall checks or displacement limits.
- Set `excludeVolumeBound = true` on a bulk assembly rule to preserve its site exclusion when either endpoint is in use. The default is false. An occupied endpoint contributes a zero-probability visit for that rule. It consumes draws without forming a second bond or saving an encounter weight. If both sites are occupied each contributes a visit. Only sites on separate components can trigger a displacement retry. Repeated declarations for one product must agree. A rate-only variant inherits the option when omitted. Surface models still reject the enabled flag.
- A selected encounter that fails the geometry checks consumes its draw. This visit makes no free-motion proposal. The other end can still select the same encounter. Two cancellations in one step are possible. The history for surviving sites includes candidates beyond the failed selection. Use the same solver revision for exact replay across a restart.
- An endpoint can have one partner. Binding rotates all members of two components, then checks walls, center exclusion and maximum displacement. A loop within a component can close without moving it. A failed pose leaves the components separate. Nearby free sites are checked after motion. An overlapping proposal can trigger ten rounds of rigid redraws. If an overlap remains, the step restores particle geometry, links and counters, keeps the advanced random stream and clears encounter weights.
- Distinct-site encounters use the translational mobility of the components plus the rotational contribution at each site's distance from the component center. A loop within bindRadSameCom times sigma uses mean `0.602 * onRate3Dka * loopCoopFactor * timeStep`. Its probability is one minus the exponential of the negative mean. A release that leaves a loop connected is thinned by this probability divided by the mean, with limiting value one at zero.
- Copy numbers report each free site and the bound product separately. The event tables distinguish loop count, failed placements, dimer formation and assembly by size of the smaller component. The native v5 snapshot includes both endpoint IDs and sites, diffusion coefficients, survivor weights, free-site order, bond order and cumulative counters. With transition tracking enabled the solver writes v6. It appends the last event step, per-particle clocks, matrix and lifetime lists in steps for each tracked type. Both formats require matching input and templates.
- The comparison does not cover all orderings or long runs. In a reflecting box with a fixed population of soluble two-site types, both joining groups reflect together before the wall check. Poses that still extend outside the container are rejected. Degenerate poses and wall failures share the span counter. The overlap fallback and group retry order can diverge from C++. Large assemblies currently copy and rebuild component data on binding and release.

## Assemblies with different site counts

```bash
target/debug/groove -f sample_inputs/VALIDATE_SUITE/clathrin/parms_clath_kon1uM.inp --check
```

Each bulk template may have two sites or 3 to 64 sites on a non-collinear 3D body, including spectator sites. It retains the overlap and displacement checks above. The seven-site examples use three binding sites, three spectator sites and a zero-rate exclusion site at COM. Symmetric and distinct-site rules accept paired macroscopic rates. For identical sites, convert twice the macroscopic association rate and halve the result to obtain the per-orientation intrinsic rate. The bulk encounter kernel doubles this intrinsic rate. An explicit offRatekb stays in inverse seconds. A zero-rate center exclusion still requires an intrinsic rate. A center rule requires two copies of the same site with zero on rate and defaults to a 1 nm exclusion radius.

For stateful bulk bodies, write the active state on both sides of the
reaction. For example, `A(c~U,x~P,y~U) + A(q~U) <-> A(c~U!1,x~P,y~U).A(q~U!1)`
checks the free spectator sites x and y on the first molecule. Every
listed condition must match. An independent change on x can enable this
reaction immediately. [9ed](reports/9ed/README.md) tests both endpoint
orders, free changes and catalytic release. Binding to the same site on
identical templates requires matching active states.

A two-site rod and a seven-site body can share one model. The engine uses each endpoint's own template for site coordinates, mobility and orientation. The v7 checkpoint records a separate site permutation of the appropriate length for each body. A signed angle near −π is treated as equivalent to π when the difference is within 1e−8 radians of a full turn. This prevents a spurious shared rotation on rebinding. The `clusterOverlapCheck` switch selects a surface algorithm. Bulk-only runs accept either value and use the same sweep. A virtual carrier with no second physical body also has no pair to separate.

This ten-step example alternates binding and release. The full source input requests 500 million iterations. Run that model only through PBS.

```bash
exe=target/debug/groove
work=$(mktemp -d)
cp sample_inputs/clathrin_invitro_invivo/curved_clathrin_solution/*.mol "$work/"
d=rust/tests/fixtures/mixed_body
cp "$d/cycle.inp" "$work/"
"$exe" -f "$work/cycle.inp" -c "$d/cycle.txt" -s 123 --until 3 --out "$work/first"
"$exe" -f "$work/cycle.inp" -r "$work/first/restart.rsdat" --out "$work/second"
"$exe" -f "$work/cycle.inp" -c "$d/cycle.txt" -s 123 --out "$work/full"
cmp "$work/full/restart.rsdat" "$work/second/restart.rsdat"
```

For a bulk assembly, a listed auxiliary site must be free unless it carries `!*`, in which case it must be occupied. An omitted site can be in either state. Write the same site list in the product and add `!1` to just the active site. The first declaration defines the product geometry. A later conditional variant of the same active pair may supply only rates and inherit the geometry, observation label and loop settings. This includes [two-site bulk partners](reports/9kv/README.md) in either order. Repeat any catalytic rate and coupled action on each branch. Population sampling uses the first off rate. Later rates must match it within 1% and an initial zero requires an exact match. [Selection](reports/9xb/README.md) favors the matching row with the most auxiliary sites. The first row wins a tie. Identical conditions are rejected. Interchangeable endpoints are tested in both orders.

```bash
target/debug/groove -f sample_inputs/clathrin_coat/cooperative_flat_clat.dir/parms.inp --check
```

This sample combines 45 declarations into six bound products and one shared observable. The first condition must supply full geometry. Auxiliary conditions are unavailable for membrane networks.

Use `observeLabel` for reversible point pairs and site networks to count current bonds across rules sharing a label. The output file `observables_time.dat` contains time and one column per label in lexical order. With no labels the writer creates an empty file. The serial writer includes the zero-time row for one label and omits it for multiple labels. A segment starting later includes the current counts at its first sample. Release decrements this count. The cumulative association event count remains unchanged. Native v7 stores the rank of each site per particle in place of the two-site order flag. Released sites move to the end of the free list. Restore checks the permutation and the full right-handed template frame, including unused sites.

On rigid bodies, a free or release-coupled state change with
`observeLabel` adds one to the label on success. If a reversible bond
uses that name too, the output includes the number of those bonds now
present. The first declaration initializes the shared counter.
A switch to the template's first state starts with the initial copy
count when that switch declares the label first. The serial zero-time
row for one label still prints zero. See [the two-site examples](reports/9fu/README.md)
and [the five-edit sequence](reports/9fv/README.md).
Native v44 stores the underlying rigid layout and cumulative
counts. The serial bridge restores shared totals using the live bonds.
On a [stateful whole body](reports/9fy/README.md), creation adds one
and removal subtracts one. If a source or sink first declares the
label, it starts with the initial type count. If a bond declares it
first, the starting value is zero and later totals may be negative.
Use the same label on the source and sink to track the live population.

For a free-point contact that changes one state, `observeLabel` starts
at zero. Each accepted forward event adds one. The reverse direction
of a single `<->` subtracts one, so an initial reverse event yields −1.
Two explicit `->` declarations each add one, even when the names match.
These events create no bonds. The [signed contact checks](reports/9db/README.md)
include both initial directions, shared names and native continuation.
Use the original model and `restart.rsdat` to preserve these counters.
For soluble points with contact changes, `--export-cpp` also writes
the [PC1 record](reports/9rb/README.md) and matching `rng_state`. Keep
the rate files in order on import. For unmarked text with matching
reaction records at several stages, supply `--cpp-stage N`. Use zero
for the original model, one after the first edit, and skip files that
only change the schedule. [Reader comparisons](reports/9re/README.md)
include the three original box files rejected under #402.

In a reflecting box, the catalyst, substrate or both can be centered
points on the lower face. Set `isLipid = true`, use the same positive
diffusion coefficient for x and y, zero for z and zero rotation, and
start the lipid centers at `-Lz/2`. Use an intrinsic `onRate3Dka` with
a positive `sigma`. For two planar participants the surface rate uses
`length3Dto2D`. During a mixed reaction only the soluble partner adjusts
its height. See the [mixed](reports/9sw/README.md) and
[two-lipid](reports/9tb/README.md) restart comparisons. Keep the PC1
record for directional encounter history. An original file can be
rejected for an overlapping free pair or incomplete partner records.

Binding and contact changes can also occur together. Keep the order
of declarations, including reversible entries with zero reverse rate.
The [product number](reports/9rg/README.md) counts binding products.
The reverse number counts all reversible declarations. If binding
products are interleaved, [PB1](reports/9rl/README.md) records the
sequence needed to restore insertion order. Keep any trailing records
with the text and use the matching RNG file. See the [mixed imports](reports/9rm/README.md)
and [C++ restarts](reports/9rn/README.md) for the supported combinations,
six original product overlaps and differences in independent runs.

[Free changes on the same site](reports/9rq/README.md) may precede
or follow the contact. A free declaration uses a forward number. The
product site of a reversible conversion lists the reverse number first.
[9rs](reports/9rs/README.md) and [9rt](reports/9rt/README.md)
cover separate observation labels, including reactions with no bonds.
For a shared label, retain the [PS1 record](reports/9rx/README.md)
in Rust text saves. It stores the free subtotal so that contact changes
and live bonds count exactly once. In [older C++ saves](reports/9ry/README.md),
a single free reaction opposite the contact change can sometimes be
recovered from the population difference. If several splits remain
possible, use the Rust save or record distinct labels from the start.
[Original reader returns](reports/9sa/README.md) include both formats.

### Independent free counts for shared point observables

If a stock file provides only the combined label, use
`--cpp-free-counts counts.tsv` with `--import-cpp` **only when the free
subtotal was recorded independently for that same run and step**.
[9sr](reports/9sr/README.md) uses a second archive with matching
positions, histories, states and GSL. An unmatched rerun cannot supply
this information. Do not estimate the split from the displayed count.

The file is whitespace separated. Include one row per label shared
by a free transition and a contact transition. Use the full printed
total including current bonds. The free column includes only free
events and the shared label's initial contribution. If the first
declaration initializes the label to zero, remove any nonzero
initial value specific to the separate label. For the first
`box-before-1` cut in the [paired tables](reports/9sr/free.tsv), use

```text
step label total free
1 net 2 1
```

The reader checks the step, exact labels, displayed totals, visit
limits and independently inferable counts. The file cannot replace a
PC1 record. It has no run identifier, so a physically possible but
incorrect split may be indistinguishable from a correct observation.
Retain the file alongside the original restart. Native saves and
Rust text exports preserve both counters on subsequent imports.

### Historical inputs with no copy count

The two `parms_kd100_*.inp` examples in the cooperative flat model directory omit the initial population. Use `--inspect` to identify the missing name. Supply its exact case and a positive count with `--legacy-copies`. The following uses 100 for a short test. Select the intended population for a new simulation.

```bash
work=$(mktemp -d)
file=sample_inputs/clathrin_coat/cooperative_flat_clat.dir/parms_kd100_10x.inp
exe=target/debug/groove
"$exe" -f "$file" --inspect
"$exe" -f "$file" --legacy-copies clat=100 --check
"$exe" -f "$file" --legacy-copies clat=100 -s 123 --until 5 --out "$work/before"
"$exe" -f "$file" --legacy-copies clat=100 -r "$work/before/restart.rsdat" --until 10 --out "$work/rest"
"$exe" -f "$file" --legacy-copies clat=100 -s 123 --until 10 --out "$work/full"
cmp "$work/rest/restart.rsdat" "$work/full/restart.rsdat"
```

This mode accepts a single bare template name and reversible bulk multisite rules in a reflecting box. It interprets `onRate` as intrinsic nm³/µs and `offRate` as s⁻¹, following the units in the example directory. Every rule must supply both fields. Existing counts and mixed old and new rate keys are rejected. Repeat the same count on restart. A parameter-only schedule can be used with `-a`. For PBS set `LEGACY_COPIES=clat=100` in addition to INPUT and UNTIL. The original schedule is 500 million iterations.

## Implicit plane

```bash
target/debug/groove -f sample_inputs/VALIDATE_SUITE/implicit_lipid/parms.inp --check
```

The two-site box model supports one finite implicit plane followed by one soluble rod type. The plane template has one upward site, no rotation and equal lateral diffusion. The rod has two opposed sites on the local z axis, isotropic diffusion and faster translation than the plane. The single reversible rule binds the negative leg to the plane. The validated geometry uses two right angles, unconstrained phi angles and omega of π. Supply intrinsic rates. The plane is uniform, with area equal to the product of the box widths. Density times the integrated reaction area must be at most one per step.

The same plane accepts a stateless rigid body with 3 to 64 sites and one attachment rule. Choose a noncollinear shape with the anchor on the negative z axis at the lowest point. Other sites move with the body but do not bind. Free motion permits isotropic rotational diffusion. On capture the entire shape rotates into place. Motion along the plane reflects at the outermost site. The v8 reader validates the full three-dimensional pose including handedness. These extra sites are supported in a box.

Run this short wall case from the repository root after building the debug binary.

```bash
work=$(mktemp -d)
d=rust/tests/fixtures/surface_body
cp "$d"/{M.mol,capture.inp,wall.txt} "$work/"
cp "$d/rotating-2.mol" "$work/A.mol"
target/debug/groove -f "$work/capture.inp" -s 123 -c "$work/wall.txt" --until 1 --out "$work/first"
target/debug/groove -f "$work/capture.inp" -r "$work/first/restart.rsdat" --out "$work/rest"
target/debug/groove -f "$work/capture.inp" -s 123 -c "$work/wall.txt" --out "$work/full"
cmp "$work/full/restart.rsdat" "$work/rest/restart.rsdat"
```

Use `Simulation::surface_bound()` and `surface_free()` for occupancy. Particle IDs, coordinates and explicit graph links exclude the implicit sites. Copy numbers, pair counts and association events include them. The monomer table reports the explicit particles. The legacy table has an additional carrier entry without a column label. V8 stores one occupancy bit per explicit particle, cumulative events and the full random stream. For nonrotating two-site rods, v22 on a sphere and [v43 on a plane](reports/9ey/README.md) append the center and site of the shared carrier. The initial pose matters even at iteration zero because the carrier moves once on step one. Old v8 rods keep the earlier relative-coordinate solver and remain v8 on restart. Start a fresh run to retain the absolute carrier coordinates. Restore checks rod geometry, pose on the surface, available capacity and event totals. Only explicit particles may receive coordinates.

The library type `SurfaceKernel3D` provides the bulk capture area, planar binding probability, dissociation probability, reflection offset and spherical compartment crossing probability. Rates passed to its constructor are intrinsic, before the half-space factor of two. Use nanometers and microseconds except for the off rate in inverse seconds. The compartment calculation takes a radial coordinate with the boundary itself treated as entry. It does not enable compartment input files.

### Planar capture and a symmetric rigid pair

The two copies of `clathrin_pioneer/ffl/parmsffl.inp` describe the same four-site body and implicit carrier. Run a short segment from the repository root with the following commands. The original input requests 50 million iterations. Use PBS for a long run.

```bash
work=$(mktemp -d)
input=sample_inputs/clathrin_pioneer/ffl/parmsffl.inp
target/debug/groove -f "$input" --check
target/debug/groove -f "$input" -s 123 --until 5 --out "$work/start"
target/debug/groove -f "$input" -r "$work/start/restart.rsdat" --until 10 --out "$work/rest"
target/debug/groove -f "$input" -s 123 --until 10 --out "$work/full"
cmp "$work/rest/restart.rsdat" "$work/full/restart.rsdat"
```

Use a reflecting box with `overlapSepLimit`, a single upward carrier site and one stateless mobile type with 3 to 64 sites. The downward anchor is the lowest site. The pair site is perpendicular to the anchor and binds its counterpart on another body. The pair angles are π, π, unconstrained, unconstrained and zero with both normals along positive z. This permits at most one explicit link per body. Declare either product first. Keep the body first within the surface rule. Both products accept paired macro rates or intrinsic rates.

The carrier can rotate around z. Each occupied anchor adds drag and removes one carrier from the available pool. After capture the body can move and spin in the plane. Capturing a dimer moves both members. With `checkOverlap` enabled a capture can fail because of center separation or a site approaching a neighbor within 1 nm, including a nonbinding site. The v10 checkpoint stores the explicit graph, occupancy flags, site order and counters. It checks both the pose of each body and the relative orientation across a bond.

The two example labels `ff` and `fp` count live explicit links and occupied anchors. Sharing a label sums both counts. The short reference cases exercise individual events and restarts. Long-run kinetics and larger networks still require separate validation.

### A rigid partner without a direct anchor

The inputs `sample_inputs/clathrin_pioneer/fel/parmsfel.inp` and `sample_inputs/clathrin_pioneer/parmsfel.inp` each have 13 direct binders and 28 indirect partners. The second partner template differs at one spectator. Resolve the templates next to the chosen input and keep that directory unchanged when restarting.

```bash
work=$(mktemp -d)
input=sample_inputs/clathrin_pioneer/fel/parmsfel.inp
target/debug/groove -f "$input" -s 123 --until 5 --out "$work/start"
target/debug/groove -f "$input" -r "$work/start/restart.rsdat" --until 10 --out "$work/rest"
target/debug/groove -f "$input" -s 123 --until 10 --out "$work/full"
cmp "$work/rest/restart.rsdat" "$work/full/restart.rsdat"
```

The indirect partner can form a symmetric pair, join the directly anchored body or connect two existing pairs. The connector needs both symmetric sites occupied and the complementary tips free. Its final zero-rate rule inherits the earlier geometry and label. Both variants must have the same release rate. A second direct link between the same particles is excluded in these models and in serial neighbor mode. Longer cycles can close without moving the component or counting another component merger. Native bulk assembly retains support for parallel bonds.

For serial exchange see [indirect and axial restarts](#indirect-and-axial-restarts). Only direct captures consume a carrier. Checkpoints for this mixed network use v14, with the same pose and history fields as v10. The event row has 20 bins each for 3D, mixed and planar events, followed by four rejection counters and the history length. Other v10 models retain their original row width. Mobile members inherit planar motion from the component. A join that would tilt an existing anchor is rejected. The short controls do not establish parity for arbitrary multi-anchor projections or the full 50 million iteration schedule.

### A second direct binder with collinear sites

Use the mixed-network commands above with `input=sample_inputs/clathrin_pioneer/fela/parmsfela.inp` for 100 mobile particles. The additional mobile type can attach to the shared plane and link to the indirect partner. Check that the free carrier count plus both kinds of attachments equals the initial carrier count. The axial sites point in either direction along one line. The checkpoint validates each signed distance from the center. A normal along that line is recoverable from the pose. A transverse normal would require an additional roll angle and is rejected.

When two freely moving components in a mixed network join close to a box wall, the solver reflects the combined pose by a common translation. A component that still crosses a wall after the reflection is rejected. This path leaves components with an existing anchor subject to their separate pose checks. These models also use v14 checkpoints.

### Conditional adapter binding

`sample_inputs/clathrin_pioneer/ap2cla/parms.inp` has 18 adapters, six seven-site partners and 10,000 implicit carriers. An adapter needs a carrier to start a link to one of three target sites. An inactive fallback keeps the explicit partner available for exclusion checks. Once a target is occupied, the partner's three leg sites use different association rates. The inactive center site enforces an additional minimum distance. The two attachment types have independent counts.

```sh
input=sample_inputs/clathrin_pioneer/ap2cla/parms.inp
target/debug/groove -f "$input" --check
target/debug/groove -f "$input" -s 123 --serial-neighbors --until 10 --out "$work/adapter"
```

For C++ checkpoint exchange see [conditional adapter restarts](#conditional-adapter-restarts).
Restore with the same input and neighbor mode. Use the supplied ten-step controls for per-step output. The original file requests sparse output. The two-site variant can use a surface cluster sweep in a reflecting box.

### Surface cluster retries

The cluster switch applies to [centered membrane points](reports/9zy/README.md),
[explicit rod localization](reports/9zx/README.md), [competing planar
catalysts](reports/9zw/README.md), the three-type explicit membrane with
a multisite scaffold and the five-site rotating body on an implicit
sphere. Explicit membrane molecules move as real rigid-group members.
A solitary virtual lipid contact has no second physical particle to
redraw. Keep this flag unchanged on restart.
Above 30 contacts the box sweep uses ten substeps and the sphere uses
five. Native spherical overlap decisions use the chord between sites.
With `--serial-neighbors`, two attached partners use the C++ xy projection.
The [comparison](reports/9bm/README.md) includes fresh runs and native
splits for both geometries.

Set `clusterOverlapCheck = true` to enable the sweep. In a box two
attached groups use xy distance. Other contacts use all three axes. At
a conflict, retry movable groups through the conflicting pair in encounter
order. After 100 cluster retries, visit the groups in pair order and allow
up to ten local retries per mobile group. Each retry starts from the
current substep's initial pose. Groups already propagated stay fixed.
The sphere pair sweep uses the chord. An unresolved conflict still
rejects the physical step while retaining the advanced random stream.

The [dense explicit membrane comparison](reports/9bx/README.md)
counts each physical site pair once and retains both directed lists for
proposal order. The implicit three-body control behaves differently.
With `--serial-neighbors` the reference records 32 visits for 16 contacts.
This triggers the smaller substeps. The implicit comparison also includes
virtual surface visits and omits outgoing lists of reacted partners.
Virtual sites have no extra pose or random draw. The native key contains both real particle IDs and both sites. The [threshold study](reports/df3662f93c71/README.md) checks 516 sweeps plus a controlled three-member group at 29 through 32 entries. Other C++ builds may behave differently. Keep the neighbor mode and cluster flag unchanged on restart.

The two-site models under `sample_inputs/clathrin_invitro_invivo/invivo` and the matching macro input under `sample_inputs/clathrin_pioneer/macro` use 251 explicit bodies. Use PBS for these runs and set an explicit stopping iteration.

### Five-type network

The model at `sample_inputs/clathrin_pioneer/test/parmscross.inp` combines the two direct carrier binders from the axial network with the indirect seven-site partner. It has 292 explicit bodies and 10,000 carriers. Use the commands above with the new path. Keep the same directory for all five templates. Its parent directory has a different `ap2.mol` with no `ae` site, so default lookup for the parent input returns an error at line 110. See [selecting a complete template directory](#selecting-a-complete-template-directory) to select the test set explicitly.

For surface products with one common macroscopic release rate, conversion to intrinsic units can give slightly different values for different association rates. The serial population routine uses the first value and requires the others to be within 1% of it. Rust checks this during input validation. Each association retains its own rate and conditions. A conditional adapter rule retains its geometry if followed by an unconditional zero-rate default with different angles. For a later row that supplies only rates, serial conversion uses the initial 1 nm radius before inheriting the product geometry. The encounter itself still uses the product radius. The 500-bin transition matrix is included in the v14 restart. See [five-type serial restarts](#five-type-serial-restarts) for C++ exchange. Use PBS for full populations.

### Two rigid binders and a free linear partner

The three `sample_inputs/clathrin_pioneer/ap2clafcho*/parms.inp` models have two separately rotating binders sharing one finite carrier pool. The optional linear partner has one or four sites competing for the same site on the adapter. Its transverse normal uses the shortest rotation from the template x axis to the observed axis. A projection of zero length at a polar angle of π follows the serial reverse turn. The signed axial distances are checked on restart.

Use the adapter commands above with the matching input. For the original populations use `--serial-neighbors` to reproduce the serial placement order. For a randomly initialized surface network this mode checks the first matching rule for each source site against every destination site in the reference center cutoff. The grid is updated after each redraw. Rust still checks reactive site separation independently. Supplied centers remain fixed. After a release the source free list can change order, while candidate partners for the same site are ordered by template index.

### Catalytic contacts without a persistent bond

For soluble rigid bodies, write the unchanged partner and the converted site on both sides in the same order. For example, `ap2(b2clat) + clat(td1~U) -> ap2(b2clat) + clat(td1~P)` changes one free site. Declare both states in the molecule file. Supply the association rate and contact geometry. An optional `observeLabel` counts conversions. Other sites keep their own reversible reactions. The [bulk case](reports/9aai/README.md) demonstrates why the raw C++ copy table can disagree with the site states in the C++ checkpoint (#126).

A single implicit lipid channel can similarly convert a free lipid without attaching the soluble catalyst. The [spherical example](reports/9aak/README.md) uses an initially unmodified pool. After three visits the count table has 14,997 U, three P and one free A. The XYZ file contains only A. Each native v54 save stores the conversion count. Preserve the original input for native continuation. For a C++ save use the text archive and the generator file from the same step. A separate box control has no completed original trajectory.

### How the reader chooses a surface model

The reader checks the template flags, geometry and contact partners.
It validates the complete set of products and conditional rates for the
chosen model. Changing the number of declarations alone cannot select
another solver. For supported rigid populations, source and removal
declarations can be interleaved with the binding declarations. The order
of the sources determines their draws. Give the geometry before a rate-only
variant of the same product. Changing the text changes the checkpoint
fingerprint even when the resulting simulated motion is identical.
See the [ordering tests](TESTING.md#structural-surface-dispatch).

### Multiple carrier sites on each body

The example files under `sample_inputs/pucadyil`, `sample_inputs/#pucadyil#` and `sample_inputs/clathrin_invitro_invivo/invitro` start with one rigid body. Each can hold up to three carriers. The first attachment orients the body, subsequent contacts add drag, and losing the last attachment returns it to bulk motion. The source creates free bodies and the removal rule acts on free bodies only. Each new body gets a fresh ID. Creation and removal must list all seven sites in template order.

```sh
input=sample_inputs/clathrin_invitro_invivo/invitro/parms.inp
target/debug/groove -f "$input" --check
work=$(mktemp -d)
target/debug/groove -f "$input" -s 123 --until 10 --out "$work/short"
```

For growth from one original body, see [multi-anchor serial exchange](#multi-anchor-serial-restarts). Native v15 stores the occupied sites in attachment order for each body, separately from free-site ranks. Each release uses the rate of that site. The original long runs, turnover in crowded assemblies and large-rate planar capture are experimental. See [the serial comparison notes](TESTING.md#multiple-carrier-sites-and-changing-populations) before using the model for quantitative work.

### Explicit plane with rotating adapters

The two inputs under `sample_inputs/clathrin_coat/flat_clat-ap2-pip2.dir` have 5,000 or 500,000 individual plane points. Each point can connect to a two-site adapter. The adapter's other end can bind a six-site body in solution. Free points stay at the lower face and move in x and y. The internal neighbor index can insert all the plane points before checking any mixed distances because these inputs have no point-to-point reactions.

A new attachment can change the mobility of a surviving pair. For an adapter captured while approaching a free body, v16 stores the previous bulk mobility and weight. The next step uses the previous survival probability and the new mobility to correct the pair density. This can change whether a second bond forms.

```sh
d=sample_inputs/clathrin_coat/flat_clat-ap2-pip2.dir
target/debug/groove -f "$d/parms_clath_ap_pip.inp" --check
target/debug/groove -f "$d/parms.inp" --check
qsub rust/pbs/explicit_scale.pbs
```

Use PBS for both full populations. The scale check runs two steps and repeats the second step after restoring the first. The million-step trajectories have not been validated. The scale check omits the large trajectory and topology files.

### Side arm in a thin box

The four `membrane/kd*/parms.inp` inputs under `sample_inputs/secretion_catalyzed_assembly` use an implicit carrier first in the rule. The negative x arm rolls by π into a downward orientation during capture. The model has one irreversible anchor, four reversible symmetric pairs and a fifth, inactive pair that still excludes overlaps. Version 14 saves the anchor state, free site order and transition statistics. The full 500-bin matrix makes frequent checkpoint writes expensive.

Use PBS for the 200-body controls. Limit the run explicitly. The original horizon is ten billion steps.

```sh
qsub -v INPUT=sample_inputs/secretion_catalyzed_assembly/membrane/kd1/parms.inp,UNTIL=10,SEED=123 rust/pbs/run.pbs
```

For seed 123 the original grid misses two sites in nonadjacent cells
at update 10. Rust enforces the 1 nm exclusion and redraws their poses.
[Serial exchange](#six-site-serial-restarts) accepts the four original
populations through update 9. Rust rejects the overlapping C++ checkpoint
at update 10. Use native checkpoints to preserve the redrawn state.

## Single-site propagation

Both examples under `run_code_tests/PropagationOnSphereTest` support one offset site on a freely rotating particle and an implicit carrier with equal lateral translation. Set both theta angles to π and leave phi and omega unspecified. For the flat geometry the site points downward on capture. Its normal position incorporates the lipid length, the contact distance and the reflecting offset. The distance entering the capture probability is measured to the surface site. The spherical geometry uses the local radial direction. Both support v8 checkpoints.

```bash
d=run_code_tests/PropagationOnSphereTest
target/debug/groove -f "$d/ParticleDiffusionOnFlatMembrane/parms.inp" --check
target/debug/groove -f "$d/SingleParticleBindingToImplicitLipid/parms.inp" --check
```

## Spherical confinement

Use positive `sphereR` in nm in place of the waterBox entry. The radius implies `isSphere = true` when the flag is omitted. The origin is the center. An implicit surface is optional. This example uses independent state changes, saves paired checkpoints and resumes natively.

```bash
exe=target/debug/groove
work=$(mktemp -d target/sphere.XXXXXX)
cp sample_inputs/VALIDATE_SUITE/unimolecular_reverse/A.mol "$work/"
cp rust/tests/fixtures/free_sphere/states.inp "$work/short.inp"
"$exe" -f "$work/short.inp" -s 123 --export-cpp --until 5 --out "$work/first"
"$exe" -f "$work/short.inp" -r "$work/first/restart.rsdat" --out "$work/last"
"$exe" -f "$work/short.inp" -s 123 --out "$work/full"
cmp "$work/full/restart.rsdat" "$work/last/restart.rsdat"
```

Particle centers and all sites must fit within the radius. Random placements, including births, use rejection sampling. The source volume is 4πR³/3. A displacement beyond the wall reflects along the radius of the furthest proposed point. Fixed groups rotate about their mass center and reflect together. Extreme point displacements fold across multiple diameters. An extended object that still fails to fit after 64 reflection attempts stops the run. Keep a recent native checkpoint when testing crowded or very large groups.

Independent models use v2 or v12 native checkpoints. Serial import checks the sphere flag and radius even if a box has identical bounding dimensions. Point export writes the sphere radius and surface area. **The unmodified C++ baseline stopped after initialization for these no-surface spheres.** The [serial comparison](TESTING.md#independent-particles-in-a-sphere) uses a compute-node copy with a conditional lookup. Use native restart for ordinary continuation. Explicit planar templates are unsupported in this geometry.

### Soluble rigid assemblies in a sphere

The bulk assembly rules also accept a spherical container. All template sites count for confinement, including nonreactive sites. A group rotates about its mass center and reflects as one body. By default, a trial join that puts a member outside the sphere is rejected with the span counter. The original bond graph stays intact. With `--serial-neighbors` a soluble pair first tries a [shared translation](reports/9jl/README.md) before the span decision. This mode also reflects changing soluble populations at a [box wall](reports/9jm/README.md). In both modes the proposed sites are checked against other particles even if their centers are outside the separation limit. A contact distance or template span at least as large as the diameter fails validation. Smaller spans still require successful placement.

```bash
exe=target/debug/groove
work=$(mktemp -d target/assembly.XXXXXX)
cp sample_inputs/VALIDATE_SUITE/clathrin/clat.mol "$work/"
cp rust/tests/fixtures/sphere_assembly/seven{.inp,-bounce.txt} "$work/"
"$exe" -f "$work/seven.inp" -s 123 -c "$work/seven-bounce.txt" --until 3 --out "$work/first"
"$exe" -f "$work/seven.inp" -r "$work/first/restart.rsdat" --out "$work/last"
"$exe" -f "$work/seven.inp" -s 123 -c "$work/seven-bounce.txt" --out "$work/full"
cmp "$work/full/restart.rsdat" "$work/last/restart.rsdat"
```

The example starts two seven-site bodies near the wall. A site reaches the wall on step 2 even though both centers would stay inside. The comparison covers small groups and short runs. The serial reference uses the same two job-local guards as the soluble point pair tests. The longer reflection tests check native consistency.

## Spherical container with implicit surface

```bash
target/debug/groove -f sample_inputs/VALIDATE_SUITE/sphere/parms_sphere.inp --check
```

Set isSphere = true with positive sphereR in place of WaterBox. Declare the implicit surface first. For a soluble particle with one offset site, both association angles are π. The box and sphere use the same finite reservoir accounting and v8 layout. The input fingerprint distinguishes their geometries. The Cartesian bounding cube in visualization metadata does not define the reflecting boundary.

Coordinates and initial placements must fit the sphere including the site. Free motion reflects the furthest point against the effective radius. For attachment, the virtual surface partner and soluble leg are aligned and the site is projected onto the sphere. During bound motion the center receives the displacement of its radial projection and the offset follows the new radial direction. Reflection can leave the site slightly inside the nominal radius. Release returns the site to the effective reflecting surface. The validation model requests one million iterations. Use PBS for the original population and long runs.

The two pre-add inputs under `sample_inputs/testAdd/sphere` use nonrotating rods with two opposed sites and an immobile rotational axis on the surface partner. The rod binds through its negative-z template site. Both polar angles are π/2 and omega is π. During capture the virtual partner rotates back to the local inward normal. The binding site is projected onto the wall. The resulting tilt is transported along a great circle and release shifts the whole rod along the site radius. Both ends participate in reflection. For this geometry Rust applies the serial quaternion operations to absolute coordinates and retains the temporary partner's position between steps. Across 64 seeded 1,000-step trajectories, occupancy, event totals, terminal random streams and all printed coordinates matched C++ during both repeated release and sustained binding. This checks six decimal places on the tested seeds. See the [long-run comparison](TESTING.md#long-spherical-trajectories-and-alignment) before using these trajectories.

```bash
target/debug/groove -f sample_inputs/testAdd/sphere/1/parms.inp --check
target/debug/groove -f sample_inputs/testAdd/sphere/parms.inp --check
```

## Membrane localization

```bash
target/debug/groove -f sample_inputs/VALIDATE_SUITE/mem_localization/SmallBox/FastDsol/EL/parms.inp --check
```

For the explicit surface, list two soluble types followed by the planar type. Each soluble template has equal and opposite sites, isotropic translation and zero rotational diffusion. The positive legs bind each other. The negative legs bind upward-facing sites on the plane. Use equal contact radii, right angles, unconstrained phi, omega zero for the soluble pair and π for attachment. Intrinsic rates and paired macroscopic rates are supported.

A component with one or more planar members diffuses laterally. The number of anchored reactants selects the bulk, half-space or planar encounter kernel and the corresponding event class. Optional length3Dto2D is a positive conversion length in nm and defaults to twice sigma. Divide the volume rate by this length for planar encounters, including a second attachment to an implicit surface. Purely bulk motion is independent of the conversion length. At an undefined azimuth the projection uses the clockwise branch. Checkpoint v9 preserves site ranks of different widths, the graph, event totals and the surviving encounter weights. Compare short traces before using new geometries. The explicit family has short-run evidence for the three validation inputs and the equal-mobility case in `sample_inputs/membrane_rev_localization/SmallBox/SlowDsol`. The explicit surface may diffuse as fast as the soluble particles. The shared two-type implicit model requires a slower surface. Rare combinations of reorientation, boundary crossings and multiple competing contacts can diverge from serial C++.

For the implicit form, declare the shared surface first, followed by two or more soluble types. Each rod must have one attachment and at least one soluble partner. Use each distinct pair once and put the surface last in each attachment. The rules may appear in any order. Each rod may list its downward-facing anchor first or last. The copy-number table follows the declared site and rule order, and the bond log uses the corresponding zero-based site indices. Only the rods appear in the trajectory. The first copy-number column after time gives free surface sites. Each attachment consumes one. An attached dimer can occupy two sites. The explicit graph stores the soluble bond. V10 additionally stores the occupancy flags and validates the contact pose and event counts on restore.

```bash
target/debug/groove -f sample_inputs/VALIDATE_SUITE/mem_localization/SmallBox/FastDsol/IL/parms.inp --check
target/debug/groove -f sample_inputs/VALIDATE_SUITE/mem_localization/LargeBox/IL/parms.inp --check
```

The planar capture rate for an already anchored pair uses the finite-density escape relation and the integrated disk flux. The approximation and tested tolerances are in [TESTING.md](TESTING.md). Both original populations remained unbound during the first ten steps at seed 123. Denser probes exercise binding and repeated release. Simultaneous competition, long runs and general reaction networks still require validation.

## Change a native restart schedule

Keep the original input and templates unchanged. Use a separate file with a parameters block to extend a run or change the output cadence. Here the original model stops at step 39. The additional file specifies nItr = 60, which ends at step 59. Intervals follow absolute step numbers.

```bash
work=$(mktemp -d)
cp sample_inputs/VALIDATE_SUITE/unimolecular_reverse/A.mol "$work"
cp rust/tests/fixtures/rng/1-short.inp "$work/base.inp"
cp rust/tests/fixtures/rng/schedule.inp "$work/schedule.inp"
target/debug/groove -f "$work/base.inp" -s 123 --out "$work/first"
target/debug/groove -f "$work/base.inp" -a "$work/schedule.inp" --check
target/debug/groove -f "$work/base.inp" -r "$work/first/restart.rsdat" -a "$work/schedule.inp" --out "$work/second"
cmp "$work/second/rng_state" rust/tests/fixtures/rng/1-rng59.bin
```

A schedule accepts nItr, timeWrite, trajWrite, restartWrite, checkPoint, pdbWrite, bondedComplexWrite, assocDissocWrite and RNGwrite. Existing transition writers accept a new transitionWrite period. A transitionWrite of -1 also requests automatic output. Omitted values use the base model settings. The default random-state cadence follows the active nItr when no checkPoint is set. Set pdbWrite to -1 to disable PDB output. The base fingerprint and snapshot version stay unchanged. On subsequent restarts supply a schedule whose deadline includes the checkpoint. You can change it again without replaying earlier schedules. A timeStep change, a new geometry or additional reactions cannot be applied this way.

The species extension below uses the same `-a` slot. A v11 restart requires the original ordered list of additions. For PBS use `ADD=relative/path/to/schedule.inp` alongside INPUT, RESTART and optional UNTIL with `rust/pbs/run.pbs`.

## Change reversible point pair rates on restart

In a box or sphere with uncoupled single-site point pairs, use `-a` to replace the rates of one or more existing reversible reactions. Copy the original reaction expressions into a reactions block. Spacing may differ. Keep the exact state labels and endpoint order. Other products, including those involving a different state of the same type, keep their original rates. Supply `onRate3Dka` and `offRatekb` together. Bulk 3D pairs also accept `onRate3DMacro` and `offRateMacro` together. [Successive rate files](reports/9cm/README.md) may switch conventions. Use nonnegative rates. Macroscopic association rates must stay below the applicable diffusion limit. The original geometry, diffusion and symmetry determine the conversion. Keep geometry and all other properties in the base file. A parameters block can also set the output schedule.

Run this short example from the repository root after a debug build.

```bash
work=$(mktemp -d)
cp rust/tests/fixtures/pair/{A.mol,R.mol,contact.txt} "$work/"
cp rust/tests/fixtures/rate_restart/pair-release.{inp,add} "$work/"
exe=target/debug/groove
"$exe" -f "$work/pair-release.inp" -c "$work/contact.txt" -s 123 --until 1 --out "$work/before"
"$exe" -f "$work/pair-release.inp" -r "$work/before/restart.rsdat" -a "$work/pair-release.add" --until 5 --out "$work/changed"
"$exe" -f "$work/pair-release.inp" -r "$work/changed/restart.rsdat" -a "$work/pair-release.add" --out "$work/rest"
```

The first restart reads the original v4 checkpoint. Existing bonds retain their partners and use the new off rate. For surviving unbound encounters the first update uses the previous survival probability with the new rate. Supply rate files in chronological order. For example, resume the changed run above with `-a "$work/pair-release.add" -a "$work/second.add"`. Each file replaces only the listed reaction rates. Keep previous files unchanged and repeat the complete list on subsequent restarts. A v13 snapshot identifies the ordered inputs and the rates needed to reconstruct any pending encounter, even if several changes were saved at the same iteration. The original v4 or a v13 from a matching prefix is accepted with the same neighbor mode. The C++ format identifies complete reaction lists, without the native provenance.

For point pairs with existing parent-dependent creation or removal rules
in a box or sphere, copy each complete expression and supply only
`rate` in inverse seconds. Preserve the original parent order, site
patterns and names. For example, when the original file declares both
channels below, this edit pauses births from a bound pair and activates
removal of free RNA points.

```text
start reactions
    A(a!*).R(r!*) -> A(a!*).R(r!*) + RNA(a)
    rate = 0
    RNA(a) -> NULL
    rate = 1e5
end reactions
```

Free parents use the original expression such as
`A(a) -> A(a) + RNA(a)`. The creation radius and counter labels stay
in the original input. A second edit can reopen a channel or change
pair rates in the same file. Use separate files for new species. With
both creation and removal present, retain RX1 in serial exports when
changing the removal probability. Previous steps can have different
survivors even when the final count agrees.

For a reversible point pair or soluble rigid-body pair with an existing
`coupledRxnLabel` and `kcat`, copy the pair expression into a reactions
block and set `kcat` in inverse seconds. Set it alone to preserve the
original association and ordinary dissociation rates, or include both
`onRate3Dka` and `offRatekb` with it. The two release rates must be
nonnegative with a positive sum. The chance of the coupled action on
release is `kcat / (offRatekb + kcat)`. To change an existing free
state transition or free point removal separately, copy its expression
and set `rate`. Leave the labels and geometry in the base input.

Point rate edits and serial exchange preserve the declaration order
even if a free action precedes another pair. A [new partner](reports/9hy/README.md)
can refer to a release action declared in the parent. Its pair
supplies its own `kcat` and `offRatekb`. Keep the free reaction
in the parent and use a separate file for each rate change.
See the [catalytic tests](TESTING.md#catalytic-rate-changes) for
restarts with multiple changes and independent or shared counters.

Parameter-only schedules leave the model identity unchanged. They can precede, separate or follow surface additions. Later parameters replace earlier values for the same key.

For serial imports use the same `-a` together with `--import-cpp` and the matching `--cpp-rng`. The serialized reactions must agree as a set with the original or updated model. On PBS supply INPUT, ADD, IMPORT_CPP and CPP_RNG. The inventory identifies reactions-only files even when their original model is outside the supported runtime.

## Change soluble rigid-body rates on restart

Use the [same paired rate fields](#change-reversible-point-pair-rates-on-restart)
and copy each complete reversible expression including conditions and
endpoint order. This works for fixed soluble assemblies and for a single
soluble template with whole-body creation or removal in a reflecting box
or sphere. Keep coordinates, angles, reaction geometry, labels and sphere
parameters in the original files. For a bulk association with more
than one matching rate, the row with the most required ancillary
sites takes precedence. Ties use the first eligible row. The
[three recorded decisions](reports/9xb/README.md) include a zero
default. Keep a common reverse pool for the product.

For a free state change, a whole-body source or a sink, repeat the
existing one-way reaction expression and supply only `rate`. Use M/s
for a source and inverse seconds for a sink or a state change. For
example, if the input already defines both of these reactions, the
following file pauses creation and resumes switching.

```text
start reactions
    0 -> A(c~U,q~U,x~U)
    rate = 0
    A(x~U) -> A(x~P)
    rate = 1e6
end reactions
```

You can include reversible updates in the same file. A zero rate
keeps the declaration available for a later change. Keep RX1 even if
creation and removal were active in different stages or a population
temporarily reached zero. The [two-stage controls](reports/9hi/README.md)
also cover two free sites on a soluble compartment model.

Supply `-a first -a second` in time order. Repeat the whole list on
subsequent resumes. A zero on rate retires encounters for that condition
immediately. Existing bonds keep their endpoints and use the new off
rate. Reopening a channel does not restore its retired encounters.
An immediate native save with pending encounters uses v39 for a fixed
soluble population without a compartment and v45 for whole-body turnover. Both identify the original
rates. The latter also preserves released pairs and, for a stateful
removal rule, the sampling order. The next step returns to the ordinary
layout (v18 or v24 for turnover). An observed assembly wraps either
layout in v44.

For an imported serial file, keep the BR1 record on Rust exports
after a rate change. It records the writer and contact source. For
turnover also keep the preceding RX1 record with the live IDs. A
C++ writer can drop these fields. If several matching reaction tables
would retain different contacts, specify `--cpp-stage 0` for the original
model, or the number of species and rate files already applied to the
writer. Ignore files containing only schedules when counting. Use
the matching model inputs, neighbor mode and stream. The
[196 controls](reports/9ej/README.md) include an example where a
stop followed by the original rate changes the next bond count.

## Change rates for rods on a finite implicit surface

Use the same complete expressions and rate pairs for models with at
least two soluble rod types. Keep species additions in separate files.
For example, between two additions, change a surface attachment by
passing the following file as another `-a` argument.

```text
start reactions
    A(m) + M(m) <-> A(m!1).M(m!1)
    onRate3Dka = 0
    offRatekb = 1000
end reactions
```

A rate change keeps the current geometry and addition step. The next
update uses the new rates. Zero capture still permits release of an
attached rod. The earlier C++ formula can suppress release in this
case ([#179](https://github.com/LifeWorks/GROOVE/issues/179)).
For a pending encounter v40 preserves the previous rate table. After the
first update the checkpoint returns to v10 or v11. For serial files keep
BR1 for the encounter source and SA1 when the list contains new rods.
The [five-file controls](reports/9en/README.md) include both immediate
and deferred changes.

[Rate-only files](reports/9ep/README.md) can also precede the first
species addition. Supply the original model and the complete ordered
list on every resume. The v8, v22 or v43 checkpoint retains the old occupied
height. Versions 22 and 43 also retain the carrier pose. A later species
addition uses v11 with the appropriate carrier wrapper if enabled.
A zero on rate can stop capture of a two-site rod while an off rate
still releases a held rod. Only use `--serial-add` after introducing
a new surface species. For an original serial file, `--cpp-stage 0`
selects the base model and each rate or species file adds one stage.

For [two captured rods](reports/9eo/README.md) the box join levels
their tips and sets the requested separation. The sphere join places
both outer ends on the sphere. A legacy unmarked box archive can carry
a slightly longer planar contact under #183. After checking the raw
group, the importer corrects this span about the mass center only if
both rods are held, the tips are level, and the implied height difference
fits the capture range. Keep the original files for exact comparisons.

For [spherical](reports/9er/README.md) and [planar](reports/9es/README.md)
rod comparisons using
`--serial-neighbors`, the writer wraps layouts v10, v11 and v40 in v41
or v42. The carrier center and site determine the next capture pose.
Some attached single rods also need the mass center after a wall
reflection. v42 preserves these values. Supply the same comparison
option and the complete original edit list on restart. Native files
created before this change can still resume on their original path.

When a [small surface](reports/9eu/README.md) is full at the start of
a search, the serial rod scan skips carrier trials. If a different rod
takes the last free site during that pass, the pending trials still draw
their variates. The serial writer uses the rounded carrier mobility for
the complex. The reader also accepts complete vectors written with the
earlier template value.

## Cluster checks for rods on a shared implicit surface

Set `clusterOverlapCheck = true` in the parameters block before loading
the model. Keep it unchanged on resume. The [ring controls](reports/9eq/README.md) and [replay](reports/9ew/README.md)
use equal, nonrotating rods with two opposed sites. A cluster above
30 contacts uses five substeps on the sphere or ten in the box. After
100 unsuccessful cluster draws, mobile bodies try pair sweeps. A
remaining exclusion violation rejects the physical step, leaving the
time and random stream advanced.

In the default mode a spherical encounter uses a chord. With
`--serial-neighbors` the encounter uses the central angle times the
mean site radius, the cluster uses xy for two held partners and the
fallback uses the chord. Both modes check final physical separation.
The serial search calculates surface capture probabilities from the
density after release, before the first capture. The default updates
the density after each capture. Both modes enforce available capacity.
Use the same mode after loading a serial archive. The C++ file records
the cluster flag but omits the neighbor policy.

## Add point species on restart

For [axial models](reports/9fo/README.md), new axial particles start
at y = z = 0. To retain separate parallel lines use
`--independent-fibers` on every run with an axial pair rule.
A soluble partner still uses full spatial distance. In
`--serial-neighbors` mode the serial cell width includes stationary
axes in the mean mobility. The ordinary search keeps the entire
axial or planar reaction range.

A fixed population of soluble point pairs in a box may introduce its
[first membrane species](reports/9ty/README.md) in an add file.
Place its template next to the file, set `isLipid = true` and use
equal lateral diffusion and zero normal diffusion. The
[two-batch example](reports/9tz/README.md) adds a free state change,
a mixed bond and then a second membrane type and a planar bond.
It applies independent rate files after the second addition. The
first membrane addition is unavailable for spheres, fiber parents
and models with births or removals.

For a [planar or mixed model](reports/9fn/README.md), added lower-face points start at
`z = -Lz/2` on every trial. For each mixed reaction specify one
planar and one soluble partner. A soluble partner can join an
existing surface point after a third point has recorded it as a
candidate. During the subsequent retry sweep `--serial-neighbors`
uses the projected distance from a mobile planar point to that
newly bound partner, matching [#212](https://github.com/LifeWorks/GROOVE/issues/212).
Ordinary runs keep the full three-dimensional distance.

For single-site bulk point pairs in a reflecting box or [sphere](reports/9fm/README.md), put one or more new species in the add file's molecules block. Supply their .mol files beside that file. The optional reactions block accepts new binding and contact rules. A fixed population may also gain free state changes on an existing or new site. The parameters block can change the output schedule and end iteration. Keep rate replacements in separate files.

Repeat `-a` in chronological order, including earlier changes. A native checkpoint can start at the original model or a saved prefix. No species is added twice. Existing coordinates, IDs, links and pending contacts survive. New particles draw from the resumed Rust stream. The serial bridge also accepts a matching C++ parent with fewer types and its paired RNG file. See [9br](reports/9br/README.md) for the comparison and limitations. The `--serial-add` placement diagnostic applies to surface additions only.

To add [a contact conversion on existing types](reports/9vp/README.md),
include its geometry in a reactions block. For example, to let C
convert B from U to P and let a free B recover, supply

```text
start reactions
    C(s) + B(s~U) -> C(s) + B(s~P)
    onRate3Dka = 988.19
    sigma = 2
    observeLabel = byC
    B(s~P) -> B(s~U)
    rate = 1e6
    observeLabel = recovered
end reactions
```

B must already declare both states. Each free state can have only
one outgoing free change. A free return to U before the next serial
encounter can reuse the previous U contact's survival for that step.
A return to a third state cannot. Save the native or paired serial
checkpoint to [carry the history across restarts](reports/9vt/README.md).
The [stock comparison](reports/9vu/README.md) retains differences
after reactivating a reversible contact on the lower plane.

To add [a binding between two existing point types](reports/9vf/README.md),
use a reactions-only file. Supply the partner sites, any state selectors,
`sigma`, the forward and reverse rates and the rest of the new geometry.
For example, with C and D already declared and each exposing site `r`,

```text
start reactions
    C(r) + D(r) <-> C(r!1).D(r!1)
    onRate3Dka = 988.19
    offRatekb = 99.15
    sigma = 2
end reactions
```

The edit keeps coordinates and issued IDs. If it would bring a
compatible pair of free sites inside its new radius, the edit fails
before continuing. [9vh](reports/9vh/README.md) shows an example.
On serial import the number of product species distinguishes writers
that have the same template list. Use another file for later rate
changes. [9vg](reports/9vg/README.md) covers a soluble point binding
to a selected membrane state and a separate planar binding.

When activating a [track binding](reports/9vj/README.md), the default
mode checks transverse separation across all compatible tracks, even
for partners far apart along x. With `--independent-fibers` nearby
tracks can coexist. Axial binding still requires the same track.
Save those nearby tracks in a native checkpoint after activation.
The serial C++ format cannot distinguish them. An explicit intrinsic
`onRate3Dka = 0` suspends axial or mixed capture while the off rate
still governs existing bonds. A later `-a` can enable capture again.

A stateless parent may have ongoing particle births and removals. Keep these channels in the original file and use fixed counts for the added types. Particle IDs of surviving children and the gaps left by removed particles persist across native restarts. For a serial round trip with gaps, keep the RX1 metadata. The [population tests](reports/9bw/README.md) include free and bound parents.

## Add soluble rigid bodies on restart

In a box or sphere you can add a new binding product between
**two existing templates** during a fixed or changing population. Use a separate
`-a` file with just a reactions block. Include geometry and both rates
on the first declaration of each product. A [new condition](reports/9xr/README.md)
may reuse that geometry in the same file or in a later addition.
The new condition takes effect on the next step. Existing products keep
their original IDs. A [pending encounter](reports/9xt/README.md) retains
the probabilities used to calculate it, including when new copies arrive
in the same batch. To replace an existing rate use a separate
[rate edit](#change-soluble-rigid-body-rates-on-restart).
The [trimer tests](reports/9uv/README.md) include both orders of two
additions. The [contact tests](reports/9ux/README.md) follow the new
bond through release and reactivation.

During [creation and removal](reports/9vb/README.md), the same edit
keeps every live ID and the next available ID. It draws no positions.
An edit introducing [a new competing bond](reports/9vd/README.md)
also preserves cumulative observations and the order of free particles.
Keep the original source and removal rules. Continue to use the same
ordered list of files on later restarts.

For a soluble bulk assembly in a reflecting box or [sphere](reports/9cd/README.md), supply one or more
`-a` files in chronological order. Put each new template beside the file
declaring it. Give each new type a positive count. A [molecules-only
batch](reports/9xo/README.md) can place the copies before you introduce
their binding partners. A batch can also combine new copies with a new
reversible product between two existing types. Keep previous declarations
in their original files and supply each later rate edit in order. A restart
can use the parent or an already expanded prefix. Rust draws new positions
from the resumed random stream.
Each new template can have two to 64 sites under the usual bulk geometry
rules. Free changes introduced by the addition may also act on a
[previously declared site](reports/9la/README.md) of an existing
template. Both states must already be present in the template.
For example, in the first batch add the following after the pair.

```text
A(a2~U) -> A(a2~P)
    rate = 1e10
    observeLabel = gate
```

The new rule starts on the next step. Its free site can switch even
if a different site is bound. A later batch can declare the reverse
direction, and a later rate file can change either rate. Competing
changes from the same state are rejected across files. [Distributed
restarts](reports/9lb/README.md) keep the counters across grid changes.

[The mixed-width controls](reports/9eg/README.md) use a four-site
competitor followed by a seven-site one, with a switch on each type.
[The comparison](reports/9cb/README.md) includes changes of binding
partner after activation and an existing bond across two additions.

A new soluble partner can also [reuse an existing catalytic state
change](reports/9kx/README.md). Keep the original free reaction and
its `rxnLabel` in the parent. In the new pair, set `coupledRxnLabel`
to that name and specify the ordinary off rate and `kcat` separately.
One active endpoint must match the source site and state. Repeat the
action on each conditional variant. A later edit can change the free
rate independently of the pair's catalytic rate. Do not redeclare the
parent's label. [The distributed example](reports/9kz/README.md)
uses the same inputs across changes of grid and rank count.

An addition to a soluble assembly may also introduce whole-body
sources and losses. List every free site once. Use at most one source
and one loss for each template. Distinct templates can share a counter.
Leave transition tables disabled on all types. A loss rule can target
an old type. Bound molecules stay out of its initial monomer pool.
The [box and sphere examples](reports/9kf/README.md) change two
binding rates, add two types, then stop both sources after step 4.

[After turnover](reports/9kh/README.md), an added batch begins at
the next never-issued ID. Empty populations can receive new templates.
The native v48 file identifies the previous layout and every batch
start in file order. For a serial return keep the RX1 record and
its RA1 suffix. Stock output can lose this information. Do not infer
the first new ID from the live count or the largest survivor.
[Distributed additions](reports/9ki/README.md) use NRAM5.

Alternate species files and rate files as needed. A newly added
reaction can be edited by any subsequent rate file. The [five-file
example](reports/9ek/README.md) applies changes immediately or lets
the first new type move before adding the next. An intact partner
can bind as another member dissociates. Wider templates use the same
joint box reflection and external-site exclusion as two-site bodies.

## Add rod types on restart

Start with one or more two-site rod types and a shared implicit membrane
in a reflecting box or sphere. Each [addition](reports/9mb/README.md)
supplies one or more new rod types. Each needs its own downward
attachment and at least one soluble partner, which may appear in the
same batch. Supply the molecules in the desired ID order. New rules
must involve a new type. The group shares a placement step and a
schedule. Keep the same grouping when resuming its checkpoint.
Use equal contact radii, equal rod lengths and mobilities and zero
rotational diffusion. Each .mol belongs beside the file introducing it.
The upper tip can compete for several partners. The opposite tip binds
one membrane site. Intrinsic rates and paired onRate3DMacro and offRateMacro
are supported. Existing products keep their relative order. A schedule
can change nItr or the output intervals in the same file.

```bash
exe=target/debug/groove
work=$(mktemp -d)
cp sample_inputs/testAdd/box/*.mol "$work/"
cp rust/tests/fixtures/add/occupied-before.inp "$work/base.inp"
cp rust/tests/fixtures/add/occupied-after.inp "$work/add.inp"
"$exe" -f "$work/base.inp" -a "$work/add.inp" --check
"$exe" -f "$work/base.inp" -s 123 -c rust/tests/fixtures/add/occupied-before.txt --out "$work/first"
"$exe" -f "$work/base.inp" -r "$work/first/restart.rsdat" -a "$work/add.inp" --out "$work/full"
"$exe" -f "$work/base.inp" -r "$work/first/restart.rsdat" -a "$work/add.inp" --until 15 --out "$work/middle"
"$exe" -f "$work/base.inp" -r "$work/middle/restart.rsdat" -a "$work/add.inp" --out "$work/last"
cmp "$work/full/restart.rsdat" "$work/last/restart.rsdat"
```

A single-type parent supplies v8, v22 or v43. A fresh multi-type parent
supplies v10. Later v11 snapshots also record the latest addition step.
New particles receive fresh IDs. Only new particles move during placement.
Pass the same list of additions on continuation, followed by any new
files. For PBS, set ADD_LIST to a text file containing one path per line.
For example, add C to the B checkpoint above and let it compete for B.

```bash
sed 's/Name    = B/Name    = C/' "$work/B.mol" > "$work/C.mol"
sed -e 's/B : 1/C : 1/' -e 's/B(/C(/g' -e 's/A(a/B(b/g' -e 's/nItr = 21/nItr = 31/' "$work/add.inp" > "$work/second.inp"
"$exe" -f "$work/base.inp" -r "$work/middle/restart.rsdat" -a "$work/add.inp" -a "$work/second.inp" --out "$work/three"
```

For a [serial continuation](reports/9em/README.md), replace `-r`
with `--import-cpp STEP.dat --cpp-rng MATCHING_STATE` and repeat the
full ordered list. The reader restores the original parent or a written
prefix, then applies only the remaining files. Use `--export-cpp` to
write the current model and stream. The SA1 extension stores the
writer fingerprint and the most recent addition step at the end of
implicitLipidsParams. Repeat the same neighbor and placement options.
An external writer can drop SA1. Keep the native checkpoint or original
parent and the addition files when returning to Rust.

For a [serial addition comparison](reports/9me/README.md), select
`--serial-add-current` for the full box interval or `--serial-add`
for the historical reader that places new centers at x = 0. Both
reset the random stream once per file after placing all new types.
This correlates placement and motion. The default advances the stream
through placement. Repeat the selected flag for continuation. The
[batch comparison](reports/9mc/README.md) distinguishes the extra
motion draws of an active diagnostic from a plain C++ reload.

To [resume ordinary motion](reports/9mf/README.md) from a diagnostic
file, supply the original placement option and `--finish-serial-add`
once. This applies any remaining files before switching modes. Then
omit both options on later restarts. Keep the neighbor policy unchanged.

```bash
"$exe" -f "$work/base.inp" -r "$work/first/restart.rsdat" -a "$work/add.inp" --serial-add-current --until 14 --out "$work/diagnostic"
"$exe" -f "$work/base.inp" -r "$work/diagnostic/restart.rsdat" -a "$work/add.inp" --serial-add-current --finish-serial-add --until 16 --out "$work/plain"
"$exe" -f "$work/base.inp" -r "$work/plain/restart.rsdat" -a "$work/add.inp" --out "$work/continued"
```

### Adding rods in a sphere

Use the same commands with a matched pair from `sample_inputs/testAdd/sphere` or its subdirectory `1`. For a short native example run the following after a debug build.

```bash
work=$(mktemp -d)
cp sample_inputs/testAdd/sphere/1/*.mol "$work/"
cp rust/tests/fixtures/sphere_rod/small-capture.inp "$work/base.inp"
cp rust/tests/fixtures/add/sphere-1.inp "$work/add.inp"
target/debug/groove -f "$work/base.inp" -c rust/tests/fixtures/sphere_rod/small-capture.txt -s 123 --out "$work/start"
target/debug/groove -f "$work/base.inp" -a "$work/add.inp" -r "$work/start/restart.rsdat" --out "$work/added"
```

The sphere uses its physical surface area for the shared site density. Rejection sampling checks the center and both ends of every new rod. In the experimental pair geometry, two parallel rods on the surface have their outer sites at opposite ends of a chord of length sigma. A shared rotation about the sphere center moves the pair. The short serial addition traces test occupancy and single-rod transport. They do not establish C++ parity for joined pairs, which have separate geometric and conservation tests. The default disk encounter kernel uses 3D site separation as a local approximation. The [serial comparison](#cluster-checks-for-rods-on-a-shared-implicit-surface) uses an arc.

## Bond event log

Use `assocDissocWrite = true` under parameters to create `assoc_dissoc_time.dat`. The option also works in a parameter-only restart schedule. It accepts true, false, 1 and 0 and defaults to false. Events are written for every completed step regardless of timeWrite. The log starts empty on restart. Concatenate consecutive segment logs in step order.

```bash
work=$(mktemp -d target/events.XXXXXX)
cp rust/tests/fixtures/pair/*.mol "$work/"
cp rust/tests/fixtures/bonded/pair/start.txt "$work/"
sed '/start parameters/a\    assocDissocWrite = true' rust/tests/fixtures/bonded/pair/short.inp > "$work/short.inp"
target/debug/groove -f "$work/short.inp" -s 123 -c "$work/start.txt" --out "$work/out"
head -2 "$work/out/assoc_dissoc_time.dat"
```

Each row starts with the absolute iteration and BOND or BREAK, followed by the two endpoints in reactant order. Each endpoint consists of the molecule name, stable numeric ID and zero-based local site index. For implicit surfaces, index zero is the carrier and explicit particle IDs are shifted up by one. Rust IDs can differ from reused C++ storage indices after removal. Fixed links and rejected events produce no rows.

The serial implicit plane example omits BOND rows for one reactant order. Rust writes both directions. See [the comparison](TESTING.md#bond-event-log) for the counts used to check these rows.

## Bonded complex JSON

Set `bondedComplexWrite = 3` under parameters to write snapshots every third step and at the end of a segment. A restart uses absolute iteration numbers and skips its starting step unless it is also the final step. Omission on fresh input or an explicit -1 disables JSON. A parameter-only addition can enable or disable it for the continuation.

```bash
work=$(mktemp -d)
cp rust/tests/fixtures/pair/*.mol "$work/"
cp rust/tests/fixtures/bonded/pair/{short.inp,start.txt} "$work/"
target/debug/groove -f "$work/short.inp" -c "$work/start.txt" -s 123 --out "$work/out"
cat "$work/out/COMPLEXES/3.json"
```

This writes 3, 6, 9 and 10.json. The array contains one object per connected group of explicitly bonded particles. With no such group it is empty. Single particles attached only to an implicit surface are omitted. Use the zero-based molindex1 and molindex2 in each bond to index names, coords and rotations within its group. Rust orders members by particle ID and aligns the first endpoint with the first reactant. C++ member order can differ. Each physical bond occurs once, even in a loop. Fixed links use a local type named `fixed_i_site_j_site` with the measured distance as sigma and unconstrained angles.

Coordinates are centers in nm shifted by half the box size. Rotate each template offset by the unit quaternion [w,x,y,z] and add that center. A point gets identity. Collinear sites determine one axis, so the writer uses the shortest turn with a deterministic perpendicular axis for a half-turn. Angle entries of null are unconstrained. Use restart.rsdat for continuation, since JSON omits stable IDs and random state.

## Files and restart behavior

| File | Contents |
| --- | --- |
| `copy_numbers_time.dat` | Time in seconds and per-site state counts, in declaration order. Fixed constraints preserve state counts. Dynamic pairs report one free count per type and state followed by one bound product count per reversible rule in declaration order. For a symmetric pair, free + 2 × bound equals the population. |
| `histogram_complexes_time.dat`, `mono_dimer_time.dat` | Components by composition and monomer/dimer counts by type. A homodimer counts once. Histogram row order within a time block can differ from C++. |
| `trajectory.xyz` | Live coordinate row count, iteration line, centers and sites in nm. Labels use up to four characters. |
| `initial_crds.xyz`, `final_coords.xyz` | Segment endpoints with full type names. |
| `system.psf` | Initial segment topology with visualization bonds and current links. It becomes stale if population or links change. |
| `assoc_dissoc_time.dat` | Optional event log of successful changes to explicit bonds and implicit attachments. |
| `COMPLEXES/N.json` | Optional bonded groups, local edges, bond parameters, centers and orientations. |
| `PDB/N.pdb` | Optional frames shifted by half the box, rounded to one decimal. The B-factor column groups component members. |
| `bound_pair_time.dat` | Current bound counts by unordered pair of particle types, followed by cumulative association statistics. Single-site point models have no loops or rejected orientation changes. |
| `event_counters_time.dat` | Time block for each count sample. Once positive, the cumulative number of 3D, 2D or 3Dto2D dimer formations appears below the time. Dissociation leaves the cumulative count unchanged. Fixed links contribute no association events. |
| `event_counter_origin.txt` | Present when the cumulative count starts after iteration zero. Contains the absolute starting iteration. |
| `restart.rsdat` | Most recent complete native checkpoint. |

The input PDB convention follows the C++ coordinate reader. Only ATOM records with COM at columns 13–16 are used. Names occupy columns 18–21 and x, y, z start at columns 31, 39 and 47. Records replace centers in order per type. The solver initializes the full random population before applying the records. A crowded dynamic pair model can fail this initial placement even with complete coordinates. After applying the records, supplied centers stay fixed during placement and only unspecified points can be resampled. Two supplied centers that violate the minimum distance cause an error. Unknown types, excess records and out-of-box sites fail. The output PDB uses a different origin and reduced precision. Use a checkpoint for continuation.

Each segment writes both endpoints once and uses absolute intervals between them. If merging segments, keep the shared boundary once and omit extra off-cadence segment endpoints to reproduce continuous sampling. After interruption use the iteration stored in the checkpoint. Output after that iteration may be incomplete. Retain the original segment and start a new directory.

Independent particles and fixed groups normally write v2. Its first payload line stores the input fingerprint, iteration, particle count, MT19937 cursor, next particle ID and number of fixed links. The 624 RNG words precede particle rows with ID, type, center, site offsets and states. The final rows contain each fixed link once. Restore derives component membership from those links, so omit `--links` on restart. The v1 reader assigns IDs in the saved row order and starts with no links. IDs before v1 import cannot be reconstructed.

### Removal order in independent models

An independent removal rule samples its count from a binomial distribution. It then draws from the original eligible list, retrying duplicates. Births take the last vacant slots first. When unfilled slots remain, particles from the tail move into them. The moved particles join the end of the sampling list. Neither reusing a slot nor relocating a particle reuses a retired ID. An impossible birth aborts before committing the proposed removals and random draws. A zero-intensity source consumes one uniform draw per step.

A v12 checkpoint adds one row to v2 when the sampling order differs from the physical row order. The row is a permutation of all zero-based live slots. The reader checks the full permutation. Ordinary v1 and v2 snapshots load in storage order. These older formats cannot recover a different historical selection order. Exact continuation across sampler changes is not guaranteed. Use the same revision for comparisons. For combined population and state declarations see the [independent records](reports/9dh/README.md) and [rigid population paths](reports/9abd/README.md).

```bash
exe=target/debug/groove
work=$(mktemp -d target/source.XXXXXX)
cp sample_inputs/VALIDATE_SUITE/create_destroy/*.mol "$work/"
cp rust/tests/fixtures/independent/reuse.inp "$work/"
"$exe" -f "$work/reuse.inp" -s 123 --until 3 --out "$work/first"
"$exe" -f "$work/reuse.inp" -r "$work/first/restart.rsdat" --out "$work/last"
"$exe" -f "$work/reuse.inp" -s 123 --out "$work/full"
cmp "$work/full/restart.rsdat" "$work/last/restart.rsdat"
cmp "$work/full/rng_state" "$work/last/rng_state"
```

### Pair model checkpoints

Dynamic point models write v4 and accept v3 and v4. Link rows preserve bond creation order for the dissociation sampler. The public `links()` iterator remains sorted. Older v3 files load in their stored order, but their original creation order cannot be recovered. For exact replay use the same solver revision and toolchain. The v3 payload extends v2 with a row count after the links, then one row per surviving encounter in ascending ID order. Each row holds the two particle IDs, the separation used before diffusion and the accumulated weight. Restore checks population order, free and bound geometry, history keys, distances and weights, then reconstructs the survival probability from the original model. Never append these rows manually to a v2 file.

Version 4 adds the counter origin and cumulative association count after the link count on the first payload line. Read them with `Simulation::association_origin()` and `Simulation::association_count()`. New runs start at zero. A v3 file cannot recover earlier association events. When loading v3, counting starts from zero at the saved iteration. The origin file and subsequent v4 snapshots preserve that boundary. Current pair counts always include surviving links from before the boundary.

The header includes a payload checksum. FNV-1a detects accidental changes. It does not authenticate files. Keep the input and template bytes identical, including comments. Both restartWrite and checkPoint replace the same latest snapshot. Output buffers flush before writing a temporary file and renaming it on the same filesystem. A crash can leave a temporary file. Only use the published snapshot. No guarantee is made for power loss or bitwise agreement across toolchains.

Legacy import targets the serial format at commit 8159fc9. It reads the current iteration, type order, point coordinates and states, checks boundary type, dimensions, sphere radius, time step, diffusion, site identity, population counts and singleton membership. The independent reader requires one unbound site at each center, no empty slots, no observables and a matching reaction class count. The supplied input controls rates, rules, output and end iteration. Independent points do not restore legacy rates, counters or timings. Provide a matching input with a sufficiently large nItr. Select exactly one of `-s SEED` for a fresh random stream or `--cpp-rng FILE` for the corresponding serial GSL state. Native checkpoints always include the current random stream.

### Importing reversible 3D point pairs

Use a rectangular box or sphere, fixed population, single-site points and reversible reactions. Bulk points can have explicit single-character state labels. Keep the original template order, site names, rule order, radii and intrinsic rates. The reader checks both reaction directions, reciprocal sites, complex members, per-product bond order, cumulative 3D counts and the six encounter arrays. It rebuilds probabilities from the previous separation and weight and compares them to serial survival values. Encounters already consumed by capture are discarded. The pair reader supports [single and shared reaction labels](reports/9cf/README.md). The C++ append stream starts after the saved sample and omits the header. This path rejects empty slots, contact-triggered state changes and rigid assemblies. For free or release-triggered state changes with removal, see [9ie](reports/9ie/README.md). For explicit surfaces see the [planar and mixed bridge](#planar-and-mixed-pair-checkpoints).

A label is local to a template. Serial checkpoints also carry global
species indices and a separate product index while a site is bound.
The reader checks each label, both reaction directions and the indexed
bond lists. For two particles of the same type with different labels,
the first reactant in the rule determines which member is stored for
dissociation. Bulk pairs can also couple release to a labeled state
change. The change can precede or follow its binding rule. For fixed
populations it can also appear alongside a contact conversion, as in
[these six declaration orders](reports/9ue/README.md). The bond and
its reverse record identify the same change. Keep the free rate
on the change, and the independent release and catalytic rates on the
binding rule. The contact and release actions use separate channels.
For rate changes keep all earlier files in the same order. For contact conversion with a population edit use the
[combined records](reports/9aaz/README.md), retaining PC1 and RX1
when present. See [the stock comparison](reports/9ue/README.md) for original
copy-number and reverse-direction differences.

To resume a two-particle labeled example from a serial C++ bond, use
the matched fixture files from the repository root.

```bash
case_dir=rust/tests/fixtures/labeled_pair
target/debug/groove -f "$case_dir/short.inp" --import-cpp "$case_dir/bound.txt" \
    --cpp-rng "$case_dir/bound.bin" --out labeled --export-cpp
```

From the repository root, resume a case with four live bonds at step 5. The two bonds of the first product are in reverse particle order. The output starts at iteration 5 and ends at 10.

```bash
cargo build --offline --locked -j1
work=$(mktemp -d)
d=rust/tests/fixtures/serial_pairs
target/debug/groove -f rust/tests/fixtures/network/partial.inp --import-cpp "$d/partial-5.txt" --cpp-rng "$d/partial-5.bin" --out "$work/out"
```

Keep the matching GSL file with its text restart. The stream contains no step identifier. The C++ text contains null bytes in stateless labels and must be copied byte for byte. For subsequent Rust runs use the new restart.rsdat, which includes the complete stream and input fingerprint.

For a spherical container the radius must agree with the input. Points must lie inside the sphere, including both ends of a dimer. The legacy text does not record the neighbor search mode. Use `--serial-neighbors` when reproducing the three-pair sphere control. Its C++ reference required two guards for absent implicit surfaces in a private compute-node build. The stock executable can stop in that geometry.

```bash
work=$(mktemp -d)
cp rust/tests/fixtures/pair/*.mol rust/tests/fixtures/sphere_pair/many.inp "$work/"
d=rust/tests/fixtures/serial_sphere_pairs
target/debug/groove -f "$work/many.inp" --serial-neighbors --import-cpp "$d/many-3.txt" --cpp-rng "$d/many-3.bin" --export-cpp --out "$work/out"
```

### Planar and mixed pair checkpoints

The same switches support fixed populations of explicit point pairs, including [single-site state changes](reports/9ib/README.md), on the lower face of a reflecting box, or one soluble and one planar partner. All rules must have the same dimensionality as the model. The native cumulative dimer count maps to one C++ histogram, so it cannot reconstruct a combination of bulk, mixed and planar reaction totals. The reader checks the number of planar particles, each template and particle flag, the bound group's surface membership, center and mobility, plane confinement, conversion length and the appropriate histogram. Both tests below use a previously captured C++ checkpoint at iteration one.

```bash
work=$(mktemp -d)
for key in plane mixed; do
    dir=rev_2D
    if [ "$key" = mixed ]; then dir=rev_3Dto2D; fi
    mkdir "$work/$key"
    cp "sample_inputs/VALIDATE_SUITE/bimolecular_reversible/$dir/"*.mol "$work/$key/"
    d=rust/tests/fixtures/serial_plane_pairs
    target/debug/groove -f "rust/tests/fixtures/$key/cycle.inp" --template-dir "$work/$key" \
        --import-cpp "$d/$key-1.txt" --cpp-rng "$d/$key-1.bin" --export-cpp --out "$work/$key/suffix"
done
```

Rust reconstructs the previous encounter probability from its own radial solver. For a surviving planar pair it allows an absolute survival difference up to `1e-4` and a stored value between zero and `1 + 1e-6`. The C++ direct integral can become slightly negative near the outer edge of the table. Only the reconstructed probability in [0, 1] is used for subsequent draws.

A serial checkpoint taken on the capture step can also contain the old
encounter for two now-bonded sites. The stored value is one minus the
weighted threshold and can be negative. Rust checks the reciprocal
bond, separation, weight and recomputed value to the same absolute
tolerance before discarding this record. A negative value on an
unbound pair fails validation. Bulk and mixed rates retain the `1e-10` check. A draw very close to the threshold can still change the subsequent trajectory.

### Importing ordered removal pools

For a source and sink model the C++ monomer list determines which live slot corresponds to each draw. Rust validates each list against the particle types. A type with a removal rule needs every live member exactly once. The importer restores the per-type order while keeping unrelated types interleaved. Inputs with holes in the storage array remain unsupported. Serial checkpoints identify particles by their current slots, so imported IDs can differ from the historical IDs assigned by a continuous Rust run. Compare physical coordinates and the random stream after import.

```bash
work=$(mktemp -d target/reuse.XXXXX)
cp sample_inputs/VALIDATE_SUITE/create_destroy/*.mol "$work/"
cp rust/tests/fixtures/independent/reuse.inp "$work/short.inp"
d=rust/tests/fixtures/independent
target/debug/groove -f "$work/short.inp" --import-cpp "$d/reuse-restart3.txt" --cpp-rng "$d/reuse-rng3.bin" --out "$work/out"
target/debug/groove -f "$work/short.inp" -s 123 --out "$work/full"
cmp "$work/out/rng_state" "$work/full/rng_state"
cmp "$work/out/final_coords.xyz" "$work/full/final_coords.xyz"
```

### Continuing a serial GSL stream

This example runs one point from iteration 17 to 39. For C++ checkpoints at a scheduled step, pair RESTARTS/restartN.dat with RESTARTS/rng_stateN. Pair the final DATA/restart.dat with DATA/rng_state from the same run. The binary state has no model identifier, iteration or checksum. A well-formed file from a different step can silently change the trajectory.

```bash
work=$(mktemp -d)
d=rust/tests/fixtures/rng
cp sample_inputs/VALIDATE_SUITE/unimolecular_reverse/A.mol "$work/"
cp "$d/1-short.inp" "$work/short.inp"
target/debug/groove -f "$work/short.inp" --import-cpp "$d/1-restart17.txt" --cpp-rng "$d/1-rng17.bin" --out "$work/out"
cmp "$work/out/RESTARTS/rng_state34" "$d/1-rng34.bin"
cmp "$work/out/rng_state" "$d/1-rng39.bin"
```

Only the little-endian LP64 MT19937 format used on the reference cluster is supported. Each file has 624 unsigned 64-bit words carrying 32 bits each, a 32-bit cursor and four bytes of padding. Set RNGwrite = true to write `rng_state` at segment endpoints and restartWrite intervals, and `RESTARTS/rng_stateN` at checkPoint intervals after the segment start. Both locations are inside the requested output directory. When checkPoint is absent, the numbered interval is max(1, floor(nItr / 10)). Padding is zeroed on export. GSL files are independent of the native checkpoint. For Rust continuation use restart.rsdat alone.

### Independent rigid restarts

The [exchange matrix](SERIAL_EXCHANGE.md) lists the required files and
the reasons to retain an original input or a native checkpoint.
Independent bodies can also have [whole-body sources and sinks](reports/9abd/README.md)
without a binding reaction. List each site exactly once. Site order
in the declaration is independent of the template order. All specified
sink states must match. Newly created bodies start with the declared
states and skip the rest of that step. Preserve RX1 after removals.
The serial header keeps the initial number of bodies while the live
count table and total units change with births and removals. An
[unmarked archive](reports/9abe/README.md) supports unique initial
and displaced identities. Hidden replacement needs the original RX1
record or the native checkpoint.


The independent rigid path supports unlinked 3D bodies with offset sites,
including axial and multi-site templates. Each site can have one-character
ASCII labels and independent one-way changes. Express both directions as
two rules. Each unlabeled site occupies one species index. Keep the input
reaction order and rates unchanged for labeled restarts. Preserve template
order, site order, geometry, diffusion, masses and initial copy counts.
For example, resume the supplied iteration 1 serial file through step 10.

```bash
d=rust/tests/fixtures/rigid
work=$(mktemp -d)
target/debug/groove -f "$d/short.inp" --import-cpp "$d/serial/frame.txt" --cpp-rng "$d/serial/frame.bin" --export-cpp --out "$work/continued"
```

For a labeled example, use `-f "$d/labeled/model.inp"` with the matching
`$d/labeled/frame.txt` and `$d/labeled/frame.bin` and a new output directory.

The reader reconstructs rotated offsets by subtracting the center from
absolute site coordinates. That subtraction can lose low bits, especially
for large coordinates. Prefer native restart.rsdat for exact continuation
or linked bodies. See [test coverage](TESTING.md#independent-rigid-restarts).

### Two-site assembly restarts

Use a fixed population of soluble types in a reflecting box or sphere. Each
type needs two sites. For [stateful models](reports/9bt/README.md), use
single-character state labels and specify the state on the binding site.
The other site can select the rate by state or occupancy. Free sites
can switch while the other site remains bound. The new state can bind
[on the same step](reports/9ca/README.md). A catalytic release can
change the released site via a labeled reaction. Use one binding rule per
state combination for coupled products. A reactive site can have several
possible partners and bind one at a time. Each reversible product
must connect two distinct (type, site) pairs. A product can have
several association rates selected by the other sites. Keep a common
release rate and
`loopCoopFactor` within each product. Monomers, dimers, chains and rings
use the same format. Keep the original geometry, rates, displacement
limit, template order, product order and transition settings. The
example resumes at capture, writes at release and reopens the release
file.

```bash
work=$(mktemp -d)
d=rust/tests/fixtures/serial_assembly
model=rust/tests/fixtures/sites/hexamer-cycle.inp
templates=sample_inputs/VALIDATE_SUITE/hexamer
target/debug/groove -f "$model" --template-dir "$templates" \
    --import-cpp "$d/hexamer-1.txt" --cpp-rng "$d/hexamer-1.bin" --until 2 --export-cpp --out "$work/capture"
target/debug/groove -f "$model" --template-dir "$templates" \
    --import-cpp "$work/capture/restart.dat" --cpp-rng "$work/capture/rng_state" --out "$work/release"
```

The importer restores the sampling order of bonds and free sites and
checks the mobility, pose, reciprocal links, counts and contact records.
For example, resume an open chain at step 4 and close a ring on step 5.

```bash
target/debug/groove -f rust/tests/fixtures/bound_volume/third-false.inp \
    --template-dir sample_inputs/VALIDATE_SUITE/homoTrimer \
    --import-cpp "$d/false-22-4.txt" --cpp-rng "$d/false-22-4.bin" \
    --export-cpp --out "$work/chain"
```

The second join increments the growth bin. Closing a ring within the
same component increases the loop count and leaves the join count at
two. Keep the same `excludeVolumeBound` setting on reload. A free site
on a newly formed dimer may still have a surviving encounter. Rust
retains the previous probability when the relative mobility changes.
If two dimers meet, either or both free ends may carry a monomer's
contribution from the previous update.
This can change seeded paths compared with earlier Rust versions.
The original three-particle tests include two starts with overlapping
free sites. Rust rejects such supplied coordinates. Use the first
completed C++ checkpoint and its matching GSL file for those cases.

For a three-type example, start from the C+B capture at step 1.
C is the first reactant even though B has a lower particle number.
The C++ pair list is separate for each product. Its order affects
which bond gets the next random draw.

```bash
work=$(mktemp -d)
d=rust/tests/fixtures/serial_assembly
target/debug/groove -f rust/tests/fixtures/trimers/intrinsic-cycle.inp \
    --template-dir sample_inputs/VALIDATE_SUITE/hetTrimer --serial-neighbors \
    --import-cpp "$d/cb-1.txt" --cpp-rng "$d/cb-1.bin" \
    --until 2 --export-cpp --out "$work/release"
cmp "$d/cb-next.bin" "$work/release/rng_state"
```

With `countTransition` enabled, the importer restores each type's
matrix, lifetime samples, last update and component clocks. It rejects
seconds that cannot be converted unambiguously to whole steps. Native
checkpoints retain their existing version and store durations in steps.
A small gap error at release can occur in serial coordinates. For free
sites in separate components the reader accepts up to 1e-7 relative
inward drift only with current matching component clocks, a transition
update and recorded lifetime history for that type. The detached group
must have all its tracked clocks set at this step. During a live update
the two components must also be frozen and the two sites must have
belonged to a common component before the split. All other overlaps
keep their usual threshold.

Conditional products distinguish a missing auxiliary site from a
site required to be free or occupied. Preserve rule order on both
sides of the reaction. This example resumes just after A binds B.
The previous A+C encounter used the free rate. Step 2 still needs
that history even though the occupied rate now applies. This applies
to boxes, spheres and mixed site counts. Even with unconditional rates,
a competing join can change mobility without consuming an encounter.
See [9ei](reports/9ei/README.md) for comparisons of the saved distance,
weight and survival probability.

```bash
work=$(mktemp -d)
d=rust/tests/fixtures/serial_assembly
target/debug/groove -f rust/tests/fixtures/trimers/conditional-join.inp \
    --template-dir sample_inputs/VALIDATE_SUITE/trimer --serial-neighbors \
    --import-cpp "$d/conditional-1.txt" --cpp-rng "$d/conditional-1.bin" \
    --until 2 --export-cpp --out "$work/next"
cmp "$d/conditional-next.bin" "$work/next/rng_state"
```

For competing partners, keep the original order of the products.
Here C and B both approach A's first site at step 1. A binds C and
releases it at step 2. The example checks the release coordinates
and the complete GSL stream against the stock run. A particle that
loses a competition still checks its proposed motion against the site
that just bound. This check expires after the step.

```bash
work=$(mktemp -d)
d=rust/tests/fixtures/serial_assembly
target/debug/groove -f rust/tests/fixtures/trimers/shared-cycle.inp \
    --template-dir sample_inputs/VALIDATE_SUITE/hetTrimer --serial-neighbors \
    --import-cpp "$d/shared-both-1.txt" --cpp-rng "$d/shared-both-1.bin" \
    --until 2 --export-cpp --out "$work/next"
cmp "$d/shared-both-next.bin" "$work/next/rng_state"
tail -n +3 "$work/next/final_coords.xyz" | cmp "$d/shared-both-next.txt" -
```

Use `--serial-neighbors` only for comparisons with the original cell
search. It can miss reachable contacts. Keep the same mode across a
native restart. Use native snapshots for identical endpoints, distinct
loop factors within a product, observable labels, conversion reactions,
cluster overlap checks and changing populations. A snapshot written
before the encounter fix cannot restore a contact it already discarded.
See the [conditional restart tests](TESTING.md#conditional-two-site-restarts)
and [competing partner tests](TESTING.md#competing-two-site-partners).

### Single-rule implicit surface restarts

Use the original model, the serial text file and the GSL state from the
same update. For example, the following starts with one attached body
at update 1 in a box. It writes both the native and serial formats and
resumes from the serial pair at update 5.

```bash
d=rust/tests/fixtures/serial_implicit
work=$(mktemp -d)
input=rust/tests/fixtures/implicit/cycle.inp
templates=sample_inputs/VALIDATE_SUITE/implicit_lipid
target/debug/groove -f "$input" --template-dir "$templates" \
    --import-cpp "$d/box-1.txt" --cpp-rng "$d/box-1.bin" --export-cpp --until 5 --out "$work/first"
target/debug/groove -f "$input" --template-dir "$templates" \
    --import-cpp "$work/first/restart.dat" --cpp-rng "$work/first/rng_state" --out "$work/last"
```

The supported model has one implicit template first, one fixed soluble
population, a single reversible capture rule and no state changes.
The carrier in C++ slot zero represents the shared surface. It does
not add a particle to Rust copy counts. An attachment consumes one free
surface site. The importer checks the separate free-site count against
the occupied sites, group records and cumulative capture count.

The v8 box and single-site sphere models rebuild the temporary carrier
on capture. Their serial writer supplies a valid wall pose. Nonrotating
two-site rods retain the carrier in v43 for a plane and v22 for a sphere.
A planar v8 rod still resumes natively with its previous motion path.
Its export uses a replacement pose. Old spherical v8 rods can resume
natively but lack the original carrier coordinates required for export.
For the fixed two-body reaction subset see [implicit dimer restarts](#implicit-dimer-restarts).

**For exact Rust continuation use `restart.rsdat`.** Serial text stores
absolute site coordinates and can lose precision when restoring offsets.
The original C++ program can also move the carrier again on its first
resumed step. Even with its own matched RNG file, resuming in C++ can
change later events. See the [paired comparisons](TESTING.md#single-rule-implicit-surface-restarts).

### Implicit dimer restarts

The v10 model combines soluble dimer products with direct attachment
to a shared finite implicit surface. For equal nonrotating rods the
serial path supports both boxes and spheres. The earlier four-site
example below uses a box.
The serial reader and writer support fixed populations, stateless
sites and at most one anchor per soluble particle. This includes the
two rod types in `mem_localization/SmallBox/FastDsol/IL` and the
rotating four-site body in `clathrin_pioneer/ffl`. The latter uses a
symmetric dimer rule and separate `ff` and `fp` observables.

This example starts at a bound dimer, runs through dissociation and
checks the next printed coordinates and binary GSL state. Run it
from the repository root after `cargo build --locked --offline -j1`.

```bash
d=rust/tests/fixtures/serial_implicit
model=rust/tests/fixtures/surface_pair/cycle.inp
templates=sample_inputs/clathrin_pioneer/ffl
work=$(mktemp -d)/resume
target/debug/groove -f "$model" --template-dir "$templates" --serial-neighbors \
    --import-cpp "$d/cycle-1.txt" --cpp-rng "$d/cycle-1.bin" \
    --until 2 --export-cpp --out "$work"
cmp "$d/cycle-2.bin" "$work/rng_state"
tail -n +3 "$work/final_coords.xyz" | cmp - "$d/cycle-2.xyz.txt"
```

Keep `restart.rsdat` for exact continuation across Rust execution
modes. C++ text stores absolute positions and a temporary carrier
at slot zero. Rust stores offsets, the attachment of each body and
the shared capacity. The writer places the temporary carrier at the
wall before the next projection. C++ can consume different draws on
restart even with its original files. The [comparison report](reports/4e1605fdfe04/README.md)
separates that effect from differences between writers. When a pair
has just attached and has yet to bind, regenerate independently
produced serial files from before `4e1605f` if possible. Older files
can place both binding sites exactly in the same plane and change the
original reader's rotation direction.

### Indirect and axial restarts

Serial exchange also covers the fixed, stateless box networks in
`clathrin_pioneer/fel` and `fela`. The latter adds a second direct
binder with collinear sites. An indirectly attached particle moves
with the component. Only direct attachments use the shared carrier
supply. Each body can have at most one direct anchor. The checkpoint
keeps each product's sampling order, conditional rates, labels, loop
count and all 60 event bins.

This example resumes `carry` at update 5. Update 6 keeps the `ef`
bond and captures the component with one `fp` bond. Free capacity
falls from 6,000 to 5,999. Run from the repository root after
`cargo build --locked --offline -j1`.

```bash
d=rust/tests/fixtures/serial_network
model=rust/tests/fixtures/surface_network/carry.inp
templates=sample_inputs/clathrin_pioneer/fel
work=$(mktemp -d)/resume
target/debug/groove -f "$model" --template-dir "$templates" --serial-neighbors \
    --import-cpp "$d/carry-5.txt" --cpp-rng "$d/carry-5.bin" \
    --until 6 --export-cpp --out "$work"
cmp "$d/carry-6.bin" "$work/rng_state"
tail -n +3 "$work/final_coords.xyz" | cmp - "$d/carry-6.xyz.txt"
```

Use the same input, templates and neighbor setting when resuming
`restart.rsdat`. The example uses `--serial-neighbors` to compare with
the original executable. That setting can omit reachable contacts.
The GSL file carries no step number. Keep each pair together and use
native checkpoints for exact Rust continuation. The
[comparison report](reports/823eb50c694f/README.md) separates the
effects of reloading C++ from those of changing writers.

For multiple anchors on a single body, see the [v15 restrictions](#multi-anchor-serial-restarts).
Use native snapshots for population changes, cluster overlap checks, spherical multi-rule
surfaces and unsupported transition tables.

### Conditional adapter restarts

The fixed `ap2cla` model has one membrane capture rule, three
possible targets on `clat`, six leg products with a shared `leg`
observable, and an inactive center exclusion. The adapter needs
its membrane site occupied before it can bind any target. The
`ap2Mem` and `leg` columns count distinct kinds of bonds. Read the
`'ap2,clat'` column of `bound_pair_time.dat` for the adapter link.

The example resumes just after membrane capture. At update 2 the
adapter binds the first target. The number of `ap2,clat` links goes
from 0 to 1 while `ap2Mem` stays at 1 and `leg` stays at 0.
Run from the repository root after `cargo build --locked --offline -j1`.

```bash
d=rust/tests/fixtures/serial_network
work=$(mktemp -d)/resume
target/debug/groove -f rust/reports/09c49ae179c4/arm1held_2.inp \
    --template-dir sample_inputs/clathrin_pioneer/ap2cla --serial-neighbors \
    --import-cpp "$d/arm1held_2-1.txt" --cpp-rng "$d/arm1held_2-1.bin" \
    --until 2 --export-cpp --out "$work"
cmp "$d/arm1held_2-2.bin" "$work/rng_state"
tail -n +3 "$work/final_coords.xyz" | cmp - "$d/arm1held_2-2.xyz.txt"
```

The serial template retains `transitionMatrixSize = 50` even
with `countTransition = false`. Only the time and section headers
appear in the transition output. Keep the input file and all three
templates together with the matching text and binary checkpoint
pair. Prefer `restart.rsdat` for exact Rust continuation.
The [adapter checks](reports/09c49ae179c4/README.md) use the serial
neighbor order, a reflecting box, fixed counts and stateless sites.
When the model enables a supported transition table or cluster checks,
the saved options must agree with the input. See the [coupled checks](reports/9abc/module.txt).

### Five-type serial restarts

Serial exchange supports the fixed, stateless box model in
`sample_inputs/clathrin_pioneer/test/parmscross.inp`. The two direct
anchors are on `f` and `ap2`. The fifth type, `clat`, can record
component transitions. Both the native v14 checkpoint and the serial
text retain the transition matrix, lifetimes and component clocks.
Use the same five templates on import. A different model with 17
products and a direct anchor on the second soluble type is outside
this exchange path.

One product can have several conditional rates. A common macroscopic
release rate can produce different intrinsic rates after conversion.
The serial writer preserves each reverse row separately. The population
sampler still uses the first rate as in the original program.

For a quick check from the repository root after
`cargo build --locked --offline -j1`, resume just after a `clat`
join. Only two `clat` bodies are present. The small fixture and matching
template use four bins to keep the test lightweight. Keep the original
500 bins for the full model and run it under PBS.

```bash
work=$(mktemp -d)
templates=sample_inputs/clathrin_pioneer/test
cp "$templates"/{p,f,e,ap2}.mol "$work/"
sed 's/transitionMatrixSize = 500/transitionMatrixSize = 4/' "$templates/clat.mol" >"$work/clat.mol"
d=rust/tests/fixtures/serial_cross
target/debug/groove -f rust/reports/ccdd768ba5fc/join12.inp \
    --template-dir "$work" --serial-neighbors \
    --import-cpp "$d/join12-1.txt" --cpp-rng "$d/join12-1.bin" \
    --until 2 --export-cpp --out "$work/resume"
cmp "$d/join12-2.bin" "$work/resume/rng_state"
tail -n +3 "$work/resume/final_coords.xyz" | cmp - "$d/join12-2.xyz.txt"
```

Use the corresponding `restart.dat` and `rng_state` from the same
update for C++ exchange. For exact Rust continuation across modes
use `restart.rsdat` with the same input and neighbor setting. The
[comparison report](reports/ccdd768ba5fc/README.md) documents the
stock reader's RNG behavior and known six-decimal crossings.
`--serial-neighbors` is for comparison with the original program.
It may omit contacts found by the default search.

### Six-site serial restarts

The [thin-box model](#side-arm-in-a-thin-box) supports serial C++ exchange
for one fixed, stateless soluble type and one implicit membrane type.
The serial rule lists the carrier first. Rust retains the internal
soluble-first ordering and the native v14 format. Keep the text checkpoint
and GSL file from the same step together.

From the repository root, after `cargo build --locked --offline -j1`,
resume two particles from just before the first capture. This example
uses a matching four-bin template and checks the next complete GSL
state and every printed coordinate. Keep all 500 bins for the original
models and submit the [full checks](TESTING.md#six-site-serial-restarts)
through PBS.

```bash
work=$(mktemp -d)
templates=sample_inputs/secretion_catalyzed_assembly/membrane/kd1
cp "$templates/l.mol" "$work/"
sed 's/transitionMatrixSize = 500/transitionMatrixSize = 4/' "$templates/s.mol" >"$work/s.mol"
d=rust/tests/fixtures/serial_slab
target/debug/groove -f rust/tests/fixtures/slab/surface3.inp \
    --template-dir "$work" --serial-neighbors \
    --import-cpp "$d/surface3-1.txt" --cpp-rng "$d/surface3-1.bin" \
    --until 2 --export-cpp --out "$work/resume"
cmp "$d/surface3-2.bin" "$work/resume/rng_state"
tail -n +3 "$work/resume/final_coords.xyz" | cmp - "$d/surface3-2.xyz.txt"
```

The original reader can change the random stream even when it reads
its own files. Prefer `restart.rsdat` for exact continuation. The
[comparison report](reports/093438f6446d/README.md) explains the
update 10 exclusion and the separate tests for original and modified
C++ runs. The short controls do not establish long-run agreement.

### Multi-anchor serial restarts

The original `#pucadyil#`, `pucadyil` and `clathrin_invitro_invivo/invitro`
controls use one seven-site body and one implicit carrier type in a
reflecting box. [Multiple initial bodies](reports/9abc/README.md)
can grow without losing the initial count. Up to three different sites
can use the same carrier slot. Preserve attachment order when preparing
a restart. The release loop draws in that order, including for sites
whose release rate is zero. The body is eligible for removal only
when its last carrier has detached.

To reproduce one attachment from a paired C++ checkpoint, build the
debug CLI and run from the repository root.

```bash
cargo build --locked --offline -j1 --bin groove
work=$(mktemp -d)
d=rust/tests/fixtures/serial_anchor
target/debug/groove -f rust/reports/14afba39b3c8/legacy_held1.inp \
    --template-dir 'sample_inputs/#pucadyil#' --serial-neighbors \
    --import-cpp "$d/legacy_held1-1.txt" --cpp-rng "$d/legacy_held1-1.bin" \
    --until 2 --export-cpp --out "$work/resume"
cmp "$d/legacy_held1-2.bin" "$work/resume/rng_state"
tail -n +3 "$work/resume/final_coords.xyz" | cmp - "$d/legacy_held1-2.xyz.txt"
```

Use the original model, templates and rates. Keep the text and GSL files
from the same update together. These models declare creation and removal.
The cluster overlap flag must match the input in both directions.
The [cluster and growth controls](reports/e5cf4c2768ad/README.md)
include a source that grows the system from one body to seven. To
continue through two births from three bodies, use the supplied pair.

```bash
work=$(mktemp -d)
d=rust/tests/fixtures/serial_cluster
target/debug/groove -f rust/reports/e5cf4c2768ad/cluster_growth.inp \
    --template-dir sample_inputs/clathrin_invitro_invivo/invitro --serial-neighbors \
    --import-cpp "$d/cluster_growth-2.txt" --cpp-rng "$d/cluster_growth-2.bin" \
    --until 3 --export-cpp --out "$work/resume"
cmp "$d/cluster_growth-3.bin" "$work/resume/rng_state"
tail -n +3 "$work/resume/final_coords.xyz" | cmp - "$d/cluster_growth-3.xyz.txt"
```

A multi-anchor ring can close without projecting the new bond. If another
edge opens and an unprojected bond survives, Rust writes **native v23**.
It adds a nonempty list of surviving endpoint pairs to the v15 state.
Only real, nonprojected bonds within the loop cutoff qualify. The mark
expires on release or when a new path closes that cycle again. Ordinary multi-anchor snapshots continue to use v15.
Older readers cannot load v23. A [fused-ring regression](reports/16a045d51067/README.md) checks returning to v15 after both loops are restored. Keep these paths native, as C++ exchange
of the extra history has not been validated. See the
[six ring-opening tests](reports/482cb62c75ac/README.md).

Use `restart.rsdat` from the beginning if removals can occur. Native v15
keeps the next unused ID through deletion, compaction, an empty system
and subsequent growth. Rust rejects C++ export once an ID is retired,
even if the population later returns to its initial count. The external
format cannot prove an earlier slot was never reused. Import only a
known history without retirements. After a stock C++ reload, a source
may place new particles at x = 0.

At the extreme intrinsic rate of 10 million, the original C++ integration
tolerance changed attachment times for three of four tested seeds.
Rust matched both tighter-tolerance runs on all four. See the
[rate comparison](TESTING.md#cluster-growth-and-high-rates) before
comparing high-rate trajectories.

For exact replay, use the same solver revision, flags and native checkpoint.
The [v15 release correction](reports/14afba39b3c8/README.md) preserves the
file layout and can change subsequent release decisions. For the two families with cluster checking off, all three writers
agreed when reloaded by C++ in 876 trials. Only 43 C++ reloads reached the
same final random state as uninterrupted C++.

### Explicit plane serial restarts

Rust can read and write serial C++ checkpoints for the stateless v16
box model with a planar point, a two-site adapter and a six-site
soluble partner. The point has its own identity and mass. It consumes
no implicit carrier. Use the original templates, template order and
rates. Pair each text file with the GSL state from the same step.

The following example advances a real C++ step-one archive by one
update. Both the printed coordinates and all 5,000 RNG bytes should
match the original run.

```bash
cargo build --locked --offline -j1 --bin groove
work=$(mktemp -d)
d=rust/tests/fixtures/serial_explicit
target/debug/groove -f rust/reports/6120304655de/small_chain_held.inp \
    --template-dir sample_inputs/clathrin_coat/flat_clat-ap2-pip2.dir \
    --serial-neighbors --import-cpp "$d/small_chain_held.txt" \
    --cpp-rng "$d/small_chain_held-1.bin" --export-cpp --until 2 --out "$work/resume"
cmp "$d/small_chain_held-2.bin" "$work/resume/rng_state"
tail -n +3 "$work/resume/final_coords.xyz" | cmp - "$d/small_chain_held.xyz.txt"
```

The adapter can attach to the plane while its other end retains an
encounter from solution. Rust reconstructs the earlier bulk mobility
and checks the stored survival probability before resuming. The
[38 controls](reports/6120304655de/README.md) use one planar point,
one adapter and one or two soluble bodies. They disable cluster
checking. The [four-type state-switching controls](reports/9wu/archives.tsv)
include both the catalyst and converted archives. The fixed three-type
model retains [zero-copy declarations](reports/9abc/README.md).

The [5,400-particle exchange](reports/df3662f93c71/README.md) uses
5,000 plane points, 300 adapters and 100 soluble bodies. The serial
neighbor option retains candidate order through captures, locks
earlier groups after propagation and draws all six retry components
even for immobile axes. This covers three original checkpoints and
two continuation updates. Use PBS for replay.

For the separate v15 turnover model, keep the exact input bytes and
`--serial-neighbors` when replaying the archived events. A multi-anchor
bond can join different legs. The reader checks each actual endpoint
and reconstructs the two normals from the template. Use the updated
reader if an older build rejected a valid linked body during restore.

### Exporting a serial restart

See the [per-file exchange results](reports/9df5cf2ce0dd/exchange.tsv)
for tested fixed multisite (v7), explicit rod and point (v9), and
implicit dual-binder and adapter (v14) models. The version numbers refer
to the native Rust source state. The C++ pair is still text and GSL.
Use the corrected serial reader for implicit carriers on plain restarts
after step zero. Older readers may consume extra random numbers
([#9](https://github.com/LifeWorks/GROOVE/issues/9)).

The [additional controls](reports/567d38852001/exchange.tsv) cover
both v4 clock inputs, the v19 stateful plane, v20 dual source and v21
sphere. They compare step 1 → 2 with serial neighbor order and seed 123.
The native format remains the preferred way to retain all model history.

For nonempty single-template bulk turnover (v18), use the serial C++
driver at `e70069b` or later for both directions. For [multiple rigid
types](reports/9jk/README.md) use `fe897a4` or later. C++ needs a
tagged file to preserve the IDs. For [different templates](reports/9jt/README.md),
use `c242304` or later for [stable order](reports/9jx/README.md) when a
body retires. On tagged rigid restarts C++ appends newborns after the
survivors before assigning motion. Untagged trajectories can still
differ after the first reuse of a vacant slot. An `RX1` suffix on
`implicitLipidsParams` records a checksum, iteration, next unused ID,
live IDs in slot order and pairs released during this update with their
site indices. External IDs remain unique after compaction.
Keep the suffix intact and use the matching `rng_state`. Older C++ writers
can discard the suffix. Missing IDs and release history cannot be
recovered reliably from dense indices alone. Rust also writes RX1 for
point pairs with sources or sinks and independent point removals.
[Independent point exchange](reports/9cy/README.md) uses slot order,
including nonmonotonic IDs from moving the last particle into an empty
slot. When needed, an optional `RO1` count and permutation at the end
of the RX1 record preserves the global sampling order. The serial driver
from e72f9ea propagates this information when it is supplied on input.
Use the same model without add-on input. Existing files lacking IDs
begin a new dense ID sequence on independent import. The v15 restriction still applies.

Use `--export-cpp` for any of these models.

- [Single-rule implicit surfaces](#single-rule-implicit-surface-restarts), [fixed implicit dimers](#implicit-dimer-restarts) and selected v14 networks with complete association counters, including [indirect and axial partners](#indirect-and-axial-restarts), [conditional adapters](#conditional-adapter-restarts), [five-type assemblies](#five-type-serial-restarts) and [six-site side anchors](#six-site-serial-restarts).
- [Spherical v17 compartments](#spherical-compartment-inside-a-box) with separate same-side products. The legacy reader needs additional model data as explained below.
- [Explicit planar assemblies](#explicit-plane-serial-restarts) in a box, including supported state changes.
- [Multi-anchor v15 models](#multi-anchor-serial-restarts) with matching cluster settings, no retired IDs and no unresolved ring-opening history.
- [Two-site assemblies](#two-site-assembly-restarts) with a fixed population and two sites per type in a box, including competing partners and conditional association rates.
- A nonempty fixed population of unlinked single-site points in a box or sphere. Multiple types can have one-character state labels and independent state changes, or no reactions at all. A site without states still occupies one species number. The planar case allows multiple types with distinct in-plane diffusion constants and may include independent points in solution.
- [Independent rigid bodies](#independent-rigid-restarts) with fixed populations or supported whole-body edits.
- Independent centered point sources and sinks in a box or sphere, including one-character states.
- [Reversible 3D point pairs](#importing-reversible-3d-point-pairs) and [planar or mixed pairs](#planar-and-mixed-pair-checkpoints) with a complete counter history. A v3 restart lacks earlier association counts. The C++ counter is a signed 32-bit integer. Each product keeps its own bond sampling order. Interleaving between distinct products is lost, so native snapshot bytes can differ even with identical trajectories.

From the repository root, export the reversible pair example and continue from iteration 5.

```bash
work=$(mktemp -d)
d=rust/tests/fixtures/network
target/debug/groove -f "$d/partial.inp" -s 123 -c "$d/partial.txt" --export-cpp --out "$work/out"
target/debug/groove -f "$d/partial.inp" --import-cpp "$work/out/RESTARTS/restart5.dat" --cpp-rng "$work/out/RESTARTS/rng_state5" --out "$work/back"
cmp "$work/out/restart.rsdat" "$work/back/restart.rsdat"
```

The final output directory gets `restart.dat` and its matching `rng_state` even if RNGwrite is disabled. Export also writes `RESTARTS/restartN.dat` and `RESTARTS/rng_stateN` on each checkPoint iteration after the starting step, using the same default interval as RNGwrite. Allow space for one text checkpoint and 5,000 bytes per interval. After an interruption use the latest complete numbered pair. Ignore temporary files and orphan streams. Rename the matched pair to restart.dat and rng_state when staging it for C++. For native continuation use `restart.rsdat`. For serial C++ continuation copy both legacy files into a new working directory and run `nerdss -r restart.dat -s 123` there on a compute node. Keep the pair together. The grid is rebuilt on load and some unused metadata may differ from serial output.

```bash
work=$(mktemp -d target/roundtrip.XXXXXX)
cp sample_inputs/VALIDATE_SUITE/unimolecular_reverse/A.mol "$work"
cp rust/tests/fixtures/rng/1-short.inp "$work/short.inp"
target/debug/groove -f "$work/short.inp" -s 123 --until 17 --out "$work/first" --export-cpp
target/debug/groove -f "$work/short.inp" --import-cpp "$work/first/restart.dat" --cpp-rng "$work/first/rng_state" --out "$work/second"
cmp "$work/second/rng_state" rust/tests/fixtures/rng/1-rng39.bin
```

### Exporting sources and sinks

For independent centered points the text checkpoint contains current per-type counts, the original rule order and rates, source radii and the live monomer lists in sampling order. The C++ format uses a null byte for the empty state label. Keep the files byte intact. Rust writes the live particle and coordinate counts. After slot reuse, the original serial writer can retain old counts in its header.

Spherical source and removal checkpoints require a C++ reader that skips
the implicit-surface lookup when that surface is absent. See the
[guarded reference procedure](TESTING.md#independent-particles-in-a-sphere).
The Rust reader does not require a C++ installation. Rust exports
`numTotalUnits` from actual live slots after compaction. For independent
models, a positive explicit `transitionWrite` produces the sampled time
and section headings even when no template requests a transition matrix.

The serial driver beginning at `a4b71da` restores the box placement bounds after restart. Binaries with [#4](https://github.com/LifeWorks/GROOVE/issues/4) place all newborns at x = 0 after a restart. For continuous uniform source placement, resume with Rust. The following command checks a Rust-written C++ checkpoint and matching GSL state against the uninterrupted run.

```bash
work=$(mktemp -d target/population.XXXXXX)
cp sample_inputs/VALIDATE_SUITE/create_destroy/*.mol "$work/"
cp rust/tests/fixtures/independent/reuse.inp "$work/short.inp"
target/debug/groove -f "$work/short.inp" -s 123 --export-cpp --out "$work/full"
d="$work/full/RESTARTS"
target/debug/groove -f "$work/short.inp" --import-cpp "$d/restart3.dat" --cpp-rng "$d/rng_state3" --export-cpp --out "$work/out"
cmp "$work/full/final_coords.xyz" "$work/out/final_coords.xyz"
cmp "$work/full/rng_state" "$work/out/rng_state"
```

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

Use `EXPORT_CPP=1` with run.pbs to export checkpoints from a supported independent point run. To resume a serial checkpoint supply `IMPORT_CPP` and `CPP_RNG` together with INPUT. Omit SEED, RESTART, LINKS and COORDINATES. ADD can supply a supported rate change. Both checkpoint paths must refer to the same iteration. The following example uses a completed export regression job ID.

```bash
d=target/pbs/311722.bcm11/1
qsub -v INPUT="$d/short.inp",IMPORT_CPP="$d/out/RESTARTS/restart17.dat",CPP_RNG="$d/out/RESTARTS/rng_state17",EXPORT_CPP=1,UNTIL=39 rust/pbs/run.pbs
```

These are independent jobs. The reference script also builds Rust in release mode and runs the paired 24-seed comparison. It needs Python 3, GSL and /usr/bin/time. Use `validation.pbs` for the routine suite against the checked-in references. For fresh population traces, run [the population comparison](TESTING.md#population-and-symmetric-pair-references) after the reference job finishes. Submit only the ones needed. The run script uses a single CPU, 4 GB and a one-hour wall limit by default. Adjust resources with qsub for the actual workload. New jobs can also use `LINKS` and `COORDINATES` for initial geometry. Omit both on restart. For a continuation supply `RESTART=target/pbs/JOBID/DATA/restart.rsdat` instead of SEED and raise UNTIL. Set restartWrite in the original input to fit the expected interruption window. An omitted UNTIL runs to the input's last iteration. Inspect job.log for exit=0 and warnings. Preserve important results outside target before using cargo clean. Routine tests use only checked-in inputs and compact reference records.

See [TESTING.md](TESTING.md) for reproduction and acceptance criteria.

### Spherical compartment inside a box

`sample_inputs/compartment/clath_compartment.inp` uses two labels for the same rigid body. In this sample the exterior template comes first and the interior
template second. Specify exactly one of `outsideCompartment = true`
or `insideCompartment = true` on each template. Declaration order
does not determine the side. Each reversible transfer connects an
exterior template on the left to an interior template on the right.
The two templates can have different site names, lengths, masses
and mobilities. For example, `A(x) + compartment() <-> B(y) + compartment()`
can connect a single site x to the second site on B. Each direction uses
the source site and its template's mobility. After passage the particle
takes the destination geometry and free sites. See the [original cuts](reports/9yt/README.md)
and [MPI trajectory](reports/9yu/README.md). A template may belong to
only one such pair or stay on its side as a resident. Transfer rules can appear anywhere in the reaction block.
The [six-type input](tests/fixtures/compartment/partners/model.inp)
uses A and B at x, C and D at q and resident partners I and O. It
binds BI inside and AO outside. For fresh inputs with residents use
Rust. [#335](https://github.com/LifeWorks/GROOVE/issues/335) tracks
the original reader's handling of the side flags. The [serial IDs](reports/9fr/README.md) follow declaration order. Other reactions can form bonds between two interior or two exterior molecules. Cross-wall bonds are rejected. Exterior groups reflect together using the deepest center. If the resulting pose violates either boundary, the whole group keeps its previous pose. See the [exterior controls](reports/9bn/README.md). Motion of each interior complex reflects as a group. Exterior particles reflect at the box and their centers stay outside the compartment until an entry succeeds. The compartment radius must be smaller than every box half-width. The name field for supplied COM coordinates is four characters wide.

Initialization rejects centers on the wrong side before sampling an orientation. A site can extend across the boundary. The transfer calculation uses the site's distance to the boundary, including rotational diffusion, and the side of the center. Both transfer rates are intrinsic in nm³/µs, including the reverse field named `offRatekb`. Only a free monomer can change label. The new center mirrors the previous radial distance through the boundary. Rust keeps the particle ID, resets the orientation to the destination template and skips further movement on that step. Native v17 snapshots validate each slot against its original type or its own transfer partner, together with the center, total population and pose.

For an active state, specify both endpoints, for example
`A(x~P) + compartment() <-> B(x~P) + compartment()`. The source
must match before a trial. State indices belong to each template.

A soluble source samples the volume of the declared side in nm³.
A sink removes eligible free monomers. On these compartment inputs,
`rate = -1` on a source fills a free deficit relative to its input
count. On a sink it removes excess free copies. A rate of zero
disables the channel. A passage conserves the total and can create
a deficit or excess for the next step. See the [balance check](reports/9yh/README.md),
the [one- and four-owner example](reports/9yl/README.md) and the
[stable ID comparison](reports/9yo/README.md). The original source-only
case can overproduce when the template has no sink (#483).
Keep both TX1 and RX1 in a serial return from a changing population.
Use the original input and any ordered rate edits with the archive
to recover the same writer identity.

[Multiple free monomers](reports/9je/README.md) can enter or leave
in one step, including simultaneous transfers in opposite directions.
Each keeps its own ID. Other molecules on the same side can form bonds
during that step. Track individual labels in the trajectory to detect
exchanges that leave the population count unchanged.

Restarting the [six-type input](tests/fixtures/compartment/partners/model.inp)
with `-a residents.add -a passage.add` adds J and T and then F and E.
Keep their `.mol` files beside the respective addition. A new binding
must connect particles on the same side. It can also join [existing
types](reports/9un/README.md). Supply both rates, `sigma`, normals,
angles and other geometry as for the original input. To change rates
of a previous product, use a separate rate edit. See the
[serial](reports/9uo/README.md) and [MPI](reports/9up/README.md)
examples with new CO and DI bonds.
A new transfer can connect two unpaired residents, introduce
one opposite-side template, or introduce both templates together.
For example, to connect the original exterior O and interior I, use
a reaction-only addition with the matching site and both rates.

```text
start reactions
    O(x) + compartment() <-> I(x) + compartment()
    onRate3Dka = 1e7
    offRatekb = 1e7
    sigma = 0.8
end reactions
```

Omit `sigma` for subsequent rate changes. See the
[resident histories](reports/9uk/README.md) and the
[distributed continuations](reports/9ul/README.md).
A template may start with zero copies. The new IDs follow
the original IDs in file order. Each transfer appends two directions
to TX1 in reaction order. Keep the same sequence on later restarts,
including rate files between additions. To pause only the new route,
append `-a third_stop.add` on the next restart. See [9ny](reports/9ny/README.md)
and [9ob](reports/9ob/README.md) for tests in both directions.
The [contact cases](reports/9of/README.md) show both new residents
binding and releasing after the addition.

At a native restart, supply one `-a` file per [rate change](reports/9hf/README.md).
Keep the original reaction expressions. Set both rates on the
transmission rule and update the same-side reversible rates as needed.
A zero association rate discards the pending encounters for that rule.
An existing bond can still dissociate. Native v46 saves earlier encounter
rates through successive edits at the same step. After advancing, the
usual v17 format suffices. When importing a serial file without stage
metadata, use `--cpp-stage 0` for the original rates if several
prefixes match. Serial exports retain TX1 at the end of the geometry
line and store BR1 on the cutoff line.

When a bond separates two components, the first moves by 10⁻⁹ nm along
x, away from the other site, following the serial release rule. The
move requires the whole component to fit. An exterior center must stay
outside the compartment and an interior component must fit inside. The
[release comparisons](reports/9hh/README.md) cover repeated breaks and
reformation after rate changes.

[Small templates](reports/9fs/README.md) can use a center or an arm for
transfer. If an exterior entry attempt fails and the entire proposed
monomer fits inside the sphere, Rust reflects using the closest rotated
site or center. The serial file preserves the 0.0001 nm minimum template
radius for point monomers.

Free state changes may occur before, after or between binding rules in
the input. [Serial reaction indices](reports/9ft/README.md) preserve this
order. During a step the solver attempts free switches in site order
until one succeeds on that particle.

The crossing site can itself have a required state. For example,
`A(x~P) + compartment() <-> B(x~P) + compartment()` uses the P index of
each template separately. Only P can pass. Rust sets the destination
state before counting the new species. For the original source check
and product counter discrepancies see [#479 and #480](reports/9xy/README.md).
The [original-file replay](reports/9ya/README.md) includes entry, return
and the inactive U control. Preserve your original TX1 file and its
GSL state when continuing from an affected C++ run.

When a transfer changes the template, the spectator sites start in the
first states of the destination type. A destination switch can run on
the following step. The [transfer controls](reports/9ef/README.md)
include ordinary C++ records with blank state names after crossing (#167).
For the extra switch, use the diagnostic reference described there.
[Two observed changes](reports/9fx/README.md) preserve separate
or shared totals across a cut between the two steps. A transfer alone
does not contribute to either destination counter.

Rebuild the serial executable for the exterior monomer fix in [#13](https://github.com/LifeWorks/GROOVE/issues/13). In a reflecting box, an exterior monomer that does not transmit now reflects at the closed spherical wall. Earlier C++ archives with the center already on the wrong side remain invalid. The [four-seed check](reports/a8ac1ce55014/README.md) covers 500 steps each. The original population comparison covers ten steps. A separate historical forced-exit crash still needs independent coverage. Use PBS for a full run.

**Rebuild the C++ serial executable before resuming a compartment.**
Pre-fix binaries crash even on their own compartment text
([#25](https://github.com/LifeWorks/GROOVE/issues/25)). Keep the matching
`rng_state` in the current working directory. Use separate output directories.

* With old text, use `nerdss -r restart.dat -f original.inp`. The C++
  fallback recognizes one reversible rule of the form
  `A(x) + compartment() <-> B(x) + compartment()`. It checks names,
  radius and rates. The input is authoritative for the selected sites,
  contact radius, diffusion and site density. These fields were omitted
  from the old archive, so another input with the same stored fields
  could give a different continuation.
* With new text, use `nerdss -r restart.dat`. Both writers append
  `TX1 D rho count` to the `implicitLipidsParams` line, then source
  site name, product site name and sigma per transmission record.
  Each transfer contributes a forward then a reverse record in input
  order, including disabled directions. A resident has no transfer
  index. With multiple pairs the TX1 metadata is required.
  The rebuilt reader reconstructs the selected interfaces from the
  stored templates. This extension leaves non-compartment output and
  Rust native formats unchanged.
* Use `restart.rsdat` for Rust-only continuation. For a box with a
  concentric spherical compartment, matching rigid transfer pairs and
  same-side products, Rust reads serial text with `--import-cpp` and
  writes it with `--export-cpp`. Always supply the original input and
  templates. Rust validates TX1 against them and checks
  the radius of the compartment, type flags, both transmission rates,
  live type counts and sampling lists, molecular poses, bonds and the
  side of each center. The LP64 GSL file must accompany the same iteration.
  See the [exchange matrix](reports/7a44d4797da7/README.md) and [100-step plane audit](reports/a8ac1ce55014/README.md). A restart from step 10 diverges from stock C++ at step 15.

```bash
cargo build --locked --offline -j1 --bin groove
work=$(mktemp -d)
d=rust/tests/fixtures/serial_compartment
sed -e 's/nItr = .*/nItr = 11/' -e 's/timeWrite = .*/timeWrite = 1/' \
    -e 's/trajWrite = .*/trajWrite = 1/' -e 's/restartWrite = .*/restartWrite = 10/' \
    -e 's/checkPoint = .*/checkPoint = 1/' -e 's/clatComp : 100/clatComp : 1/' \
    sample_inputs/compartment/clath_compartment.inp > "$work/model.inp"
target/debug/groove -f "$work/model.inp" --template-dir sample_inputs/compartment \
    --serial-neighbors --import-cpp "$d/inside.txt" --cpp-rng "$d/inside-1.bin" \
    --until 2 --export-cpp --out "$work/resume"
cmp "$d/inside-2.bin" "$work/resume/rng_state"
```


### Supplying a missing template

The default lookup requires a sibling named `NAME.mol`. Use `--template NAME=FILE` to supply one missing file. Paths are relative to the working directory. A name must occur in the input and match the file's internal declaration. The option cannot replace a sibling that already exists. The library equivalent is `Model::load_with_template(input, name, file)`. For example, from the repository root run

```bash
p=sample_inputs/RefinedGagSphere/R50
target/debug/groove -f "$p/parm_R50.inp" --template "A=$p/A_R50.mol" --check
p=sample_inputs/clathrin_pioneer
target/debug/groove -f "$p/parms.inp" --check
```

The second example uses the [restored local template](../sample_inputs/clathrin_pioneer/pip2.mol). It matches the parent directory's documented `p.mol` with the molecule name `pip2`. In a checkout predating the repair, supply `--template "pip2=$p/macro/pip2.mol"` only when `$p/pip2.mol` is missing. The separate parent `parmsMacroRate.inp` fails at line 184 with either lookup. [The independent conversion](reports/9aaw/README.md) explains [#529](https://github.com/LifeWorks/GROOVE/issues/529) and [#530](https://github.com/LifeWorks/GROOVE/issues/530). Its converted release rates differ by more than 1% for one product. The serial executable checks this only when that product is present. Use the same template contents on restart. A schedule-only add file can be combined with the mapping.

### Selecting a complete template directory

Use `--template-dir DIR` or `Model::load_with_template_dir(input, directory)` to load **every** declared `NAME.mol` from one directory. Relative directories are resolved from the working directory. A missing or invalid file is an error even when a valid sibling exists. This option works for both executables, including a schedule-only addition. Use it separately from `--template`, `--legacy-copies` and structural inspection.

```bash
p=sample_inputs/clathrin_pioneer
target/debug/groove -f "$p/parmscross.inp" --template-dir "$p/test" --check
```

This selects the complete test variant intentionally. Its input is byte-identical to the parent input. The test directory changes both the sites on one type and transition recording on another. Choosing this set makes the command equivalent to loading `test/parmscross.inp` with its siblings. The actual template contents enter the restart fingerprint, so a relocated copy works and a changed file invalidates the checkpoint.

### Variable populations in rigid bulk assemblies

In a reflecting box or sphere, use at most one whole-body source and one free-body sink on each template. Several [independent removal rules](reports/9jz/README.md) can run together. These can act on the [same](reports/9jj/README.md) or [different](reports/9jr/README.md) stateless rigid types. Give each soluble template at least two sites and disable transition tables. Other partners keep their original IDs and can bind or dissociate. List each free site once in any order. Both `0` and case-insensitive `NULL` denote the empty side of a creation or removal rule. The [site-order tests](reports/9he/README.md) also cover dual sources and multi-anchor surfaces. The engine samples free monomers for removal. [Two-site bodies](reports/9jh/README.md) then release bonds before creation and keep the free monomer order. Wider stateless bodies create particles before release to preserve their original continuation. Bound members stay in the system. Particle IDs increase monotonically, so a deletion can leave a gap in the live IDs.

Use `--check` with `sample_inputs/gag_coat/solution/parms.inp` for a source and a sink. The source-only example under `sample_inputs/RefinedGagSphere/R65` requires `--template A=sample_inputs/RefinedGagSphere/R65/A_R65.mol`. The examples request millions of iterations and require PBS for full runs.

Native v18 snapshots include the free-site order, next particle ID and endpoints of dimers that just separated. Two released bodies skip diffusion on that step. Their other sites can be closer than the contact radius until the next proposal. The exemption applies only to the released partners. Restore checks the former bond distance, endpoint order, release rule and absence of other bonds. The next proposal uses the ordinary overlap checks. Directly linked partners cannot add a second bond.

### Conditional state changes on independent molecules

Use [this two-site example](tests/fixtures/site_switch/conditional.inp)
with its [template](tests/fixtures/site_switch/A.mol). In
`A(y~U,x~P) -> A(y~P,x~P)`, y switches only when x is P. Both sides
must name the same sites and change exactly one state. Only matching
rules draw a random number. Sites are tried in template order and the
first success ends the molecule's attempts for that step.

Distinct ancillary lists on the same free transition share one reaction
ID and retain their declaration order. The last matching rate supplies
one trial, including a matched rate of zero. An earlier fallback can
therefore be overridden by a later guard. Exact repeated conditions
are rejected in a fresh file. The two sides must describe the same
unchanged auxiliary sites and one target state. Independent and rigid
models can exchange multiple rates with the serial reader, including
standalone recovery from a C++ file. See [9xf](reports/9xf/README.md)
for both orders and the historical species count in #464. Different
actions sharing an active source still require disjoint conditions
and native checkpoints.

### State changes at an explicit plane

`sample_inputs/enzyme/parms_clat_enzyme.inp` uses a plane point with two ordered states. The initial state can bind the three-site adapter or change state in a collision with the fourth type. Only a free plane site can change state. The collision aligns the two components and restores their joint center of mass in the plane. Both components skip further movement during that step. The contact leaves no bond, contributes no association event and has no bound-product column in the copy table. The state observable counts converted plane points.

Several soluble catalyst types can act on the same planar state.
Declare them after the plane, adapter and six-site partner. Each
catalyst has two opposed sites. Declare one reversible bond with the
adapter's side site and one irreversible encounter with the free plane
point. Each conversion has its own on-rate. Reuse an observable name
to combine counts, choose different names for separate counters or omit
a label to count only the final particle states. If a bond uses the
same name, its current occupancy contributes to that observable as well.

The plane site can declare several product states, for example
`state = head~U~P~Q`. One catalyst may specify
`syn(pi) + pip2(head~U) -> syn(pi) + pip2(head~P)` and a second
`alt(pi) + pip2(head~U) -> alt(pi) + pip2(head~Q)`.
[Either participant](reports/9mk/README.md) may come first. Keep the
same order on both sides and use that exact declaration for rate edits.
The default exchange reader understands the original writer's two
endpoint orders. See [9mm](reports/9mm/README.md) for the remaining
original-input limitations. Only the initial state can bind the adapter.
Both products appear in the [copy table](reports/9mi/README.md) even
with shared observables.

For [successive conversions](reports/9mn/README.md), change the second
reaction's substrate to `pip2(head~P)`. A point then visits P on its way
to Q. It can advance once per step. An observable records each transition
on the path, so a shared label counts twice when Q is reached. The copy
table counts only the current state. Each product must have a unique
predecessor state reachable from the initial state. Different catalysts
can perform the same transition or take separate branches. Cycles and
merging paths from different predecessor states are unsupported.
A [distributed restart](reports/9mw/README.md) can change the processor
grid while a point is in an intermediate state. You can also
[add branches](reports/9mx/README.md) at that cut. Define every possible
state in the original template and include the new types and reactions
in the additions.

A [single catalyst](reports/9my/README.md) can also perform successive
conversions. Specify one destination per catalyst site and source
state. Each reaction can have its own rate. After a conversion the
same free sites can still have an encounter history. Rust uses the
previous survival and the current reaction's density. Setting the
next rate to zero retires the contact. If the original and restored
rates are identical, select the original serial writer with
`--cpp-stage 0` or resume from the [stopped prefix](reports/9nb/README.md).
For [two stop and resume sequences](reports/9ni/README.md), count
all preceding edit files even when they share an iteration. In the
step-two save just after the third edit use `--cpp-stage 3`. The
[distributed case](reports/9nh/README.md) also allows a change of grid
at that point.
The [stock comparison](reports/9ng/README.md) explains a difference
when an earlier threshold exceeds one.

For [mixed starting populations](reports/9om/README.md), use
`pip2 : 1(head~P),1(head~U),1(head~Q)` in the molecules block.
The first point starts in P, the second in U and the third in Q.
For U to P to Q, an initial P can contribute to a P to Q event.
It contributes zero to U to P. Keep the same order at restart.
Each conversion product must have a unique source state. Distinct
catalysts may share the same source and target.

The [order of the state list](reports/9oq/README.md) determines
species columns. The first state is the default for a point with
no explicit starting state. It can also be an intermediate or a
terminal product. For example, `head~P~U~Q` accepts U to P to Q
when you include an initial U in the molecule list. Preserve both
the state list and the molecule list at restart.

A [state-specific adapter](reports/9nn/README.md) can attach to the
free point before or after conversion. For example, use separate
reversible rules for `pip2(head~U)` and `pip2(head~P)` with the same
`ap2(m2muh)` site. Declare at most one attachment per source state.
The state selects the product, label and reverse rate. A bound P
still contributes to the cumulative conversion count. Keep the
[slow partner caveat](reports/9ns/README.md) in mind for serial files
from C++.

To [release a converted point](reports/9nu/README.md), set the
off-rate on its current state. Changing only the U rule leaves a
bound P in place. Setting both P rates to zero pauses the reaction.
When P is released, the point remains in state P. Its attachment
label decreases while the conversion label stays unchanged.

If any planar or mixed displacement rejection has occurred, native
[v51](reports/9nr/README.md) stores both counts and the previous
layout. Label totals can wrap it in v44. The serial file lists
planar, bulk and mixed rejections before box span. The pair time
series places span first.

When an encounter can come from two successive reactions on the
same pair, [v50](reports/9ne/README.md) wraps v19 or v49 and records
each pending probability before its endpoint data. The reader checks
the probability against the current or preceding reaction. With
multiple conversions and named observations, v44 wraps the underlying
layout and stores the counters.
The serial template stores all applicable conversion indices in
declaration order. See [the ordered-index checks](reports/9lp/README.md)
and [the combined-label case](reports/9lq/README.md).

A stateful plane can also acquire [new catalysts at restart](reports/9ly/README.md).
Put the new species and copy counts in the addition's molecules block.
Provide a matching .mol file beside that addition. Include at least one
irreversible conversion and one reversible adapter bond per new type,
using the two opposed sites. Multiple new types may share an addition.
Keep the original input and repeat the ordered list of `-a` files on
each restart. The first addition credits existing converted sites to
their original label. Each later addition preserves those counts.
Both explicit catalyst additions and implicit rod additions keep the
parent's `transitionWrite` period unless the new parameters override it.
See [changing partitions between additions](reports/9ma/README.md).
A rate change can precede or follow a batch. A disabled reaction
discards its pending contact before a later edit reopens the channel.

A restart can also add a [new reaction between existing types](reports/9xv/README.md)
in a reactions block, without a molecules block. Give the new channel
its own parameters. On a stateful plane a resident catalyst may acquire
a second conversion, for example P to Q after U to P. The first label
retains earlier conversions. Give the second label a distinct name
to count it from zero. [Changing ranks](reports/9xw/README.md) preserves
both values. On an implicit plane, existing rod types can also gain
a soluble pair with its own contact geometry. To pause or resume an
added channel, repeat its expression in the next rate file.

To change a rate at a restart on [an explicit plane](reports/9lc/README.md),
repeat the original expression. For a reversible reaction supply
the complete on and off rates. For the one-way state conversion use
only the intrinsic rate, as in this addition file.

```text
start reactions
    syn(pi) + pip2(head~U) -> syn(pi) + pip2(head~P)
    onRate3Dka = 0
end reactions
```

Setting the rate to zero stops new conversions. The states already
converted stay unchanged. A snapshot taken immediately after an edit
with a retained encounter uses v49 to identify the original rate
table. After one step the native layout returns to v9 for explicit
rods, v16 for the three-type assembly or v19 for the stateful plane.
Preserve BR1 for serial exchange across edits.

The converted state is terminal in this model. Native v19 checkpoints keep the plane state, free-site order and encounter history. They reject an initially converted point, a bond involving a converted point or a bond recorded for the transient collision. The ten-step control includes the supplied 6,410-particle population. The original input requests a billion iterations. Use PBS for production-sized computations.

### Two independent sources in a box

`sample_inputs/gagLatticeRemodeling/1-initialAssemblyInSolution/parm.inp` uses two whole-body creation rules followed by twelve pair rules. Each soluble type has one zero-rate interaction with the implicit plane. Near the wall the simulator still draws the encounter variates. The plane population remains constant and both plane products remain in the copy table.

The two source declarations and both inactive contacts are required. Additional soluble contacts can be omitted. Removal and active capture are excluded for this geometry. Standalone serial import reads the current population after births. See the [reduced input and original histories](reports/9aan/README.md). The [source order tests](reports/9hc/README.md) cover reversal and placement among the reversible rules. Each source selects the template named by its product. Each source draws its count and places its new bodies before the next source draws. IDs increase without gaps. Native v20 checkpoints check the original type order and reject extra particles from a disabled source. The short comparisons exercise both separate and simultaneous growth. Large populations and full-length trajectories require PBS.

### Rotating bodies with a spherical carrier

`sample_inputs/gagsphere/parms.inp` combines a finite spherical surface with one isotropic, five-site rigid type. This path accepts the explicit historical `implicitLipid = true` boundary flag together with a spherical container, a radial carrier template, one radial capture rule and a set of separate soluble contacts. The sample declares three. Unused sites can remain free without placeholder reactions. It uses v21 native checkpoints. Run a validation check without allocating any particles using `target/debug/groove --check -f sample_inputs/gagsphere/parms.inp`.

Free components translate and rotate around their mass center before wall reflection. Capture aligns the contacting site with a temporary surface partner and carries its neighbors through the same rigid transform. An attached component moves along the sphere. On release of the last anchor the whole component follows the displaced site. A proposed join that violates the wall or an existing anchor is rejected. Spherical transport of an attached pair has native invariant tests. Serial comparison covers free dimers and isolated capture and release. The full million-step input remains unverified.

For the original population the C++ initializer relocates one body because it tests the source site's radius against every destination site. Use `--serial-neighbors` for this comparison and for subsequent restarts of the same run. This mode can omit contacts during propagation. The default uses the full search and checks only compatible sites at placement.

### Serial checkpoint exchange for independent planar points

For fixed populations of independent planar points, the serial C++ import and export switches preserve the plane flags on the template, particles and singleton groups. Checkpoint inputs must have the same box, population, diffusion coefficients and lower face. As in the reference program, the initial coordinate file translates the sampled center by the difference to its requested position. That arithmetic can differ from direct assignment at the last binary digit.

```bash
work=$(mktemp -d target/planar.XXXXXX)
fixture=rust/tests/fixtures/flat_many
exe=target/debug/groove
"$exe" -f "$fixture/states.inp" -s 123 --export-cpp --out "$work/direct"
"$exe" -f "$fixture/states.inp" --import-cpp "$fixture/states-5.txt" --cpp-rng "$fixture/states-5.bin" --out "$work/rest"
cmp "$work/direct/restart.rsdat" "$work/rest/restart.rsdat"
```

### Inspecting the simulated system

Add `--print-system-info` to a serial or MPI run to inspect the system in
the selected output directory. For a single initial snapshot use
`--until 0` on a fresh input. The file can grow quickly. The writer
streams each report and flushes it before publishing a native checkpoint.
The flag may be enabled or disabled on continuation. The library method
`Simulation::write_system_information` emits one frame to any writer.

The file follows the C++ diagnostic sections for molecules and complexes.
Unlike the C++ split between the working directory and DATA, all samples
are in one file, including each segment endpoint exactly once. Live particle
indices are stable zero-based Rust IDs. Each explicit component is indexed
by its lowest ID. Site indices are template-relative. Omitted C++ details
include empty slots, cell indices, promoter flags and absolute species indices.
Implicit surface partners are identified separately and capacity is reported
per frame. Coordinates use nm. The radius is the largest center distance
plus that member's maximum site offset, maximized over members. Diffusion
constants use the rigid body calculation before confinement corrections.
This human-readable report is unsuitable as a checkpoint.

### Forcing events for diagnostics

Both switches deliberately change the simulation. Use them only to debug
selection and geometry. Repeat the same flags on every native continuation.
The CLI rejects queries and C++ export in this mode because the C++ file
cannot record these settings.

`--debug-force-assoc` first makes the ordinary selection draws, including
visits to cleared contacts. It then picks the first contact only if its
probability is positive. It cannot bypass geometric rejection, overlap
tests, attachment capacity or a disabled site. This is the behavior of
the serial executable at 8159fc9. Contact order can still differ between
engines. `--debug-force-dissoc` forces implicit surface release and keeps
the ordinary release draw. The active serial loop samples explicit bonds
through its population path, which ignores this flag. A point pair
therefore keeps its normal dissociation law even with both switches.

## Reversible axial points

Use populated, single-site types in a reflecting WaterBox. A promoter site can be centered or have a fixed offset along x. Place the center with `-c`. For example, with an A offset of +0.25 nm and R centered, the centers at -1.25 and 1 nm put their sites 2 nm apart. See [9zn](reports/9zn/README.md). If the site has internal states, specify the required state on both sides of the binding declaration, for example `A(a~P) + R(r) <-> A(a~P!1).R(r!1)`. Each promoter template declares `isPromoter = true`,
`D = [Dx,0,0]` with positive Dx and `Dr = [0,0,0]`. Random placement uses
one line at y = z = 0. Explicit coordinates may place promoters on
[separate parallel lines](tests/fixtures/fiber/parallel.txt). For each
axial reaction, the default requires distinct lines carrying compatible partners to be more
than σ + 3√(6 D Δt) apart in the yz plane, using the sum of their axial
diffusivities. See the [comparison](reports/9bk/README.md).

For nearby, physically independent tracks use `--independent-fibers` or
`Model::with_independent_fibers()`. Exact equality of both fixed y and z
coordinates then defines a shared track for axial pairs. A bulk partner
still uses its 3D distance. Repeat the option on native resume. Close
tracks require native checkpoints because the legacy solver infers track
identity from distance. See the [separated controls](reports/9bs/README.md).

The experimental [distributed mode](mpi/README.md) supports these axial
pairs and binding to a soluble point. Repeat `--independent-fibers` on
distributed resume when supplied at launch. See the [track controls](reports/9fg/README.md) and
[serial and distributed statistics](reports/9fh/README.md). The live
scan treats a finite axial threshold above one as a certain proposal.
A stored survivor must retain a valid probability.

For reversible binding, specify positive `sigma`, intrinsic `onRate3Dka` and nonnegative `offRatekb`. For permanent binding use `A(a) + R(r) -> A(a!1).R(r!1)` and omit the off rate. The permanent product has a distinct serial representation and no release draw. See the [original returns](reports/9zm/README.md). The axial
rate is the intrinsic on-rate divided by area3Dto1D, defaulting to 4πσ².

[One dimer](tests/fixtures/fiber/release.inp) and
[two competing dimers](tests/fixtures/fiber/chain.inp) have matching
[contact](tests/fixtures/fiber/contact.txt) and
[chain](tests/fixtures/fiber/chain.txt) coordinates for `-c`.
The library also exposes `PairKernel1D` in nm and µs. The zero-radius
propagator is available for numerical checks. For one axial type and one isotropic bulk type, use the
[axial-first](tests/fixtures/fiber/bulk-A/release.inp) or
[bulk-first](tests/fixtures/fiber/bulk-R/release.inp) input. The bulk
encounter uses the full-space 3D rate and averaged relative mobility.
The dimer translates along x. After release each particle recovers its
own diffusion tensor. Either type can have several copies. For competing
contacts, a release is canceled if the proposed free motion and its rollback
both leave an overlap. The release shift is omitted if it alone would create
an overlap at a neighboring site. See the [comparison](reports/dbaf1815b0f3/README.md)
for 15 rapid-release differences from C++. The [paired restarts](reports/9jf/README.md)
trace 13 to restored bonds and two to reverted free motion.
Use native restarts for these cases.
A soluble point can leave one track, diffuse in bulk and bind to another
[parallel track](reports/9bz/README.md). In the
[three-track comparison](reports/9jg/README.md) all six directions
of transfer occur, with at least one free step between partners.
With [two axial sites per track](reports/9kr/README.md), the native
splits agree in all 192 cases. In 29 of the C++ starts a release
exposes a conflicting pair. Two incoming checkpoints still have such
a pair and are rejected. [Cuts around the first difference](reports/9kt/README.md)
reproduce the Rust path from the previous step for all 29 cases.
At the next step the incoming C++ state has already diverged.
Use the native checkpoint for exact recovery.
Axial particles stay on their own tracks. Rotation and zero-radius
reactions remain unsupported.

Use native v4 for recovery. The serial reader also validates the area
and both molecule and complex fiber flags. For the
[tested exchange cases](reports/67a6b14986fb/README.md) retain the
matching GSL state. Older C++ executables can leave invalid axial
separations after simultaneous releases. Use the corrections through
`3ae528c` for these populations.

### A site shared by 1D and 3D reactions

The [three-type example](tests/fixtures/fiber/competition/release.inp)
has an axial point A that can bind either the axial R or the soluble B.
Supply [the three centers](tests/fixtures/fiber/competition/contact.txt)
with `-c`. Each template has one centered stateless site. Declare a
separate reversible rule for each compatible pair. When a rule has two
axial reactants, all axial points must share a line parallel to x.
The soluble competitor may be off that line. The [72 controls](reports/9bi/README.md)
exercise all six declaration orders.

### Two-site sources and selective removal

For soluble partners with two or more sites each in a box or sphere, combine reversible assembly
and free state changes with optional [sources](reports/9kc/README.md)
and sinks on distinct templates. For example,
`0 -> A(c~P,q~U)` creates P,U bodies and `A(q~U,c~U) -> 0` removes
free U,U bodies. To remove a different template use a rule such as
`B(c~P,q~U) -> 0` instead. In this case A can only grow in number and B
can only shrink. Each template can have its own site count and states.
To remove both a source and a partner, keep both removal rules.
Give each rule its own rate. List each free site once. A sink samples only
free members of its own type in their current order. The serial solver
visits the sinks in declaration order. A label shared by two rules starts
at the first declaration's value and accumulates all matching changes.

Several creation rules draw in declaration order. Each uses its own
site states and receives a consecutive block of IDs after the earlier
sources. A rate change keeps the original order even when the rate
file lists the reactions in reverse order. At restart the initial IDs
keep their template ranges and later IDs can belong to previously
active sources. The two-source implicit surface retains its own format.
In a reflecting sphere `--serial-neighbors` applies the serial release
displacement to a soluble daughter if all its centers and sites fit
inside the sphere. The default solver keeps the original release pose.
An omitted state selects the first template state on creation and accepts
any state on removal. `NULL` and `0` are interchangeable here. Leave out
transition tables for these rules.

A [catalytic release](reports/9iy/README.md) can change either binding
site. Give the corresponding free switch an `rxnLabel`, then set
`coupledRxnLabel` and `kcat` on the reversible reaction. The product's
total release rate includes both ordinary and catalytic contributions.
A state-selective sink sees the new state at the start of the following
update. See the [two-site RX1 comparison](reports/9iz/README.md) for
serial continuation after a removal.

Removal precedes dissociation and birth. New bodies start switching on the
following step. Use native restart files. Source-only runs use v18. A sink
uses v24 to preserve free-molecule sampling order across dissociation.
See the [reference differences](reports/9cn/README.md).

The [serial bridge](reports/9cp/README.md) writes the state labels and
the ordered free list. The [multi-site controls](reports/9ee/README.md)
extend this to three, four and seven sites. A reduced live population
requires RX1 for import. With a source and sink, replacements can also
hide removals even when the current population has grown. Keep RX1 after
any update with possible replacements or use the native checkpoint.
See #163 for missing identities and #164 for motion after slot reuse.

For a [reflecting sphere](reports/9ha/README.md), creation uses the
sphere volume. Every site of a newly placed body must fit within the
sphere. All 960 native and RX1 splits in the spherical grid agreed.
The independent C++ checks have a count difference for creation into
the second state and incomplete coverage of selective loss. Preserve
the native checkpoint when resuming these histories.

### Observing independent switches

Add `observeLabel = visits` to an independent one-way state transition
with a fixed population. For a count of transitions in either direction,
use the same label on both rules. Separate names produce separate columns.
A molecule switching back and forth ten times contributes ten visits.
The table records cumulative events. Use `copy_numbers_time.dat` for
current occupancy.

For compatibility with the serial driver, a label first declared on a
return to the template's first state starts with the initial copy count.
The single-label time-zero row always displays zero. With several labels
the first row follows the first sampling interval. Native v25 and paired
serial restart files preserve these counters. See [examples and results](reports/9cq/README.md).

### Observing creation and removal

Use `observeLabel = copies` on an independent source, removal or parent
rule. The first declaration for a label sets the initial value to the
affected type's initial copy count. A parent rule uses the child's count.
Each successful creation adds one. Each observed removal subtracts one,
so a removal label can become negative when other rules replenish the
population. Share the label across all channels for one type to follow
its live count after each sample. With one label the fresh time-zero
row displays zero. With multiple labels sampling starts at the first
interval. [Examples and serial exchange](reports/9dd/README.md) cover
both forms. Native v36 and v37 retain signed counts across restarts.

A state change adds one each time it occurs, including a change on
release. A label introduced by a change to the template's first state
starts with the original copy count. A change to another state starts
at zero. When the same label also observes binding, creation or removal,
the first declaration chooses its initial value. Native v38 retains
[free and release-coupled changes](reports/9df/README.md). Native v36
and v37 retain [independent changes alongside edits](reports/9dg/README.md),
including changes made before the last contributing point was removed.
