# GROOVE execution and data boundaries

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
