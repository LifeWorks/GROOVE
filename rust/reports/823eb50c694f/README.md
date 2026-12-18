# Indirect and axial surface network restarts

Solver `823eb50c694f9eb1e8311774afbab92054e97c21`, stock serial `8159fc9`
with GSL, seed 123, PBS queue `kevlishvili`. See the
[example](../../README.md#indirect-and-axial-restarts) and
[reproduction commands](../../TESTING.md#indirect-and-axial-restarts).

## What each comparison measures

| Family | Models | Rust imports | Three-way C++ restarts | Stock reloads retaining uninterrupted GSL | Mode checks |
| --- | ---: | ---: | ---: | ---: | ---: |
| Indirect (`fel`) | 19 | 190 | 57 | 4 | 95 |
| Axial (`fela`) | 28 | 280 | 84 | 4 | 140 |
| Total | 47 | 470 | 141 | 8 | 235 |

**Rust reading the original checkpoints.** [Each import](imports.tsv)
uses the corresponding text and binary pair from steps 1 through 10.
The final printed XYZ, full GSL state and suffixes of the copy, pair,
event and observable tables matched uninterrupted C++. Native resume
at the import step gave byte-identical end checkpoints. Reimporting
Rust's conversion of the original pair gave the same final XYZ, RNG
and four tables. Step 10 exercises the state at the endpoint with
no additional draws.

**C++ reading three checkpoint pairs.** In each [paired test](paired.tsv)
the same unmodified executable loads its original pair, a Rust
conversion of that pair, and an independently generated pair from a
fresh Rust run. Start at steps 1, 2 and 5 except for `carry` (1, 5, 6)
and `chain` and `closure` (1, 2, 3). All three runs agree on final GSL
bytes and the four tables. Converted checkpoints reproduced all 141
stock reload trajectories byte for byte. Independently generated
checkpoints matched 125 trajectories exactly. The other 16 have
only the printed differences described below.

**RNG discontinuity.** Only 8 of 141 original C++ reloads finished
with the same GSL state as continuous C++. The `uninterrupted_rng`
column compares those two C++ runs. It says nothing about the
choice of writer. For exact continuation within Rust use
`restart.rsdat` with the same model and neighbor setting.

**Execution modes.** Import step 1 and split at step 8. Compare
serial, Rayon with 1 and 4 workers, 4 MPI ranks, and 2 ranks with 2
workers each. MPI uses local contacts. Each mode reads the preceding
mode's native file, with an additional serial read of the hybrid file.
Compare complete output directories on both sides of the split and
check [terminal snapshot hashes](parallel.tsv) against an unsplit
Rust continuation. These are single-node correctness checks.

## Six-decimal output

The [raw values](rounding.tsv) include 10 fresh trajectory differences
in 8 cases and 18 independently generated reload trajectory differences
in 16 cases. The latter include two repeated terminal frames. The
separate final XYZ files repeat two differences in each group, giving
32 rows. All printed changes are one unit in the last decimal place.
The largest absolute difference in the corresponding full precision
text coordinates is below `8.68e-9` nm.

The first trials 314915 and 314916 stopped comparisons at 16
generated-reload differences. The final jobs also check every fresh
frame. [The comparator](../../pbs/compare_network_xyz.py) restricts
differences to named cases, update, row and axis, recovers both raw
coordinates from the corresponding checkpoints, checks a `1e-8` nm
limit and requires each value to round to its own printed value.
Fresh C++ trajectories include a duplicate last frame, checked before
removal. Stock reload trajectories keep both copies. The comparisons between Rust modes have no rounding exception.

## Resumed intermediate frames

The [per-update audit](frames.tsv) checks 2,585 frames including
the imported steps, and 2,115 subsequent random states, for each
of direct import, native resume and serial round trip. Frame and
RNG columns count updates per path. All three paths produced
byte-identical printed trajectories and all post-import GSL files
matched the uninterrupted reference. In addition, all 1,034
post-restart GSL files from the C++ reloads matched across the three
input pairs at the corresponding update.

Strict comparison 314931 identified one additional printed difference
against uninterrupted C++. For `carry` starts 2 through 5, the y
coordinate of the third site on the first `f` at update 8 prints as
`-9.052688` instead of `-9.052687`. [All 12 observations](carry.tsv)
are within `3.45e-10` nm in the full precision files. Job 314932
enforces a `4e-10` nm bound on this one field and verifies every
other byte against the original trajectory. The endpoint checks
are still exact.

## Scope

Fixed populations in a reflecting box with a single implicit carrier
type, one or two direct binding types, at most one anchor per body
and an indirect partner. These controls exercise multiple auxiliary
sites, shared capacity, loop closure, sampling order, observable labels
and three rows of 20 event bins. Native v14 encoding is unchanged.
The ten-step controls with `--serial-neighbors` do not establish
long-time statistical agreement, default-search parity, five-type
transition tables or multiple anchors per particle.

## Reproduction and retained jobs

| PBS job | Purpose |
| --- | --- |
| 311340 | Stock executable, SHA-256 `293ab45e813a8a521d83504d3f84af5e3a35c7285d66ea276ab95246a58a017b` |
| 312062, 312072 | Original indirect and axial inputs, restarts and uninterrupted output |
| 314917, 314918 | Imports, fresh trajectories and three-way continuations |
| 314919, 314920 | Release suite (506 tests), clean offline serial build |
| 314921, 314922, 314925 | Rayon, hybrid and standalone MPI regressions |
| 314923, 314924, 314927 | Single-rule surfaces, two-site assemblies and typed assemblies |
| 314926, 314928 | v10 regression including planar and binding-order cases |
| 314929, 314930 | Cross-mode import and native resume |
| 314932 | Per-update audit of all three Rust paths and stock GSL files |

From the repository root run `bash rust/reports/823eb50c694f/verify.sh`
to verify file hashes, coverage and bounds. Add `--local` to check
the retained PBS outputs, core sources and five fixture pairs on this
cluster. Run `python3 -B rust/pbs/test_compare_network_xyz.py` for
the standalone coordinate comparator tests.
