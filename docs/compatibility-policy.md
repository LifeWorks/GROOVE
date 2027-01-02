# GROOVE 1.x compatibility and upgrades

The 1.2 [multi-column reader](experiment-review.md) accepts completed 1.1 studies and keeps the default seven-file export. Install a 1.2 reader for `groove-experiment-review/1`. Use an implicit primary export to share with 1.1. Checkpoints and task formats are unchanged.

The 1.1 extension adds [versioned experiments](experiments.md) with a new CLI namespace, native workspace and read-only Python interface. Keep the frozen plan alongside its task tree. Existing model projects and solver output retain their formats. Supervised runs may add a child process ID to their receipt.

[Command reference](cli-reference.md) · [Python](python-api.md) ·
[Run records](reproducibility.md) · [How to cite](citing.md)

## Public interfaces

GROOVE uses [semantic versioning](https://semver.org/spec/v2.0.0.html)
for the documented interfaces below. A patch release fixes defects.
A minor release may add optional features, flags and fields. Removing
a supported public operation or changing its accepted meaning requires
a major release. Announce deprecations in release notes and in the
affected guide, give a migration example and retain the old route for
at least one minor release before removal in a later major version.

A scientific correction can change results. Its issue and release notes
must identify the affected versions, model conditions, evidence and
reproduction or rerun advice. Archive the original environment to
reproduce historical work. Use a new output directory for every comparison.

| Surface | Contract for 1.x | What to record or check |
|---|---|---|
| Commands | Documented `groove` subcommands, solver flags, legacy executable aliases, `nerdss-data` and packaged `groove-study` entry points. Success returns zero. | Check for nonzero exits before consuming files. Diagnostics, progress text, timings and help layout can change. |
| Machine output | Preserve documented field names, types, meaning and units. Existing `doctor --json`, `inspect --json`, model summaries and batch records can gain fields. | Read JSON by key, allow additional fields and handle null values. CSV column names can depend on the model. Read headers and units. |
| Editable models | NERDSS `.inp`, `.mol`, coordinate files and the `groove-model/1` snapshot. A restored snapshot creates a new project. | Keep all original files. A new incompatible snapshot format needs a new identifier and upgrade instructions. An unknown format is rejected. |
| Simulation data | Keep the existing readers, native restart semantics, model profiles, random stream selection and time axes. | Save the producing program and records. Forward reading by an older program and arbitrary combinations of checkpoints, systems or modes are outside the guarantee. |
| Python | `groove-nerdss` installs `import groove`. Preserve documented functions, classes, data units, return conventions and optional feature boundaries. | Select the matching [wheel](platform-support.md) and extras. Internal `_native` symbols, private modules and upstream package internals can change. |
| Execution | Serial, Rayon, MPI adapters, deterministic and distributed modes keep their documented execution rules. | Keep the MPI implementation and version, adapter, rank count, workers, launcher, hardware and transport. Match the program to the runtime. |

New diagnostics include `package_revision` in `groove doctor --json`.
A packaged installation can supply this value from `BUILD.txt`. A local
build may report `null`. Keep both the version and the full commit.

The native Rust crates are implementation components. This policy does
not freeze Rust module layouts, GUI widget positions, debug logs,
unpublished scripts, third-party ABIs or preview system support.
The desktop, Python wheel and MPI archive have separate platform records.

### Python environments

The base interface covers `ModelProject`, `check_model`, `discover` and
`analyze`. Optional analysis, movie and plotting features may need
additional packages. For owners of historical scripts, `Analyzer`,
`Simulation`, `render_trajectory_movie` and `convert_simularium` have
routes independent of ioNERDSS. Full support for the other 12 original
names still needs the optional ioNERDSS 2.2.5 environment. This includes
the full `System` builder. Use `SystemRecords` for supported saved data.
See [migration guidance](migrating-from-ionerdss.md) before changing
environments. Keep the old virtual environment until you check the new one.

### Replays and continuations

A replay uses the original inputs, initial coordinates, profile and seed.
For independent replicas, retain each effective stream. Seeds 0 and
4357 select the same stream. A continuation reads the saved state and
random stream. Its endpoint is an absolute iteration. Preserve each
segment, the parent checkpoint and any merge inputs. Use the
[native guide](studio-restart.md) or [batch example](reproducibility.md).
Historical C++ restarts require the matching historical files. For MPI,
use the [documented checkpoint route](../rust/mpi/README.md) for the
particular execution mode and rank change. Do not mix MPI libraries.

## Back up and restore a study

1. Wait for a complete checkpoint. Copy the whole project to separate
   storage, including hidden project settings, inputs, template files,
   coordinates, parameter changes, PBS scripts and any external paths
   referenced by the project. Archive any custom executables separately.
2. Keep each replica directory, its `run.json`, logs, `DATA` files,
   `restart.rsdat` and previous segments. Include exported CSV files,
   figures and `provenance.json`. A portable model snapshot contains
   the input for a fresh run. Only a checkpoint carries the running state.
3. Save the package, `BUILD.txt`, checksums, `groove doctor --json`
   inventory, optional dependency versions and the record of submitted
   jobs. Verify the backup by reading it back in a new directory.
4. Install the new version beside the old one. Check the [first project](first-project.md),
   then open a copy of your old data. Review absolute paths, compare
   the last recorded time, units and counts, and check the copied input.
5. Continue a copy into a new directory. Compare a known overlap or an
   uninterrupted control with the same profile. For a deterministic run,
   check recorded scientific values and checkpoint agreement. For
   stochastic ensembles keep the original sampling and statistical tests.
   Report unexplained differences with both build records and input
   identifiers. Keep the original installation and files available for
   rollback throughout the comparison.
