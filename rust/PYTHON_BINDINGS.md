# Python bindings in GROOVE 0.9.0

The [read-only experiment API](../docs/python-api.md#read-experiment-records) exposes the Rust plan, status and live comparison. The same reader accepts exported JSON for offline use. The [Notebook](../docs/examples/experiments.ipynb) shows group rows and the saved SVG.

[Install locally](../docs/python-installation.md) · [Public API](../docs/python-api.md) ·
[Migration](../docs/migrating-from-ionerdss.md) · [Build decisions](DEPENDENCY_STRATEGY.md)

## Shared model object

[ModelProject](python/src/project.rs) owns the [Rust project](src/input/editor/project.rs).
Each edit produces a checked copy. [The model tutorial](../docs/studio-model-projects.md)
uses both the CLI and the installed wheel. [PBS 379503](reports/studio09/jobs/379503.log.txt)
checked the same snapshot bytes, geometry and exports, including paths
with spaces and Unicode. The two original object archives use a separate
[registry reader](python/python/groove/model/system.py) with standard-library
dependencies. A pinned provider can materialize the original types.

## Alongside the native desktop

GROOVE Studio uses the same Rust library as the optional extension.
The [shared API](SHARED_WORKFLOW_API.md) includes the latest complete
count timestamp and step conversion used by both progress monitors.
Keep `import groove` and the distribution name `groove-nerdss`.
The native desktop and its solver do not import the extension.
Open a run directly in [native 3D](../docs/studio-trajectory.md) for interactive inspection.
Keep the wheel for scripting and specialist exports. Use the [platform guide](../docs/platform-support.md)
and matching `SHA256SUMS` to choose an installed build.

## Interface and runtime

[The extension](python/src/lib.rs) is a separate, unpublished Cargo
workspace called `groove-python`. It depends on the same local solver
library as the command-line tools. PyO3 0.30.1 targets the CPython 3.10
stable ABI and maturin 1.17.3 builds a platform-specific wheel. The
[package](python/pyproject.toml) installs as `groove-nerdss` and imports
as `groove`. Use a dedicated virtual environment. The name on any public
package index is outside this distribution process.

| User action | Rust responsibility | Python or third-party responsibility |
|---|---|---|
| `analyze`, `discover`, `Analyzer` | Existing reader code, typed copy tables, sparse coordinates, exact compositions, time windows, sizes, estimates and transition statistics | Selectors, lazy results, NumPy, pandas, SciPy CSC and optional plotting |
| Project edits | [Ordered fields and validation](src/input/editor.rs) | Workspace filenames, dictionaries and compatibility argument names |
| New run and restart | [Batch plan](src/batch.rs), staging, explicit seed handling, subprocess controls, records | Project API and progress display. Each invocation runs the selected solver binary in its own directory. |
| Numerical adapters | [Event history](python/src/events.rs) for the optional stochastic method | Reference weights, NumPy random stream, interpolation facade and external ODE solver |
| System records | GROOVE deck validation | Base read-only records or optional class provider and [record reconstruction](python/python/groove/model/records.py) |
| Graphics | Native SVG, [saved frames](python/src/frames.rs), [display metadata](python/src/display.rs) | Matplotlib, PyQt6, Pillow, encoder, Simularium and optional upstream adapters |
| Migration | CLI dispatch | [Static syntax, manifest and notebook handling](python/python/groove/migrate/) with no execution of inspected projects |

Read-only CPU work that can run independently of interpreter objects uses
PyO3's detached execution. Scientific inputs and outputs stay in their
original units. The extension returns owned Python values. Typed arrays
avoid repeated per-element inference during DataFrame construction.
[The paired timings](IONERDSS_PERFORMANCE_REPORT.md) separate the
Rust reader, Python lists and completed DataFrames.

Imports are lazy. The [public type stub](python/python/groove/__init__.pyi)
describes the top-level functions and re-exports. `py.typed` also
exposes annotations on the Python facade. Optional provider types depend
on the provider's annotations. The verified name surface does not imply
a fully typed upstream library. Use explicit imports for minimal profiles.
The [compatibility module](python/python/groove/compat.py) verifies the
provider's installed distribution version before dispatching.

## Independent profiles in 0.6.0

[Installed tests](reports/studio06/profiles/) cover the base wheel,
`analysis`, `plots` and `notebook`. [Media](reports/studio06/media/)
and [desktop](reports/studio06/desktop/) can run without ioNERDSS.
When the provider is installed, compatibility clients retain the original
classes and functions. [Actual operations and imports](STUDIO_DEPENDENCY_MATRIX.tsv)
distinguish an independent route from compatibility dispatch. Use the
[wheel probe](PYTHON_WHEEL_VALIDATION.md) for OS and interpreter limits.

## Installation evidence for 0.5.0

- [Initial dependency set](reports/io05/environment/) and [installed API](reports/io05/python-api/)
  cover packaging, original names and exception behavior.
- [Separate profiles](reports/io05/extras/) exercise the bare extension,
  scientific tables, plots and notebook. [#676](https://github.com/LifeWorks/GROOVE/issues/676)
  records the missing declarations exposed by fresh environments.
- [Local installer](reports/io05/install/) verifies both isolated prefixes
  and the private third-party cache. [378424](reports/io05/vendor/378424.log.txt)
  built a release wheel from the extracted source using an empty Cargo home.
- [Model](reports/io05/objects/), [batch](reports/io05/batch/),
  [desktop](reports/io05/desktop/) and [movie](reports/io05/visuals/)
  exercises check actual artifacts. Viewer processes that need incompatible
  dependencies use [separate environments](reports/io05/viewers/).
- [Numerical controls](reports/io05/numerical/), [table checks](reports/io05/analysis/)
  and [disabled schedules](reports/io05/schedules/) record comparisons and
  deliberate differences.

[The packaging job](pbs/io05_python_package.pbs) assembles the exact
source including the root editor and GPL file. The two source links inside
the Python workspace resolve within that archive. The release wheel
contains the actual editor, the license and a generated software bill of
materials. The [offline builder](python/build-wheel.sh) and
[prefix installer](python/install.py) leave personal shell configuration
unchanged. Use the [testing guide](TESTING.md) to inspect scheduler jobs.
The Python dependencies remain optional for every Rust runner.
