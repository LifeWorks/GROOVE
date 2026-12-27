# Legacy C++ support and reproducibility

GROOVE maintains the [Rust implementation on main](../README.md).
Routine C++ fixes and new C++ features ended on 27 December 2026 UTC.
Existing C++ commands are still available to reproduce previous results.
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

Shared input questions remain open. [#459](https://github.com/LifeWorks/GROOVE/issues/459)
requires an authoritative interpretation of three older archives.
[#529](https://github.com/LifeWorks/GROOVE/issues/529) needs the intended
`pip2.mol` template. The explicit template used in the
[input register](../rust/reports/9va/inputs.tsv) enabled one parent case.
[#530](https://github.com/LifeWorks/GROOVE/issues/530) still needs the model
author to resolve conflicting release rates in the other case. Preserve
the originals and check any corrected inputs independently.

## Before removing C++ from the active tree

The [offline serial build](../rust/pbs/serial_offline.pbs) used a Rust-only
source subset in PBS 373645. The [Rust MPI adapter](../rust/mpi/build.rs)
uses system Open MPI 4. The old C++ solver is not required to run either.
Removing files today would still disrupt other workflows.

1. Decide where the original Make and CMake targets and
   [C++ build checks](../.github/workflows/c-cpp.yml) will run. Point
   legacy builds to an explicit revision before retiring those paths.
2. Separate comparisons that already extract [the original revision](../rust/pbs/reference.pbs)
   from jobs that copy [current C++ sources](../rust/pbs/fiber_many.pbs).
   Preserve each reference revision and any diagnostic patches. Ensure
   compute jobs can access those sources in an offline checkout.
3. Retain the small [MPI comparison programs](../rust/pbs/legacy_domains.pbs)
   and their headers separately from the retired simulator. Check links
   to original sources in documentation and historical reports.
4. Verify a fresh Rust-only checkout with the serial and optional parallel
   runners, native restarts, legacy import fixtures and downstream tools.
   Reproduce a pinned C++ comparison independently before removing the
   active copy. Keep archived reference outputs and the tag available.
