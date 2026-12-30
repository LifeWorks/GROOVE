# GROOVE Studio and ioNERDSS compatibility

Use the [0.6.0 dependency guide](STUDIO_INDEPENDENCE_REPORT.md) for
independent analysis, media and desktop setup. The [migration assistant](../docs/migration-tool.md)
can review a project without executing its code. Keep ioNERDSS 2.2.5 in a
separate environment for specialized [mapped APIs](IONERDSS_API_MAPPING.tsv).

See the [0.5.0 assessment](IONERDSS_FINAL_ACCEPTANCE_REPORT.md), [migration guide](../docs/migrating-from-ionerdss.md)
and [installed results](reports/io05/delivery/README.md) for the [GROOVE Studio](../docs/README.md#groove-studio) workflows in the original release.

## Portable inputs and records in 0.9.0

Use [the desktop and base wheel guide](../docs/studio-model-projects.md)
for transport of ordinary model files. A [read-only record view](python/python/groove/model/system.py)
also works without the third-party object package. It covers inspection
and serialization of supported records. Creating upstream object types
and using their specialized methods still needs the pinned provider.

## Recorded replicas

[The local runner](reports/io05/batch/README.md) supports the project
methods `run_new_simulations` and `run_restart_simulations`. Use
`groove batch` for the same operations without Python. A numerical
simulation index doubles as the default seed. Do not assume that a
different directory produced an independent run with the original
2.2.5 launcher. The old launcher example below is a compatibility check.

## Intentional differences in model operations

The [GROOVE editor](reports/io05/workspace/README.md) writes both fields
when changing from a box to a sphere and interprets compact comma-separated
vectors without joining the numbers. See #655 and #657. Query inventories
without an installed solver. Editing an input requires its declared
templates for validation.

## Integrated analysis in GROOVE 0.5.0

See the [typed reader and Python comparison](reports/io05/analysis/README.md)
and [current feature matrix](IONERDSS_FEATURE_MATRIX.tsv). The streaming
commands now share their readers with the optional in-process extension.
Use `nerdss-data discover ROOT` for an indexed directory list and
`nerdss-data ensemble FILE FILE...` for independent count tables.
Use `counts` for rank summation and `join` for consecutive segments.
The 0.4.1 release predates these interfaces.

The Rust reader works directly on existing output files. The optional
Python interface uses the same implementation. The upstream package
retains the name `ioNERDSS` in imports, citations and compatibility notes.

## Use the Rust commands

These commands ship in all [0.9.0 CPU solver packages](releases/v0.9.0.md).
Use `nerdss-data transitions --help` to check the installed command set.

Build on a compute node or workstation from the 0.9.0 checkout. Direct the
example to an empty scratch directory. Python is optional for these steps.

```bash
set -eu
cargo build --release --locked --offline --bin groove --bin nerdss-data
bin="$PWD/target/release"
example="$PWD/rust/tests/fixtures/sites/replay"
study=$(mktemp -d "${TMPDIR:-/tmp}/groove-analysis.XXXXXXXX")
"$bin/groove" -f "$example/model.inp" -c "$example/coords.txt" -s 123 --out "$study/DATA"
data="$study/DATA"
"$bin/nerdss-data" transitions "$data/transition_matrix_time.dat" > "$study/full.csv"
"$bin/nerdss-data" transitions --type A --window 3e-7 9e-7 --temperature 2 --no-symmetry \
  "$data/transition_matrix_time.dat" > "$study/window.csv"
"$bin/nerdss-data" transitions --matrix "$data/transition_matrix_time.dat" > "$study/matrix.csv"
"$bin/nerdss-data" lifetimes --size 2 "$data/transition_matrix_time.dat" > "$study/dimers.csv"
"$bin/nerdss-data" sizes --include A --count A "$data/histogram_complexes_time.dat" > "$study/sizes.csv"
printf 'Results in %s\n' "$study"
```

For Fish, set `data` to an existing directory with the two output tables.
The following commands run in the same source checkout.

```fish
set reader "$PWD/target/release/nerdss-data"
"$reader" transitions --type A "$data/transition_matrix_time.dat"
"$reader" lifetimes --type A --size 2 "$data/transition_matrix_time.dat"
"$reader" sizes --include A --count A "$data/histogram_complexes_time.dat"
```

### Interpreting a transition file

Use a single **global** `transition_matrix_time.dat` with transition
recording enabled for the molecule of interest. Select the exact name
with `--type` when more than one type is recorded. If there is only one
type, selection is automatic. The file records the number of copies of
that type per complex. A complex with 2 A and 3 B has size 2 for A,
size 3 for B and total size 5 in an unfiltered histogram.

| Output | Definition |
|---|---|
| `transitions --matrix` | Integer counts with destination size in rows and origin size in columns. First column `to_size` labels the rows. |
| `size,count,probability` | Destination size, row total including stays, and its fraction of all entries. An all-zero table gives zero probabilities. |
| `free_energy` | `−kT ln(probability)`, undefined for zero probability. `--temperature` sets a positive kT multiplier, default 1. This is a transformation of observed frequencies. It does not establish equilibrium. |
| `growth_prob,shrink_prob` | Conditional probabilities among changes from a given size. Exclude the diagonal. Halve counts when the destination doubles or halves the starting size. `--no-symmetry` uses the original event weights. Both probabilities are `NaN` with no changes. |
| `lifetimes` | `size,lifetime_s` from the final cumulative observations. Omit `--size` to include all sizes. Equal observations remain separate events. |

The default uses only the last cumulative matrix. `--window START END`
uses the last matrix inside the closed interval minus the first inside
it, in seconds. Equal printed timestamps retain their order. Different
matrix widths are zero-padded for subtraction. The command reports an
error if there are fewer than two records or if a cumulative count
decreases. ioNERDSS returns an empty array for too few observations.
Never sum successive snapshots or treat a continued segment's last
cumulative table as counts specific to that segment.

The reader accepts the labeled NERDSS and GROOVE sections, including
the older `transion matrix` spelling. It requires square matrices. For
`lifetimes`, each size heading is followed by its observation line,
possibly blank. The reader rejects ambiguous labels and malformed counts.
The [multi-type comparison](reports/ionerdss/README.md#what-was-compared)
documents why distinct matrix and lifetime tables stay separate.

### Measuring sizes from histograms

`sizes` reads one global histogram or simultaneous rank histograms using
the [existing merge rules](DOWNSTREAM.md#rust-data-reader). It writes
`Time (s),largest_size,mass_weighted_average`. With `n` complexes of
size `s` for each composition, the mean is `sum(n × s²) / sum(n × s)`.

- Repeat `--include TYPE` to require every named type in each complex.
- Repeat `--exclude TYPE` to omit any complex containing an excluded type.
- Repeat `--count TYPE` to count only those copies after selecting the
  complexes. With no `--count` option, count all molecules in a complex.
  Labels match exactly, including state annotations.

An absent population gives maximum size zero. If the selection matches
a composition in the series but its mass is zero in a frame, the mean
is `NaN`. If no composition ever matches, ioNERDSS returns two zero
series. GROOVE follows that convention. GROOVE retains empty frames,
sums repeated composition rows and preserves state labels. These are the
existing GROOVE histogram rules. For the exact number of A₂B complexes,
use `nerdss-data histogram --composition A=2,B=1 FILE`.

The [reference results](reports/ionerdss/README.md) include 5 frames.
The largest size alternates between 1 and 2. With a monomer and a
dimer present the mass-weighted mean is 5/3. Row counts in the full
matrix sum to 14, compared with 7 in the selected window.

## Use the Python launcher with GROOVE

For the new adapter start with [installation](../docs/python-installation.md),
[replay.py](../docs/examples/replay.py) and [the migration guide](../docs/migrating-from-ionerdss.md).
The rest of this section documents the historical upstream launcher check.

### Original ioNERDSS launcher

The optional [Python example](examples/ionerdss_workflow.py) runs an
existing model through the official `Simulation` interface. It checks
the resulting checkpoint and three tables against direct execution,
then checks the output with both `Analyzer` and the Rust reader. The
[verification guide](TESTING.md#ionerdss-analysis) includes a PBS submission.

For an existing ioNERDSS project, use an **absolute executable path**.
The directory form of `nerdss_path` searches for the NERDSS executable
names. The following fragment expects an unused output location, a working
directory containing `parms.inp` and its `.mol` files, and the two paths
in the environment. Use a single run here.

```python
import os
from pathlib import Path
from ionerdss import Analyzer, Simulation

project = Path(os.environ["MODEL_DIR"]).resolve()
solver = Path(os.environ["GROOVE_BIN"]).resolve(strict=True)
outputs = project / "nerdss_output"
if outputs.exists():
    raise FileExistsError(f"Use a fresh output directory for {outputs}")
Simulation(str(project)).run_new_simulations(
    nerdss_path=str(solver), sim_dir=str(outputs),
    sim_indices=[1], verbose=False, progress=False,
)
run = Analyzer(outputs).get_simulation("1")
print(run.data.copy_numbers.head())
```

For fixed starting coordinates, place them in `fixCoordinates.pdb` in
the project's input directory and pass `coordinate=True`. The upstream
[launcher](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/ionerdss/nerdss_simulation/simulation.py)
copies `.inp`, `.mol` and `.pdb` files. It supplies `-f` and optionally
`-c`. It does **not** pass a random seed. GROOVE uses seed 1 by default.
Changing the simulation index alone does not provide independent replicas.
For an explicit seed, other run flags, or a custom layout, call GROOVE
directly and keep a `DATA` subdirectory for discovery by `Analyzer`.

```bash
set -eu
run=$(mktemp -d "${TMPDIR:-/tmp}/groove-run.XXXXXXXX")
"$GROOVE_BIN" -f "$MODEL_DIR/parms.inp" -s 123 --out "$run/DATA"
printf 'Analyzer root %s\n' "$run"
```

Use a distinct recorded seed per independent run. For a native continuation
use [GROOVE restart commands](../docs/getting-started.md#resume-and-compare).
The upstream `ionerdss.Simulation.run_restart_simulations` expects a
different layout. The [GROOVE Python method](../docs/python-api.md#launch-a-simulation)
uses native state by default. Launching multiple Python subprocesses also differs from splitting
one simulation across [MPI ranks](mpi/README.md). For the standard
[study driver](../docs/studies.md), use the Rust commands directly on
each segment's `output/` files and respect cumulative counts.

## Reference

The [official release](https://github.com/JohnsonBiophysicsLab/ionerdss/releases/tag/v2.2.5)
and [PyPI](https://pypi.org/project/ioNERDSS/2.2.5/) both identify 2.2.5
on 2026-10-01. At the 2026-12-29 review, [main](https://github.com/JohnsonBiophysicsLab/ionerdss/commit/d2149a42093280a070d43b4957767eba168030fa)
had one later change to `tutorials/troubleshoot_structure_validation.ipynb`.
Both revisions have the same `ionerdss/` tree. Pin the tag for comparisons.

| Reference | Git object |
|---|---|
| `v2.2.5^{commit}` | `763dfe8c96d405b0694953342607260b551f97aa` |
| `main` at review | `d2149a42093280a070d43b4957767eba168030fa` |
| `ionerdss/` in both | `8e43ce737c4ed866e5ae378302b5ba90deeff3da` |

Use a separate checkout for reference work. From that checkout, inspect
the names and the package tree before deciding whether a new comparison
is needed.

```bash
git remote get-url origin
git ls-remote origin HEAD refs/heads/main refs/tags/v2.2.5
git rev-parse 'v2.2.5^{commit}' HEAD 'v2.2.5^{commit}:ionerdss' HEAD:ionerdss
git diff --name-only v2.2.5 HEAD
```

## Scope by public entry point

The [source inventory](reports/io05/audit/exports.tsv) and
[verification matrix](IONERDSS_FEATURE_MATRIX.tsv) distinguish native
operations from calls to the optional provider. Use [the Python guide](PYTHON_BINDINGS.md)
for typing, installation and external dependency details.

| Upstream entry points | Route in GROOVE | Evidence |
|---|---|---|
| `Analyzer` | Native readers and statistics with a typed facade, discovery, plots and legacy selectors | [Tables](reports/io05/analysis/) · [Profiles](reports/io05/extras/) |
| `Simulation` | Model editor, executable selection, explicit streams, status and checkpoint segments | [Workspace](reports/io05/workspace/) · [Launcher](reports/io05/batch/) |
| `System`, `platonic_solid_generator`, `build_system_from_plat` | Base System records or external object classes and generator. Prefer `groove.load_system` for records and `check_model` for file validation. | [Registry and deck round trips](reports/io05/objects/) |
| `build_system_from_pdb` and the five validation functions and types | Optional upstream builder and alignment methods with documented input limits | [Local data and alignment](reports/io05/objects/) |
| `ODEPipelineConfig`, `run_ode_pipeline` | External equation and SciPy integration. The separate stochastic method has a corrected adapter. | [Mathematical controls](reports/io05/numerical/) |
| `convert_simularium`, `visualize_trajectory_ovito`, `render_trajectory_movie` | Optional provider plus the GROOVE trajectory adapter for file layout, timestamps and encoder selection | [Playback and exchange](reports/io05/visuals/) · [Desktop](reports/io05/desktop/) |

See [intentional differences and limits](../docs/migrating-from-ionerdss.md).
The release scope does not include equivalence claims for M09 or M10.

## First milestone

[Validated operations and original evidence](reports/ionerdss/README.md) cover this list.

1. Read the labeled transition and lifetime sections produced by
   [GROOVE](src/transitions.rs) and [NERDSS](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/src/io/write_transition.cpp).
   Preserve molecule identities and the original files. See [#652](https://github.com/LifeWorks/GROOVE/issues/652).
2. Compare single-type values with the
   [simulation queries](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/ionerdss/analysis/core/simulation.py)
   and [numerical functions](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/ionerdss/analysis/processing/transitions.py).
   Cover cumulative totals, a time window, symmetry corrections and observed lifetimes.
3. Reuse the histogram reader to select compositions and report maximum and
   mass-weighted sizes. Compare whole tables, including absent compositions.
4. Verify the commands using the existing single-type and two-type models.
   Keep the reference Python stack optional and separate from the Rust build.

Reference methods are credited to the [ioNERDSS authors](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/pyproject.toml)
under [GPL-3.0-only](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/LICENSE).
No third-party Python package is bundled in GROOVE.
