# Fifth common revision after maintenance

[385 producers](receipts.tsv) at `0e94f674bb970bbbe1104bd624882addc7907991`
finished with 362 zero and 23 nonzero exits. The [frozen plan](plan.tsv)
expected 16 of the latter. All seven unexpected failures remain in
the original ledger. There were no interrupted attempts. The five
queues were compared at submission time. Jobs ran on craven (162),
maggard (40) and zeke (183). [#324](protocol.md) records the prior
launch evidence used by the scheduler.

[346809](reviews/346809.log.txt) and [346810](reviews/346810.log.txt)
both report the same 20 changed outcomes and exit 1. Of [551 tables](comparison.tsv),
518 match directly, 17 match after the predeclared timing and placement
exclusions, and 16 differ. Six failures affected only the exit code.
The worker failure changed one table as well as its exit. The checks
include 806 serial, 696 functional, 50 spatial, 12 rigid region, 26
mixed-body, five population-edit and 18 batch-metadata tests. The
test sets overlap.

## Follow-up evidence

| Issue | Jobs with changed outcomes | Changed tables | Unexpected exits | Evidence |
|---|---:|---:|---:|---|
| #319 | 2 | 2 | 1 | [9ks](../9ks/README.md) restores the old spelling of the primary rate. 346563 changes only writer or history identities. The corrected 346811 matches 432 segments and 960 components. |
| #320 | 1 | 1 | 0 | [9ku](../9ku/README.md) verifies all 47 changed two-site component records. |
| #322 | 9 | 9 | 1 | [9kw](../9kw/README.md) isolates the release shift and intermediate contact changes. The corrected worker passes 432 rows. |
| #325 | 8 | 4 | 5 | [9ky](../9ky/README.md) checks all 666 regenerated steps and the raw records for new contacts in fresh and resumed simulations. |

The [individual decisions](decisions.tsv) and [updates](updates.tsv)
retain the original comparisons. The [199 statistical intervals](statistics.tsv)
include 198 passes. The failure remains in the planar series at 27/28
in 344574 (#208). It is separate from the changed outcomes. The
earlier strict and diagnostic reference results remain in force.

## Timing

All four-rank cases used n045 and n046. Strong speedup compares with
one rank at the same thread count. The tables report median elapsed
time and communication including waiting. See the [rigid profiles](rigid/summary.tsv)
and [reactive profiles](reactive/summary.tsv) for all layouts, ranges
and weak scaling. The one-thread reactive maximum reached 1,342.767 ms
at four ranks. Retain this observation when interpreting the median.

| System | Threads per rank | Strong ms | Speedup | Strong efficiency | Communication | Wait | Weak efficiency |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1,024 rigid | 1 | 129.611 | 2.1884 | 54.71% | 39.837% | 36.150% | 68.81% |
| 1,024 rigid | 2 | 104.908 | 1.7563 | 43.91% | 47.692% | 42.821% | 62.16% |
| 2,048 reactive | 1 | 710.273 | 2.5618 | 64.04% | 37.783% | 37.316% | 59.04% |
| 2,048 reactive | 2 | 605.041 | 2.4938 | 62.35% | 23.029% | 21.929% | 60.59% |

On [the clustered case](balance/summary.tsv), conditional partitioning
reduced the four-rank peak from 512 to 128 and mean step time from
82.165 to 36.243 ms. The hybrid case took 26.769 ms. These results
depend on workload and placement.

## Reproduction

[Git replay](reviews/queue.tsv) combines the [9ig base](../9ig/raw.zip)
and [delta](delta.zip). It verifies 1,313 files with 1,005 distinct
payloads, including all 551 tables. Select the current queue first.
The exact historical command must still exit 1 after verifying all
three timing profiles and the comparisons.

```sh
python3 -B rust/tools/round_review.py 9kq --check
python3 -B rust/tools/round_review.py 9kq --ledger
qsub -q "$QUEUE" -v REVISION=dc57d9fae185a8ee0bd04bc5608767029c58d3e1,STAGE=9kq,MODE=replay rust/pbs/regression_round.pbs
```
