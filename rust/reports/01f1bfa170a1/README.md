# Rust verification report for 01f1bfa170a1

The solver was tested at `581e1d1d8705bd97c092aa8d3ff0813252eac0d8`.
The subsequent reader build `01f1bfa170a1298fce0f91fd999b197da98ab822`
keeps the same solver and MPI source. Its code changes are in
`nerdss-data`. The cluster used x86_64 Linux, Rust 1.100.0 and Open MPI
4.1.8 on 2026-12-16. All job numbers have the suffix `.bcm11`.

## Solver results

- Job 313481 [verified the solver and job inputs](solver.txt). The
  release suite passed 469 tests (313477). The original serial and MPI
  archive jobs were 313478 and 313479.
- MPI tests (313471) and all 23 [primary cases](validation.tsv) (313472)
  passed through step 10 at their original populations. They cover
  serial and four-rank runs and resuming a two-rank checkpoint at step 3.
- Of 68 [secondary inputs](other.tsv), 66 passed a one- or two-update test
  (313473). Two expected rejections are recorded. See the [input
  diagnosis](../2c5403a6df37/README.md#why-two-entries-are-blocked).
- All 38 serial C++ exchange cases passed (313474). The 200-step
  planar test (313476) checked imports at 90, 95 and 100. The first
  submission (313475) omitted the reference job ID and stopped before
  running a comparison.
- [All 92 seeded trials](continuation.tsv) (313480) matched uninterrupted
  Rust runs through step 200. [All 92 upgrades](upgrades.tsv) (313482)
  from step 97 of 2c5403a (313216) retained exact terminal checkpoints,
  coordinates and counts. These are restart tests within Rust.

## Original two-state schedule

Job 313483 ran the original 108-particle input with seed 123. All
19,999,999 updates completed. A split at 10,000,000 preserved all
40,001 time samples, terminal coordinates and the native checkpoint.
See the [output hashes](states.sha256) and [nine observations](states.tsv).
The count of particles in the second state finished at 63. Its expected
mean is 72.14. All nine checks passed the prespecified bounds.
One seed cannot establish long-run agreement of distributions.

The unmodified optimized C++ build of 8159fc9 (312328) matched all 201
sampled count rows through update 100,000. Later updates were checked
only in Rust. The uninterrupted Rust run took 369.98 seconds with
2,560 KiB peak RSS on n068 while the split run used a second core.
The [test procedure](../../TESTING.md#full-two-state-schedule) includes
the exact PBS command.

## Reader, MPI and release archives

The clean release suite passed all 473 tests with no ignored tests
(313488). The new reader selects multiple count columns and named
compositions. The [reader tests](../../TESTING.md#multi-column-reader-regression)
include an eight-column historical Python comparison. Both the MPI
tests (313491) and the 23-case serial and MPI suite (313492) passed
again using the reader revision.

The final local archives are under the following directories.

| Variant | Directory under target/pbs | File |
| --- | --- | --- |
| Serial | `313497.bcm11` | `nerdss-rs-01f1bfa170a1-x86_64-unknown-linux-gnu.tar.gz` |
| Open MPI 4 | `313495.bcm11` | `nerdss-rs-01f1bfa170a1-x86_64-unknown-linux-gnu-mpi.tar.gz` |

See the [archive hashes](archives.sha256) and [binary hashes](binaries.sha256).
The serial solver is identical to the binary in 313478. Initial archive
jobs 313489 and 313490 passed functional tests. The MPI binary in 313490
contained the local build path. An updated [packaging script](../../pbs/package.pbs)
built the final archives from the pinned 01f1bfa revision. Use the script
from this report's commit to reproduce them. PBS jobs 313495 and 313496
on n078 used separate work directories and produced byte-identical MPI
archives. This is a same-toolchain check. The
[procedure](../../TESTING.md#rebuilding-mpi-packages-in-independent-directories)
also compares rank and serial outputs.

## Rechecking the results

From the repository root run the first command to verify the saved
tables without the job directories. The second also needs the original
PBS directories on this cluster.

```bash
bash rust/reports/01f1bfa170a1/verify.sh
bash rust/reports/01f1bfa170a1/verify.sh --local
```

The [compatibility guide](../../COMPATIBILITY.md) describes the limits
on supported geometries, legacy checkpoints and distributed ownership.
The original C++ build is still available and remains the default.
