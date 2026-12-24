# Same-step capture after a free state change on spatial owners

[Queue](queue.tsv), [receipts](receipts.tsv), [scheduling](scheduling/decisions.tsv)
and [summary](summary.tsv) cover 21 jobs. The serial and functional
suites overlap. The first solver `66dffdd` passed 762 and 658 checks.
The corrected solver `92ed8a1` passed 763 and 659.

As in the [serial controls](../9im/README.md), a free point may
bind using its new state in the same step. Each spatial copy uses
the channel 3 draw keyed by the original ID. The endpoint's owner
counts its switch even when a lower-ID partner takes ownership.
A released point must wait for the next step. For the 30 immediate
captures in the independent mixed-label one-rank controls, the
[checker](../../pbs/domain_coupled.py) verifies both original free
endpoints, the diffusion-weighted displacement, fixed normal, new
radius and order of the product. It also checks all repeated layouts
and shared observables. See the [per-layout counts](immediate.tsv).
[335393](335393.log.txt) retained the old assumption of a free
endpoint after every change ([#275](https://github.com/LifeWorks/GROOVE/issues/275)).
The verifier was updated at `76767f0`.

[335400](335400.log.txt), [335401](335401.log.txt) and [335402](335402.log.txt)
stopped on seed 1 of the mixed planar continuation after the step 6
rate update ([#276](https://github.com/LifeWorks/GROOVE/issues/276)).
At step 7 site 1 attempted the larger radius and then reverted.
It retained two trial encounters at 4.1231 and 8.0971 nm, the latter
outside the original reaction zone. The adjacent directories hold
the two frames and original step 7 shard for each geometry. The fix
discards the proposed records on either side of a reversed change.
The added test covers either ID order and a 4 to 2 rank restart.

| Case | Before | After | Segments |
| --- | ---: | ---: | ---: |
| Coupled and independent | 335395 | [335409](corrected_coupled/coupled.tsv) | 192 |
| Two states in a box | 335396 | [335410](corrected_catalytic_box/catalytic.tsv) | 128 |
| Two states in a sphere | 335397 | [335411](corrected_catalytic_sphere/catalytic.tsv) | 128 |
| Two partners in a box | 335398 | [335412](corrected_partners_box/partners.tsv) | 128 |
| Two partners in a sphere | 335399 | [335413](corrected_partners_sphere/partners.tsv) | 128 |
| A planar | 335400 | [335406](corrected_planar_a/catalytic.tsv) | 128 |
| B planar | 335401 | [335407](corrected_planar_b/catalytic.tsv) | 128 |
| Both planar | 335402 | [335408](corrected_planar_ab/catalytic.tsv) | 128 |

All 1,088 corrected segments passed. For the 704 that completed on
both revisions only checkpoint history counts changed. There are
284 fewer trial records in 122 segments, counting repeated checkpoints.
Frame, event, species and observable results agree for all 704.
Keep the old [9ig](../9ig/README.md) verdicts independently.

Run `python3 -B rust/reports/9in/check.py | diff -u rust/reports/9in/summary.tsv -`
at the repository root. The last six summary columns count only
the one-rank mixed trajectories. The first two counts after segments
use all repeated layouts.
