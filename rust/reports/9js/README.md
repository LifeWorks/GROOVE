# Fourth common revision after maintenance

All 355 [registered producers](plan.tsv) at
`57a03f8b7993091074a7b47917f00f1c3f0ea8a1` reached their expected
terminal status. There are [339 zero and 16 nonzero exits](decisions.tsv).
The [queue selection](scheduling/decisions.tsv) produced 80 placements
on maggard, 173 on craven and 102 on zeke. Retain the separate
[seven interruptions](attempts/issues.tsv), six for #246 and one for
#247. The [interrupted archive](interrupted.zip) preserves 20 artifacts
including six partial tables. Completed statistical results were kept.

[341593](reviews/341593.log.txt) matched all 506 [tables](comparison.tsv).
489 match directly and 17 after the registered exclusions. The
[updates](updates.tsv) include 103 new or revised tables and retain
11 differences from 9ig. The overlapping controls include 790 serial,
681 functional, 50 spatial, 12 rigid region, five population edit and
20 mixed body tests. Later fixes to serial ID ordering, multiple sinks
and sources and [#309](../9kf/README.md) belong in the next revision.

The [statistics](statistics.tsv) retain 198 passing intervals out of
199. The one failed interval belongs to [#208](https://github.com/LifeWorks/GROOVE/issues/208)
in 338018. Retain the separate original and diagnostic results. Repeated
layouts use the same physical samples.

## Scaling

Both four-rank cases used n045 and n046. The table gives the strong
scaling median, speedup over one rank with the same threads per rank,
strong efficiency, mean communication and waiting percentages, and weak
efficiency. Waiting contributes to communication.

| Case | Threads | Median ms | Speedup | Efficiency | Communication | Waiting | Weak |
|---|---:|---:|---:|---:|---:|---:|---:|
| [Rigid](rigid/summary.tsv) | 1 | 154.218 | 1.8322 | 0.4580 | 67.336% | 65.284% | 0.2097 |
| Rigid | 2 | 143.734 | 1.2703 | 0.3176 | 75.291% | 72.982% | 0.5301 |
| [Reactive](reactive/summary.tsv) | 1 | 1108.632 | 1.6255 | 0.4064 | 40.471% | 39.984% | 0.3519 |
| Reactive | 2 | 606.381 | 2.4555 | 0.6139 | 22.347% | 21.489% | 0.5883 |

The rigid weak runs had maxima of 4803.352 and 3803.323 ms. Retain the
[raw timings](rigid/timings.tsv), [collectives](rigid/collectives.tsv)
and [partition results](balance/summary.tsv). Compare the full range
with [9jc](../9jc/README.md) before drawing performance conclusions.

## Replay

[341644](reviews/341644.log.txt) verified the archived decisions,
interruptions and three profiles using `d0917ecd`. The combined archive
contains 1,209 files with 916 distinct contents. The [base](../9ig/raw.zip)
and [delta](delta.zip) preserve all comparison tables. Check the
[review ledger](reviews/queue.tsv) for earlier partial runs. Select a
queue using current capacity before submitting the Git replay.

```sh
python3 -B rust/tools/round_review.py 9js --check
python3 -B rust/tools/round_review.py 9js --ledger
qsub -q "$QUEUE" -v REVISION=d0917ecd7bcd2bd6892a46594ee02e57ffae347a,STAGE=9js,MODE=replay rust/pbs/regression_round.pbs
```
