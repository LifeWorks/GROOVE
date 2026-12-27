# Six-site side-anchor checkpoint exchange

Solver `093438f6446d21e3f5df84c52d86a900821522ba`, serial C++ reference
`8159fc9`, PBS queue `kevlishvili`. See the
[one-step example](../../README.md#six-site-serial-restarts) and
[PBS instructions](../../TESTING.md#six-site-serial-restarts).

## Exchange contract

The membrane model has one fixed population of six-site bodies in a
reflecting box. The irreversible capture rule lists the implicit
carrier first. The internal representation lists the soluble arm first.
Only the serial endpoints of that rule need reversing. Both polar
angles are zero, the normals match and no auxiliary tests are present.
The remaining five symmetric products include the inactive tip.
The original sampler, v14 format and overlap checks are unchanged.

The compact fixtures retain four bins after checking that every
discarded entry is empty or zero. They exercise a persistent bond,
a release, capture and motion after capture. Corruption tests cover
endpoint order, free carrier count, site and product IDs, component
anchors, matrix width and association counts. PBS uses all 500 bins.

## Two particles

| Check | Coverage | Result |
| --- | ---: | --- |
| Fresh Rust against continuous C++ | 19 cases × 10 updates | All 209 frames and 190 subsequent GSL states match |
| [Original inputs](imports.tsv) | 190 checkpoints | Direct import, native resume and serial re-import agree with continuous C++ |
| [Three-way C++ reload](paired.tsv) | 57 starts at 1, 2 and 5 | Original, converted and independently generated checkpoints give identical continuations |
| [Cross-mode recovery](parallel.tsv) | 19 cases × 5 modes | Split and uninterrupted final native checkpoints match byte for byte |

Each Rust import path checks 1,045 frames and 855 subsequent GSL states.
Update 10 is an endpoint check. The original reader comparisons
cover 418 post-start random states per input path. No printed
coordinate exceptions were needed. The empty observables file exists
in fresh C++ and Rust runs. C++ omits it on restart. All three stock
paths must agree on that absence, copy numbers, bound pairs, events,
transition and lifetime data, trajectories, final coordinates and RNG.

Only **5 of 57** original C++ reloads reproduce the final RNG of
uninterrupted C++. These are `capture` at 5, `surface4` at 1 and 2,
`surface8` at 2 and `wall` at 1. The flag in the paired table measures
this separate comparison. Use `restart.rsdat` for exact Rust recovery.

The single-node mode tests import update 1 and split at 8. They compare
each segment's output directory across serial, Rayon 1 and 4, MPI 4 and
hybrid 2 × 2, including returns to serial. MPI uses local contacts.

## What happened at step 10

For all four 200-body models at seed 123, the C++ center grid is
10 × 10 × 4 with cells 33.2 × 33.2 × 7.5 nm. After step 9 the centers
of bodies 8 and 14 lie in cells 164 and 365, with zero-based z indices
1 and 3. They occupy C++ slots 9 and 15 because slot zero is the
implicit carrier. Their d sites are only 3.931453 nm apart.

The [serial loop](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/EXEs/nerdss.cpp) visits only the same
and adjacent cells. Neither d site has a contact with the other
in the [recorded sweep input](probe.tsv). The original step 10
leaves those sites 0.857508 nm apart inside a 1 nm exclusion.
Rust's serial-neighbor option restricts the encounter search.
[Movement validation](../../src/assembly.rs) still checks proposed
positions and redraws both moves. This leaves 2.390756 nm between
the sites and advances the GSL cursor from 253 to 281.

The [probe](../../pbs/slab_probe.pbs) compiles an isolated copy of
the serial main against the reference objects. In the baseline run,
logging preserves the original XYZ and RNG. The second run calls
`check_bimolecular_reactions` once for this pair **after** tentative
motions are chosen and **before** the exclusion sweep. This preserves
the original selection draws. Both d sites acquire a contact.
All 11 printed frames and ten GSL states now match Rust for each
population. This diagnostic changes the C++ candidate list only
in that private run. It leaves the tracked C++ code untouched.

The [population checks](population.tsv) import updates 1–9 of
`kd1`, `kd10`, `kd100` and `kd500`. All 36 starts agree through
update 9 with stock C++ and through update 10 with the diagnostic
trajectory. Each path covers 180 original frames and 216 diagnostic
frames including the starts. All four overlapping original step-10
states are rejected before output creation. The four diagnostic
states are readable and retain the expected final XYZ and GSL bytes.
These short trajectories do not establish long-time statistics.

## Evidence and recovery

| PBS job | Purpose |
| --- | --- |
| 311340, 312084 | Serial executable and original slab traces |
| 315376 | Initial comparison assumed an empty file on C++ reload. All 57 reloads failed that file check. |
| 315377 | Early diagnostic inserted the pair before motion selection, changing the proposed moves. Excluded from the final comparison. |
| 315379 | Isolated baseline and late insertion for all four populations |
| 315380 | Complete two-body comparison after correcting the observables check |
| 315381, 315382 | Release suite and standalone MPI |
| 315383–315385 | Rayon, hybrid and clean offline serial builds |
| 315386 | Five-type regression against the [preceding archive](../ccdd768ba5fc/README.md) |
| 315387 | Cross-mode restart comparisons |
| 315388 | Population imports, overlap rejection and diagnostic replay |

All jobs from 315379 through 315388 passed. The release suite ran
514 tests. The five-type regression reproduced all 350 imports, 105
paired results and the exact archived rounding log.

The formal two-body job captured the solver before its local commit.
The [core hashes](core.sha256) match the archived release source.
Run `bash rust/reports/093438f6446d/verify.sh` from the repository
root. Add `--local` on the cluster to check retained jobs, compare
the five-type results and regenerate the compact fixtures.
