# Cluster thresholds, reversible turnover and archive exchange

Solver revision `df3662f93c713383bc580531bc255aa5033ee94a`.
These results apply to the models below. The native formats and stock
C++ sources are unchanged. Run `bash rust/reports/df3662f93c71/verify.sh`
from the repository root, adding `--local` to compare the retained
[PBS artifacts](../../TESTING.md#thresholds-turnover-and-compartment-exchange).

## Collision order and the 30-entry threshold

Across [80 trajectories](replay.tsv), the [516 sweeps](threshold.tsv)
with physical contacts matched the original ordered real endpoints,
step, RNG cursor and entry count. They included 148 virtual visits.
For all 68 redraws we checked step, substep, endpoints and both cursors.
All 800 numbered GSL states matched. Counts of 30 occurred 33 times
and counts of 32 occurred 193 times. Only the latter entered ten substeps.

In serial comparison mode, [#28](https://github.com/LifeWorks/GROOVE/issues/28)
required counting virtual visits and dropping outgoing lists cleared
by successful reactions. Real partners can still encounter a fixed
group. The 29 and 31 cases use controlled lists on a saved three-member
body, alongside 30 and 32. They test the strict threshold and relative
distances. These odd counts were not observed in the stock sweep set.
Native mode deduplicates pairs of particle and site IDs. The stock
compiler's behavior around [#1](https://github.com/LifeWorks/GROOVE/issues/1)
may differ across builds.

## Reversible attachment with births and removals

Each row covers seeds 1–64, 10,000 updates of 3 µs per seed and a
native restart at step 5,000. Every subsequent step matched its
uninterrupted snapshot. The three batches total 1,920,000 primary
updates plus 960,000 replay updates. Each seed starts with one body.
All batches use the same seed set, so comparisons across rates are paired.

| Off rate per second | Births | Removals | Bound body-steps / live body-steps | Completed spans | Still attached at end | Mean completed span in steps | Largest group |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [1,000](off-1000.tsv) | 115,755 | 114,629 | 93.04% | 0 | 1,140 | unavailable | 3 |
| [100,000](off-100000.tsv) | 116,055 | 115,975 | 67.30% | 2,814 | 90 | 314.15 | 2 |
| [1,000,000](off-1000000.tsv) | 115,299 | 115,308 | 4.07% | 2,941 | 3 | 6.42 | 1 |

A span starts at the first occupied end-of-step sample for a particle
and ends at the first subsequent unoccupied sample. Partial release keeps
the span open. A release and recapture inside a single update can go
unobserved. Censored spans are excluded from the means. No lifetime
estimate is justified for 1,000 per second. The first capture was
observed by step 10,000 in every trajectory.

Each batch expects 115,622.4 births. Removals use the cumulative
eligible unbound, unlinked particle count times 1 − exp(−0.3).
Expected totals were 114,236.18, 115,940.04 and 115,514.47. The
six-standard-deviation checks are diagnostics under the specified
conditional rates. They do not establish C++ equivalence for turnover.

There were 27,737 and 1,661 updates with prior real bonds and at least
one population edit in the first two batches. The [saved events](../../tests/fixtures/reversible)
exercise a trimer retaining both bonds during replacement of ID 1253
by ID 1257 and a last-anchor release coincident with two removals and
the birth of ID 1364. Retired IDs remain absent on native restart.

The [separate single-body controls](control.tsv) disable both population
channels to avoid the stock removal faults. At 100,000 and 1,000,000
per second, 32 seeds each ran 1,000 updates. All copy-number rows and
final GSL states matched stock. The batches recorded 109 and 2,340
last-anchor releases. One seed per rate never attached within this window.

## Archive exchange

The [exchange matrix](exchange.tsv) includes three v16 archives from
the 5,400-body plane. Starting at step 1, three captures occur at step
2 and a fourth at step 3. For [#27](https://github.com/LifeWorks/GROOVE/issues/27)
the serial sweep must retain consumed contacts, freeze propagated groups
and draw all six retry axes. The original cursor mismatch of 525 versus
5 at step 2 disappeared. Printed coordinates and subsequent numbered
RNG bytes matched continuous stock. Stock also resumed both step-1
inputs with matching trajectories and copy counts. This short test
does not cover 500,400-particle serial text exchange.

Rust imported 156 of 160 v17 C++ checkpoints. Four exterior centers
at steps 2, 7, 8 and 10 of outside3 violate a closed boundary
([#13](https://github.com/LifeWorks/GROOVE/issues/13)). Those are expected
rejections. For accepted archives, the direct and native continuations
match exactly. Text re-import preserves printed trajectories, reaction
tables and RNG. Terminal archives exercise the round trip only. Matching
random streams cannot prove identical wall behavior. Tests exercise
[template precision](https://github.com/LifeWorks/GROOVE/issues/26)
and [reset poses](https://github.com/LifeWorks/GROOVE/issues/29) after
actual transfers in both directions. Arbitrary rotated absolute coordinates
can lose low bits in the text representation.

**Stock C++ is unsafe for v17 reload.** All 16 original step-1 inputs and
16 Rust conversions returned −11 (SIGSEGV). The serial format omits
the selected interface, sigma, droplet density and diffusion. A private
[diagnostic reader](../../pbs/v17_reader.py) restores these from the
paired controls before C++ initialization. All [32 pairs](reader.tsv)
at steps 1 and 5 then completed with matching trajectories, copy counts,
event tables and stock RNG streams. This probe only supports cd1 with
sigma 1, site diffusion 1 and density 0.02. It leaves
[#25](https://github.com/LifeWorks/GROOVE/issues/25) open for the
production C++ reader. Preserve the original model and use native Rust
checkpoints for continuation.

## PBS provenance

All jobs below ran on kevlishvili. Original builds and traces come
from 311340, 312172, 312144, 312162, 315512 and 315530.

| Jobs | Result |
| --- | --- |
| 315583, 315584 | 240 v15 and 380 reduced v16 imports, 216 and 342 three-way C++ continuation checks |
| 315585, 315587, 315586 | Reversible turnover in increasing off-rate order |
| 315588 | Release replay of 80 trajectories and native reloads |
| 315607–315611 | 531 release tests including ignored cases, 21 MPI comparisons, 25 Rayon models at 1/2/4 workers, 21 hybrid restarts and seven returns to MPI, offline serial continuation |
| 315612, 315613 | Archive matrix and instrumented threshold comparisons |
| 315614, 315615 | Isolated C++ reader and paired single-body controls |

The 31558x jobs copied the working tree before the solver commit.
Subsequent changes affected a test, v17 reconstruction, CLI warnings
and documentation. The 31560x and 31561x checks used the committed
solver. The PBS input manifests preserve build provenance. MPI work
dispatch now scatters requests and gathers replies at rank zero.
Resident migration retains variable-length all-to-all routing. The new
collectives were checked for equivalence. No performance gain is claimed.
