# GROOVE Studio dependency audit

[Release baseline](releases/v0.5.0.md) · [Matrix](STUDIO_DEPENDENCY_MATRIX.tsv) · [Plan](STUDIO_INDEPENDENCE_PLAN.md) · [Evidence](reports/studio06/audit/)

## What the 0.5.0 result means

The 44 accepted contracts and their 173 points remain frozen in the
[original matrix](IONERDSS_FEATURE_MATRIX.tsv). The claim includes 13
optional integrations. The new matrix counts the 36 end-user operations
(A, M, X, N and V, excluding M09 and M10) separately from the eight
packaging, interface and verification contracts P01–P08. Count an
operation as independent only if its accepted user action can be completed
without installing ioNERDSS. Count the Qt and Tk row conservatively as
dependent when either accepted path needs it. A comparison with an
upstream reference in a test does not by itself impose a user dependency.

At the tag, **24/36 operations** have independent equivalents. X02 includes
the original [comparison driver](examples/ionerdss_workflow.py) that imports
the reference, while the shipped [GROOVE launcher](python/python/groove/nerdss_simulation/simulation.py)
and [recorded direct comparison](reports/io05/delivery/readback/pybatch.log.txt)
also implement single runs. The 12 remaining operations are M04–08, N01–03
and V04–07. The thirteenth original external contract, V01, already uses
GROOVE's own plots. The eight P rows have separate acceptance conditions.
They include checks of both installations. The denominators 16 names, 36
operations, 44 contracts and 100 new engineering points measure different things.

## Call paths

1. [Rust dispatch](src/workflow.rs) sends command arguments to the native
   editor, batch planner, reader or SVG writer. `groove study` calls the
   [standard-library driver](tools/groove-study). GUI, movie and Simularium
   enter `python -m groove`. The serial Cargo package and parallel adapters
   do not link to PyO3. The separate [Python workspace](python/Cargo.toml)
   imports the same Rust library. Its release wheel uses the stable 3.10 ABI.
2. [Top-level dispatch](python/python/groove/__init__.py) routes Analyzer to
   DataLoader → `_native.discover` and lazy `counts`, `Histogram` and `history`
   calls. Native [readers](src/bin/nerdss-data/mod.rs) supply values and
   errors. NumPy, pandas and SciPy provide containers. Matplotlib handles
   axes and Seaborn handles the heatmap. The [notebook](../docs/examples/analysis.ipynb)
   uses this path. There is no reference library call. Simulation inherits
   Workspace → [inventory and edit](python/src/model.rs), creates a
   [launch plan](python/src/batch.rs) and starts the selected executable.
   The solver, streams and checkpoints remain outside the interpreter.
3. [Versioned compatibility dispatch](python/python/groove/compat.py)
   resolves 14 [typed exports](reports/io05/audit/exports.tsv). The
   [installed probe](reports/studio06/audit/378506.log.txt) confirms
   exactly which modules supply them. The direct import count at this
   revision is 18 static provider import statements and one dynamic root
   loader, plus 11 explicit adapter calls of which six are loader calls
   and five call provider functions. [File and line inventory](reports/studio06/audit/edges.tsv)
   records the exact counting rule. The number of imports is a maintenance
   measure. The installation tests decide independence.
4. M04–08 cover System, the two geometric entry points, the three
   specialized file operations and three related record types. Registry
   identities and references are needed by [JSON restoration](python/python/groove/model/records.py).
   The native input inventory cannot reconstruct a complete provider object.
   Keep these nine names, their helpers and the compatibility implementation.
   N01–03 retain two top-level ODE names, nested equations and the separate
   count-process integration. [The Rust loop](python/src/events.rs) still
   calls provider functions via the Python adapter. Changing this contract
   could change stochastic or numerical results.
5. V04–06 use [Trajectory](python/python/groove/trajectory.py) to stage
   a reference layout. A movie calls the provider directly or via the
   [codec helper](python/python/groove/_encoder.py). The converter delegates
   to the provider and then simulariumio. Both can reuse saved data and
   local readers. OVITO and PyMOL remain external hosts with different
   requirements. The legacy OVITO name remains available. V07's
   [Qt adapter](python/python/groove/_qt.py) imports the provider's main
   window, player layout and plot controls, even for a local CSV. Tk loads
   the [packaged editor](../gui.py) separately. Keep both interfaces.
6. The [original tagged source](reports/io05/audit/) was read from
   `763dfe8c`, including the lazy exports, numerical imports, rendering,
   interchange, object and UI entry points. Existing examples and
   [desktop actions](reports/io05/desktop/) define the baseline. No
   additional model or simulation benchmark is needed.

## Installed dependencies and deployment risks

The [nine resolutions](reports/studio06/audit/profiles.tsv) use CPython
3.12.8 and one offline cache. Base has zero required third-party Python
packages. Analysis, plots and notebook select 6, 15 and 49. Compatibility
selects 51, movie 52, Simularium 64, desktop 55 and full 84. The installer
defines full as the union of five extras. The wheel originally lacked a
single full extra. Each extras declaration is in the [wheel metadata](reports/studio06/audit/direct.txt).

The [pinned provider](https://github.com/JohnsonBiophysicsLab/ionerdss/blob/v2.2.5/pyproject.toml)
introduces 12 direct dependencies including scientific, network and
graphics packages, even when only a saved movie is needed. The PyQt and
OpenGL system libraries, FFmpeg codec selection, pandas 2 limitation and
separate NumPy 2 viewer have [observed installation consequences](reports/io05/delivery/README.md).
Maturin and Cargo build the extension. pytest is for tests. nbclient,
nbformat and ipykernel support notebook execution. None belongs in the
base runtime. Source links, Unix environment paths, Linux-only maturin
flags and temporary directory links need platform checks. GitHub push
CI historically runs native Linux work on every commit. For this branch
the corresponding Linux checks belong in PBS. The installed 0.5.0 guides
still select older downloads [#678](https://github.com/LifeWorks/GROOVE/issues/678).

## Evidence carried forward

Use [PBS 378419](reports/io05/optimized/round2/summary.tsv) for the six
older workloads and [378436–437](reports/io05/batch-api/) for batch and
command compatibility. [378439–443 and 378445–447](reports/io05/delivery/)
identify the MPI builds, CPU and source packages, installed Python,
interactive actions and studies. [378503](reports/release-050/) checked
the published installation instructions. The tag is `5a41e07e` and the
binary revision is `0e86fd99`. Old evidence stays at its actual revision.
Modified paths need current checks.
