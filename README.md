# GROOVE

GROOVE models reaction–diffusion systems, runs spatial simulations and
analyzes saved trajectories. It reads NERDSS `.inp` and `.mol` files.
The serial Rust programs work without Python or MPI.

**[GROOVE 1.2.0](rust/releases/v1.2.0.md)** · [First project](docs/first-project.md) ·
[Download for Linux x86-64](https://github.com/LifeWorks/GROOVE/releases/tag/v1.2.0) · [Qualification](rust/MULTI_COLUMN_REVIEW_ACCEPTANCE.md) ·
[Install and run](docs/getting-started.md) ·
[Platform support](docs/platform-support.md) ·
[Kodiak PBS example](docs/kodiak.md) ·
[Documentation](docs/README.md) ·
[Desktop installation](docs/studio-installation.md)

**Linux x86-64 is the scientific reference for 1.2.0.** Apple Silicon remains a limited Preview with [known numerical differences](docs/platform-support.md#apple-silicon-preview). This release has no Mac downloads.

## Review a completed study

[Compare several counts](docs/experiment-review.md) from a saved experiment in
Studio or at a terminal. Start with `groove experiment columns study`.
Inspect an intermediate sample, trace it to the original replica and share
a [portable Notebook report](docs/examples/experiment-review.ipynb).
This workflow reads existing counts without running the solver.

## Compare parameter choices

[Run a nine-task example](docs/experiments-tutorial.md) in native Studio
or with `groove experiment`. Freeze a model, choose a baseline and give each
replica its own seed. Inspect intermediate counts, compare group means and
open the exported tables with `groove.Experiment` in Python. See the
[design and recovery guide](docs/experiments.md) for interrupted studies.

## GROOVE Studio

Start with **Create example copy…** in Studio or `groove model example --out workspace` at a terminal. Both give you the same [writable example](docs/first-project.md) with its initial coordinates.

[GROOVE Studio](docs/README.md#groove-studio) brings model editing,
analysis and visualization together in GROOVE. Use `groove model` to
[inspect inputs](docs/modeling.md), `groove batch` to [record independent
runs](docs/reproducibility.md), `groove analyze` to [read tables](docs/analysis.md)
and `groove plot` to [draw an SVG](docs/visualization.md). These commands
ship with the serial package.

The **[native desktop](docs/studio.md)** lets you check a model, run
replicas, continue a checkpoint, compare results and export CSV, SVG
and PNG. Extract the [Linux x86-64 desktop](docs/studio-installation.md) into a new folder and open `bin/groove-studio`.
No Python, Qt, MPI or development tools are needed. A graphical desktop
with X11 and OpenGL is required.

Open **Model → Geometry** to inspect a template, then choose **Snapshot…**
to [save an editable model](docs/studio-model-projects.md). Carry one
file to a new machine, check the restored input and start a fresh run.
The same model is available as `groove.ModelProject` in Python.

Open **Results → 3D** to [explore a saved trajectory](docs/studio-trajectory.md).
Step through a run, click a count trace to seek, inspect recorded sites
and save a high-resolution PNG with its coordinates and camera settings.
The same view opens from `groove studio --native --trajectory RUN`.

[Follow the illustrated tutorial](docs/studio-tutorial.md) ·
[Choose a window](docs/studio.md#choose-a-window) ·
[Try a notebook](docs/examples/analysis.ipynb)

![Inspecting a recorded bond in the GROOVE Studio replay](rust/reports/studio08/guide/inspector.png)

`groove studio` opens the installed Rust desktop. Use `groove studio --qt`
for the optional Qt window, or `groove gui --tk` for the original editor.
`groove gui` stays on the Python route. Run `groove doctor` to see which
desktop is installed.

[Install the optional wheel](docs/python-installation.md) for `import groove`.
[Review a script or notebook](docs/migration-tool.md) before changing it.
The [migration guide](docs/migrating-from-ionerdss.md) identifies the
specialized workflows that still need ioNERDSS 2.2.5.

## Build and run

For the Linux x86-64 terminal example, [verify and unpack the serial or MPI archive](docs/getting-started.md#choose-a-package)
to skip compilation. From the extracted directory, set `bin="$PWD/bin"` and
`model="$PWD/example"`, then run the second block below.

To build from a checkout, start at the repository root with Rust and Cargo
on your path. The serial build works offline without external crates or MPI.
On Kodiak, use [PBS](docs/kodiak.md) for builds and simulations.

```bash
cargo build --release --locked --offline --bins --target-dir target
bin="$PWD/target/release"
model="$PWD/rust/tests/fixtures/pair"
```

This short example places two molecules at contact. It uses a fixed seed
and stops at step 10. The new temporary directory keeps the example
separate from prior runs.

```bash
work=$(mktemp -d "${TMPDIR:-/tmp}/groove.XXXXXXXX")
"$bin/groove" -f "$model/short.inp" --check
"$bin/groove" -f "$model/short.inp" -c "$model/contact.txt" \
  -s 123 --until 10 --out "$work/full"
"$bin/nerdss-data" counts "$work/full/copy_numbers_time.dat"
echo "Example output in $work/full"
```

Expect `last iteration 10` and **11 observations** including time zero.
The last column counts bound pairs. The [restart walkthrough](docs/getting-started.md#resume-and-compare)
runs the same example in two segments and compares the final checkpoint and
joined counts with this uninterrupted run. Use persistent storage for research data.

## Choose a runner

| Goal | Command | Where to get it |
|---|---|---|
| Check a model or establish a serial reference | `groove` | [Serial package](docs/getting-started.md#choose-a-package) or either MPI package |
| Use threads on one host | `groove-rayon` | [Build the standalone Rayon runner](rust/rayon/README.md) |
| Use MPI processes | `groove-mpi` | [Open MPI 5 package](docs/getting-started.md#choose-a-package) or [Open MPI 4 package](docs/getting-started.md#choose-a-package) |
| Run a thread pool per MPI rank | `groove-hybrid` | Either MPI package. [Size the allocation](rust/MPI_TUNING_GUIDE.md#selecting-a-layout) for ranks × workers. |
| Read counts, join segments or extract a frame | `groove analyze`, `groove export` or `nerdss-data` | All binary packages. See [analysis commands](docs/analysis.md). |
| Use Studio in Python or Jupyter | `import groove` | [Verified wheels](docs/platform-support.md) · [Python source and offline installer](docs/python-installation.md) |

The default MPI commands use **rsmpi**. Clean Kodiak jobs select **Open MPI
5.0.8**. Match the runtime to the package on every node. Both MPI packages
also include the direct `-native` runners. For MPICH or an offline build,
use the [vendored source](docs/getting-started.md#choose-a-package)
and [installation guide](rust/RSMPI_INSTALLATION.md).

Choose the execution mode before comparing times. Deterministic runs follow
the serial random sequence. [Distributed runs](rust/mpi/README.md#opt-in-distributed-point-runs)
use separate random streams, rank-local output and sharded checkpoints.
See the [tuning guide](rust/MPI_TUNING_GUIDE.md) for measured examples.

## NERDSS and ioNERDSS

GROOVE runs [supported NERDSS simulations](rust/FEATURE_PARITY_AUDIT.md)
from existing model files. Verify unfamiliar combinations of reactions,
membranes, restart formats and parallel modes against the
[compatibility guide](rust/COMPATIBILITY.md#differences-that-affect-interpretation).

GROOVE integrates the [ioNERDSS 2.2.5](https://github.com/JohnsonBiophysicsLab/ionerdss/releases/tag/v2.2.5)
analysis and launch workflows. The [migration guide](docs/migrating-from-ionerdss.md)
explains which interfaces use the optional package for model objects,
numerical solvers and graphics. [Measured analysis performance](rust/IONERDSS_PERFORMANCE_REPORT.md)
and the [evidence matrix](rust/IONERDSS_FEATURE_MATRIX.tsv) describe the
tested scope. Existing `nerdss-data` and `groove-study` scripts still work.
Use [studies](docs/studies.md) to coordinate PBS segments and runner changes.

## Bringing an existing model

- Check [supported reactions, geometries and limitations](rust/COMPATIBILITY.md#choosing-a-workflow).
  The [input register](rust/reports/9va/inputs.tsv) lists examples that require extra files or options.
- For the [NERDSS 1.4 profile](rust/README.md#try-the-14-profile), pass `--nerdss-1.4`
  on the first run and every continuation. The original profile remains the default.
- Keep the original model, edits and matching random state for [C++ restarts](rust/SERIAL_EXCHANGE.md).
  For a GROOVE serial checkpoint use `-r DIR/restart.rsdat`.
- `nerdss-rs` remains a serial alias. Historical `nerdss-rs-mpi` and `nerdss-rs-hybrid`
  select the direct adapter. See the [command map](rust/MPI_COMPATIBILITY.md#command-names).

## Evidence and maintenance

[Compatibility and upgrades](docs/compatibility-policy.md) · [How to cite GROOVE](docs/citing.md) · [1.0 validation](rust/reports/stable10/jobs/index.tsv)

For 1.0.0 see the [acceptance report](rust/STABLE_RELEASE_ACCEPTANCE.md),
[recorded experiment](rust/reports/stable10/delivery/),
[platform tests](rust/reports/stable10/platforms/) and
[release verification](rust/reports/release-100/).

For 0.9.0 see [the acceptance report](rust/MODELING_INDEPENDENCE_FINAL_ACCEPTANCE_REPORT.md),
[the model workflow](docs/studio-model-projects.md),
[the platform matrix](rust/reports/studio09/platforms/) and
[the installed example](rust/reports/studio09/delivery/).

For 0.8.0 see the [acceptance report](rust/NATIVE_3D_FINAL_ACCEPTANCE_REPORT.md), [recorded results](rust/reports/studio08/)
and [interactive example](docs/studio-trajectory.md#follow-a-binding-event).

For 0.7.0 see [the acceptance report](rust/NATIVE_STUDIO_FINAL_ACCEPTANCE_REPORT.md),
[the installed desktop workflow](rust/reports/studio07/delivery/desktop/),
[scientific comparisons](rust/NATIVE_STUDIO_SCIENTIFIC_VALIDATION.md)
and [platform qualification](rust/NATIVE_STUDIO_PLATFORM_MATRIX.md).

See the [0.6.0 acceptance report](rust/STUDIO_FINAL_ACCEPTANCE_REPORT.md),
[Studio dependency audit](rust/STUDIO_DEPENDENCY_AUDIT.md),
[workflow checks](rust/STUDIO_INDEPENDENCE_REPORT.md) and [paired measurements](rust/STUDIO_PERFORMANCE_REPORT.md).
The earlier [0.5.0 acceptance report](rust/IONERDSS_FINAL_ACCEPTANCE_REPORT.md),
[package verification](rust/reports/io05/delivery/README.md),
[study checks](rust/reports/workflow/README.md),
[correctness results](rust/reports/9agw/README.md),
[scaling measurements](rust/PARALLEL_SCALING_REPORT.md) and
[0.4.0 verification](rust/reports/9ahb/README.md) cover the original workflows.
The [documentation index](docs/README.md) links earlier releases, validation
procedures and the [feature audit](rust/FEATURE_PARITY_AUDIT.md).

[Report a problem](https://github.com/LifeWorks/GROOVE/issues/new) with the
version, input, command, seed, expected result and observed behavior.
Include any restart history, MPI version, rank count and thread count.

GROOVE builds on [NERDSS](https://github.com/JohnsonBiophysicsLab/NERDSS)
from the Johnson Lab at Johns Hopkins University. The original C++ solver is
[archived separately](docs/legacy-cpp.md). See the [license](LICENSE).
