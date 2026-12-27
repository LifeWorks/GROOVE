# Legacy C++ support and reproducibility

GROOVE maintains the [Rust implementation on main](../README.md).
Routine C++ fixes and new C++ features ended on 27 December 2026 UTC.
The original command names and build files are available in the tagged checkout.
The tag records a repository snapshot and makes no release or correctness claim.

## Which revision to use

| Purpose | Revision |
|---|---|
| Recover the combined tree at the maintenance transition, including later C++ compatibility changes | [legacy-cpp-final](https://github.com/LifeWorks/GROOVE/tree/legacy-cpp-final), commit [0b2fe8e9](https://github.com/LifeWorks/GROOVE/commit/0b2fe8e9f0bf6c094efadc820ae33c0540df8092) |
| Reproduce the original reference in the [acceptance report](../rust/FINAL_ACCEPTANCE_REPORT.md) | [8159fc90](https://github.com/LifeWorks/GROOVE/commit/8159fc90acb159941f596a2b47c04492925f24e6) |
| Reproduce the accepted Rust solver | [7a1c86ea](https://github.com/LifeWorks/GROOVE/commit/7a1c86ea24b90a72f7442249af3c839e76d18c6e) |

Some comparisons use separate observation builds or pinned drivers.
For a particular experiment follow its report, including the exact
revision, build options, inputs, seed and cut points. Keep the original
archives. A corrected or instrumented reference can give different results.

## Reproduce a legacy run

Fetch the tag in an existing clone. The following commands create a
separate checkout without changing the current branch or local edits.

```bash
git fetch origin tag legacy-cpp-final
git rev-parse 'legacy-cpp-final^{commit}'
git worktree add --detach ../GROOVE-legacy-cpp legacy-cpp-final
cd ../GROOVE-legacy-cpp
```

The printed revision should be `0b2fe8e9f0bf6c094efadc820ae33c0540df8092`.
Choose a fresh directory if that worktree path is already used. On
Kodiak build and run inside a PBS allocation. Use a C++ compiler, GNU
Make and GSL. The parallel build also needs MPI. In this separate
checkout, run `make serial` for `bin/nerdss` or `make mpi` for
`bin/nerdss_mpi`. Build the two variants in separate clean trees or
use `make clean` between them. The [archived instructions](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/README.md)
provide historical context. Both build targets are in the tagged tree.

Use a fresh run directory with matching templates. A serial run uses
`nerdss -f parms.inp` and a parallel run uses
`mpirun -np 2 nerdss_mpi -f parms.inp` with the selected binary on `PATH`.
For serial compartment restarts keep `rng_state` with `restart.dat`.
For the original reversible single-body case, provide the missing
parameters with `nerdss -r restart.dat -f original.inp`. The tagged reader
accepts the self-contained `TX1` variant via `nerdss -r restart.dat`.
Check the [serial exchange guide](../rust/SERIAL_EXCHANGE.md) and
[legacy MPI entry points](../rust/mpi/LEGACY_ENTRY.md) before migrating
a run. Incomplete rank files may lack the state to reconstruct a full run.

## Known issues

The [issue audit](../rust/ISSUE_RESOLUTION_AUDIT.md) keeps a separate
record of verified fixes and maintenance decisions. A `legacy-cpp` label
and a GitHub closure reason of `Not planned` preserve the original defect
report and validation evidence. A maintenance closure makes no claim
that the model was corrected. Cite the original issue and pinned report
when a legacy discrepancy matters to an analysis.

Two shared input questions remain open. [#459](https://github.com/LifeWorks/GROOVE/issues/459)
concerns three older archives. The [historical inventory](../rust/reports/9wm/historical.tsv)
shows only five geometry fields and seven template flags. The reader at the
time the samples were added already required seven and eleven. An earlier
layout used the shorter field counts. These counts alone do not establish
the file version, omitted values or a valid continuation.

The [shared template repair](../rust/reports/9acg/README.md) addresses
[#529](https://github.com/LifeWorks/GROOVE/issues/529) and preserves native
checkpoints from the explicit lookup in the [original input register](../rust/reports/9va/inputs.tsv).
[#530](https://github.com/LifeWorks/GROOVE/issues/530) still needs the model
author to resolve the conflicting rates in the parent macro input.

## Comparison jobs after the archive

Rust simulations, tests and installations use the current source tree.
For a historical comparison, use a full Git clone on the shared filesystem.
Fetch the tag and history on the submission host before submitting a job.
For a shallow checkout, first run `git fetch --unshallow origin`. Check the
two reference objects from the repository root.

```bash
git fetch origin tag legacy-cpp-final
git cat-file -e 8159fc90acb159941f596a2b47c04492925f24e6:EXEs/nerdss.cpp
git cat-file -e 0b2fe8e9f0bf6c094efadc820ae33c0540df8092:EXEs/nerdss.cpp
mkdir -p target/pbs-logs
```

Select a [PBS queue](../rust/TESTING.md#queue-selection) with free resources.
Set `QUEUE` to its name and submit the [short comparison](../rust/pbs/legacy_smoke.pbs).

```bash
qsub -o target/pbs-logs/ -q "${QUEUE:?set QUEUE}" -v REVISION="$(git rev-parse HEAD)" rust/pbs/legacy_smoke.pbs
```

[Source selection](../rust/pbs/legacy_source.sh) preserves commits that
contain the engine. For newer revisions it extracts the final combined
sources at `0b2fe8e9` into the job directory. Scripts explicitly using the
stock reference continue to use `8159fc90`. Compute nodes need no network
access. A downloaded Rust source archive cannot run these historical
comparisons on its own. Older diagnostic jobs may also need the inputs and
build products named in their original reports.

The remaining C++ files under `rust/pbs` and `rust/tests` are comparison
programs or test fixtures. The [manual GitHub workflow](../.github/workflows/c-cpp.yml)
checks out the fixed archive to build both historical executables. The old
Make, CMake and development container files live in that archive. Generated
C++ documentation and the original sample data are retained for reference.
