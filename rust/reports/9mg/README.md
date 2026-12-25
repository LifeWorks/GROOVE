# Seventh common revision after maintenance

All [433 PBS producers](receipts.tsv) on `d42e60319858fe862514b603d11011e2bf38fb80`
finished with the expected exit codes. 417 returned zero and 16 returned
nonzero. There were no interrupted attempts. The [scheduler records](scheduling/decisions.tsv)
cover 100 jobs on capybara, 156 on craven, nine on maggard and 168 on zeke.

**The strict review and the Git replay both returned 1.** Of
[633 tables](comparison.tsv), 614 matched directly, 17 matched after
the predeclared timing and placement exclusions, and two changed.
One additional [test count](decisions.tsv) changed. [348010](reviews/348010.log.txt)
and [348011](reviews/348011.log.txt) reproduce the same three differences.

* [#367](https://github.com/LifeWorks/GROOVE/issues/367) affects
  347830 and 347833. Both original and diagnostic comparisons changed
  eight saved pose digests for seven starts. The [adjacent revisions
  and 98 checkpoint comparisons](../9nf/README.md) show where
  `54410234` preserves an existing carrier during addition. The original
  return decisions and the count series are unchanged.
* [#370](https://github.com/LifeWorks/GROOVE/issues/370) affects 348000.
  The [selected tests](selection.tsv) include all 12 names in 346877
  and the distributed compartment label check added by `097ec2e8`.
  [All 13 passed](348000.log.txt). Keep the original plan at 12.
* [#371](https://github.com/LifeWorks/GROOVE/issues/371) affected the
  generation of the [stage index](priorities.tsv). `864351bf` selects
  348010 by its submitted stage and mode, retaining its original label
  and excluding the 9lf replay 347431. It reproduces the earlier 78
  assignments unchanged.

## P0–P11 evidence

The [106 assignments](priorities.tsv) include revision, job, queue,
exit and tables. Among the overlapping suites are 849 serial, 738
functional, 52 spatial, 15 rigid region, 15 plane and 42 implicit
surface tests. Keep [#101](https://github.com/LifeWorks/GROOVE/issues/101)
open for the remaining model and statistical work.

| Stage | Selected PBS jobs | Evidence |
|---|---|---|
| P0–P4 | 347472, 347473, 347516, 347531, 347532, 347872, 347874, 347899, 347903 | Serial, workers, continuations and downstream programs |
| P5–P6 | 347587, 347589, 347785, 347827, 347829 | Migration, legacy peers, hybrid layouts |
| P7 | 347564, 347586, 347479 | Sparse exchange, offline serial build, live peers |
| P8 | 347474, 347478, 347496 | Spatial snapshots and regional transfers |
| P9 | 347572, 347594, 347497, 347904, 347906 | Reversible encounters, transfers and successive edits |
| P10 | 347626, 347641, 347662, 347539, 347484, 347487 | Output, sparse traces, load and repartitioned additions |
| P11 | 347471, 347493, 347480, 347482, 347608, 347614 | Two-node profiles, paired intervals and restarts |

[230 of 231 intervals](statistics.tsv) passed. The original mixed planar
case 347608 remains 27/28 under [#208](../9fd/README.md). The independent
347614 study remains 21/21. The new [transfer](../9ll/README.md) and
[localization](../9lw/README.md) ensembles passed 22/22 and 10/10.

## Four ranks on two nodes

Both [rigid](rigid/summary.tsv) and [reactive](reactive/summary.tsv)
runs used [two AMD EPYC 7662 nodes](rigid/hardware.txt) n045 and n046.
Strong speedup uses one process with the same number of threads.
Communication, wait and peak load relative to the mean refer to the
strong case. In the one-thread rigid weak run the maximum was
1,477.587 ms and the median 205.086 ms.

| System | Threads per rank | Strong ms | Speedup | Efficiency | Communication | Wait | Peak load | Weak efficiency |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1,024 rigid | 1 | 128.107 | 2.2387 | 55.97% | 40.370% | 36.697% | 1.2734 | 68.99% |
| 1,024 rigid | 2 | 102.889 | 1.7820 | 44.55% | 47.512% | 42.805% | 1.2734 | 63.01% |
| 2,048 reactive | 1 | 707.488 | 2.6051 | 65.13% | 21.173% | 20.619% | 1.0430 | 60.71% |
| 2,048 reactive | 2 | 589.693 | 2.5624 | 64.06% | 21.717% | 20.826% | 1.0430 | 59.01% |

On the [clustered workload](balance/summary.tsv), conditional cuts
reduced the four-rank peak population from 512 to 128. Mean step time
fell from 83.249 to 36.606 ms. Two workers per rank took 41.626 ms.

## Reproduction

Use [the base](../9ig/raw.zip) and [incremental archive](delta.zip)
for 1,489 files with 1,147 distinct payloads. Choose an available queue
for the replay. Expect the final PBS job to exit 1 with the three
differences above. The four local checks should succeed.

```bash
python3 -B rust/tools/round_review.py 9mg --check
python3 -B rust/tools/round_review.py 9mg --ledger
python3 -B rust/tools/round_priorities.py 9mg --check
python3 -B rust/reports/9mg/selection.py | diff -u rust/reports/9mg/selection.tsv -
qsub -q "$Q" -v REVISION=1e2e4e5407b9d491c64e141546ee6c82263ab937,STAGE=9mg,MODE=replay rust/pbs/regression_round.pbs
```
