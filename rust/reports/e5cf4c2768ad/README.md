# Cluster checks, population changes and high-rate capture

The solver at `e5cf4c2768ad330d236e4599f7cf1555c9c2fdc5` reads and
writes the serial v15 model with cluster checks on or off. It also
exchanges checkpoints during growth from one body with no retired IDs.
For removals, use native `restart.rsdat` throughout. See the
[CLI examples](../../README.md#multi-anchor-serial-restarts) and
[PBS reproduction steps](../../TESTING.md#cluster-growth-and-high-rates).

## Serial controls

| Coverage | Imports at 1–10 | Three-way C++ starts at 1–9 | Cross-mode checks |
|---|---:|---:|---:|
| 23 fixed cluster cases | 230 | 207 | 115 |
| One growth case | 10 | 9 | 5 |
| Total | 240 | 216 | 120 |

The fixed cases cover random, far and near-wall starts, held seeds
1–11 and 123, escape seeds 1, 2, 3 and 123, and partial seeds 1–4.
The model gate accepts cluster checking for the v15 topology. The
header must agree with the model in both directions. The overlap
algorithm is unchanged. In C++ the cluster branch of
`check_overlap.cpp` handles a planar complex with potential contacts.
The Rust sweep builds pairs between different components. The 23
single-body cases test flag handling and ordered attachment state.
They cannot exercise a collision between two mobile components.

At update 5, `cluster_held10` has site order 3, 5, 4. At update 9,
`cluster_partial4` retains site 4 after site 3 leaves. The fixtures
also cover the last release and a two-body increase in one step.
The negative tests change the flag, total units, declared and live
counts, slot numbers, empty markers and removal order.

Each [import](imports.tsv) checks a direct continuation, native recovery
and a serial reimport. Each path covers 1,320 frames and 1,080 RNG
updates including the growth run. The tests compare printed coordinates,
five tables, the RNG stream and the appropriate site or population lists.
The native continuation also matches the direct native checkpoint.
C++ text stores absolute positions. Reconstructing relative offsets
can change their low bits. Raw native bytes are compared between
paths starting from the same state.

All 216 [stock reader comparisons](paired.tsv) agreed across the original
writer, Rust re-export and independent Rust writer. Only **8 of 216**
original C++ reloads reproduced the final GSL state of uninterrupted
C++. None of the nine growth reloads did. For instance, restarting
growth at step 2 puts new slot 4 at x = 0 at step 3. The original
continuous run gives 193.40323936 nm. The paired flag records this
separate uninterrupted comparison.

The [mode runs](parallel.tsv) start from the step 1 C++ pair, switch at
8 and finish at 10. Serial, Rayon 1, Rayon 4, MPI 4 and MPI 2 × Rayon 2
agree on output trees and on the final native bytes of the unsplit run.
Serial also resumes the hybrid midpoint.

## Identity through birth and death

Growth at seed 123 visits 1, 2, 3, 5, 5, 5, 5, 5, 5, 6 and 7 bodies.
The serial header retains the original `numComplexs = 1` and template
copy declaration. The live template count, molecule and component
records, removal pool and XYZ width change. Each body contributes
eight units. The carrier occupies slot 0. The importer checks all
these representations before accepting the state. The writer checks
the population at entry and before each publication.

The serial file lacks a next-ID watermark. Its compact slots cannot
distinguish an original body from a replacement in the same slot.
Import requires known provenance. Empty, deleted or noncontiguous
slots are rejected. Export after retirement fails even when the
population returns to the starting count. Native v15 keeps live IDs
and the next unused ID independently of storage position.

The two [turnover controls](turnover.tsv) use a source rate of 0.0005
and removal rates of 1e10 and 500000 per second. Both are empty at
step 3 and allocate ID 4 at step 4. The slower removal case retains ID 6
beside 7, goes empty again at 9 and creates ID 9 at 10. Across two cases
and ten steps, every newly observed ID was exactly in the newly allocated
range. Each step compared five execution modes, their output trees and
the RNG of the uninterrupted run. The endpoint and a return from hybrid
to serial were checked as well. These deletion tests use Rust. The
earlier stock run 312143 crashed on removal of the final body.

## Why the extreme rate changes the trajectory

The stress case sets the first three intrinsic rates to 10 million and
the reverse rates to zero. The [probe](flux.tsv) changes both GSL
integration tolerances in a private C++ object. The bisection threshold
remains 1e-5. With zero off rate both sides of the bisection comparison
are zero. The probe skips the integral multiplied by zero while retaining
the bisection steps and final integral. At the stock tolerance the probe
reproduced four stock trajectories and all 40 GSL states byte for byte.

The integrals are around 1.3–1.6 × 10⁻⁵. C++ multiplies each by four
times the planar rate and then by the free carrier density. This
amplifies errors by roughly 12,000. The default absolute tolerance
is of the same order as the integral.

| Relative diffusion | C++ 1e-5 | C++ 1e-9 | C++ 1e-10 | Rust |
|---:|---:|---:|---:|---:|
| 1.08 | 0.16577049 | 0.19053422 | 0.19053422 | 0.19053678 |
| 0.84 | 0.18536628 | 0.16101099 | 0.16101059 | 0.16101379 |

Rust keeps its existing disk solver. [Computed probabilities](probability.tsv)
differ from the tighter C++ values by less than 5 × 10⁻⁶ for these
two mobilities. The tighter C++ runs agree on all four trajectories,
tables and post-update random states. Rust matches these paths from
the start and on all 40 imports. [Attachment counts](rate.tsv) first
differ from stock at update 3 for seed 1, update 4 for seed 2, and
update 10 for seed 123. Seed 3 retains the same counts. This result
explains the observed discrepancy for the tested inputs. It does
not establish identical probabilities or long-time accuracy for
other rates.

## Audit trail

All new compute jobs used the kevlishvili queue. Jobs 311340 and
312144 supply the original C++ executable and standard cases.
Job 312139 supplies the historical high-rate controls.

| PBS jobs | Evidence |
|---|---|
| 315433 | Fixed cluster matrix using the working tree that became `b1de7ac` |
| 315434, 315435 | Initial probe timed out during redundant integrations. The zero-off simplification completed all three tolerances |
| 315440, 315441 | First growth and high-rate checks |
| 315442 | Final cluster and growth matrix |
| 315443–315447 | 523 release tests including ignored tests, standalone MPI, Rayon, hybrid and clean offline build |
| 315448, 315449 | Final high-rate comparisons and 220 imports of the two earlier non-cluster families |
| 315450, 315452 | Cross-mode serial exchange and native deletion tests |
| 315453 | Rebuild the stress inputs and stock controls from the ordinary 312144 suite |

Run `bash rust/reports/e5cf4c2768ad/verify.sh` to verify the compact
record. Add `--local` to check the original PBS logs, 63 core source
hashes, tables, source placement and extracted fixture pairs.
