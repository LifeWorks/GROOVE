# GROOVE execution and data boundaries

## Portable inputs in 0.9.0

[ModelProject](src/input/editor/project.rs) captures referenced files
and their profile, then validates them together through the input compiler.
Its immutable snapshot serves the [CLI](src/workflow/model.rs), the
[Python extension](python/src/project.rs) and [native dialogs](studio/src/snapshot.rs).
The [geometry inspector](studio/src/geometry.rs) draws local template
offsets with the existing camera. The [record resolver](python/python/groove/model/system.py)
is separate because the ioNERDSS registry has different identities and
does not necessarily contain a runnable model. The optional provider
adapter uses the same resolver for restoring links.

## Studio 0.8.0

The [recording reader](src/bin/nerdss-data/motion.rs) exposes a typed
catalog from the existing data library. Each entry points to a numeric PDB
snapshot or a seek position in XYZ. A model supplies the clock, cell and
ordered template sites. [Checkpoint annotations](src/bin/nerdss-data/motion/annotations.rs)
use the existing restore path without advancing the solver.

[Study](studio/src/trajectory/study.rs) reuses native lineage checks,
the count table and the catalog. A continuation must match its parent
at the shared frame. [Links](studio/src/trajectory/links.rs) maps exact
per-frame records by species and written positions, rejecting ambiguity.
The [session](studio/src/trajectory.rs) caches two previous observations
and hands reads, drawing and export to background workers. The same
orthographic camera, depth-tested raster and display filters feed the
OpenGL window and the separately rendered PNG. Coordinate CSV uses the
observations before projection. The CLI forwards arguments to the desktop.
Python and MPI remain separate.

## Studio 0.7.0

The [native desktop](NATIVE_STUDIO_ARCHITECTURE.md) is a separate
locked Rust workspace. It depends on the core crate. Core code has
no desktop dependency. The GUI calls the [shared APIs](SHARED_WORKFLOW_API.md)
for draft checks, launch plans, progress, data discovery, statistics and
continuation. A subprocess runs each simulation. The native screen and
figure writers use the same projection. CLI and Python clients can use
serial readers without linking the desktop. See [installation boundaries](NATIVE_STUDIO_DEPENDENCY_REPORT.md).

## Studio 0.6.0

[Dependency audit](STUDIO_DEPENDENCY_AUDIT.md) · [Public map](IONERDSS_API_MAPPING.tsv) · [Desktop decision](STUDIO_GUI_DECISION.md)

The Rust workspace remains the serial command and solver. The
[doctor](src/workflow/doctor.rs) reads tools and optional distribution
metadata. The separate Python workspace binds the existing Rust data
paths plus saved-frame reading and display metadata. GROOVE's Python
adapters handle syntax-aware migration, profile selection, plotting
and desktop interactions. Existing consumers can keep [the provider
adapter](python/python/groove/compat.py). The [Rust chart viewer](studio/)
links the same readers directly from its own locked workspace. The two
desktop applications have separate processes. Neither the Qt import
nor the X11 build participates in a serial simulation.

The canonical package is `groove`. Its existing Rust library remains
`nerdss_rs` for source compatibility. The main workspace has no third-party
runtime dependency. [Development roadmap](IONERDSS_MIGRATION_PLAN.md) ·
[Python and CLI integration](IONERDSS_ARCHITECTURE.md) ·
[Dependency choices](DEPENDENCY_STRATEGY.md)

## One solver

The [input reader](src/input.rs) and [model description](src/describe.rs)
supply the existing [runner](src/cli.rs). The runner selects the validated
simulation path, random sequence, output and checkpoint behavior. Serial
and parallel simulation flags belong there. [The distributed layer](src/distributed.rs)
already shares an exchange interface across the direct and portable adapters.
Keep the [parallel workspaces](MPI_COMPATIBILITY.md) independent of Python.

The serial command owns the workflow menu. It translates command aliases
to the existing flags or dispatches separately to data, model and workflow
operations. It must not reinterpret arguments on one MPI rank or change
the solver's defaults. Historical executable names remain available.

## One data reader

The original [reader modules](src/bin/nerdss-data/) define simultaneous
tables, trajectory dialects, time checking, continued segments and type
labels. A library entry accepts arguments plus an output writer. The
`nerdss-data` program is a thin caller. Python can consume native typed
results for sparse histograms, transition history and analysis operations.
Only the outer layer knows about the terminal, pandas or user interface.
Do not conflate combining spatial owners, joining restart segments and
aggregating independent runs.

## Persistent records

- A model is a group of related input files. Work on a separate copy when
  modifying a published or previously recorded model.
- A run is one solver invocation. A continuation starts from a checkpoint
  and inherits its random state. A replica starts with a distinct recorded
  stream. A study holds inputs, provenance and an ordered set of attempts.
- [groove-study](tools/groove-study) remains the established deterministic
  study driver. It owns its existing manifest and continuation contract.
  [Distributed restart](mpi/README.md) keeps the rank manifest and shards.
- [Build and test procedures](TESTING.md) use revision-specific archives.
  Raw job files are outside Git. Small, reviewable evidence is linked
  from the [contract matrix](IONERDSS_FEATURE_MATRIX.tsv).
