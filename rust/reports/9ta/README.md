# Twelfth common regression after maintenance

The [plan](plan.tsv) fixed 555 comparisons on
`22a1bed58ace805c205d9b6ddaf94f7d0d4adeb7`. All [jobs](receipts.tsv)
reached a terminal state with their planned exits, 532 zero and
23 nonzero. The [queue](queue.tsv) has 201 on capybara, 53 on craven,
130 on maggard and 171 on zeke. All five eligible queues were evaluated.
[All 21 selections](inventory/selected.tsv) matched the plan including
937 serial tests, 816 release tests and 69 spatial tests. The suites
overlap. The [P0–P11 index](priorities.tsv) lists 287 assignments.

## Strict and independent decisions

Both [361607](reviews/361607.log.txt) and the independent Git replay
[361627](reviews/361627.log.txt) returned 1. Of [879 tables](comparison.tsv),
859 match byte for byte and 17 match with the predeclared omissions.
All three changed tables concern point workers. [9us](../9us/README.md)
and [9ut](../9ut/README.md) independently reconstructed all 256 serial
changes using input order (#412). Keep the original differences.
Retain the corrected references for the next candidate.

| Worker output | Earlier job | Current job | Changed directories |
|---|---:|---:|---:|
| Sphere with dynamic points | 355522 | 359584 | 32 |
| Box population edits | 355941 | 359873 | 48 |
| Sphere population edits | 355963 | 359878 | 48 |

The three [interrupted jobs](attempts/issues.tsv) fall under #246.
Their [partial tables](prefixes.tsv) match the first 279, 183 and 144
lines of 359854, 359855 and 359857. See the [archive](interrupted.zip)
and [artifacts](interrupted.tsv) for the original launches.
The [PB1](../9sh/README.md) and [serial reader](../9tg/README.md)
controls now complete at their original limits.

The [scientific comparisons](statistics.tsv) pass 275 of 276 intervals.
Since 9nl reuses the fourteen samples from 9nj, this is 261 of 262
distinct comparisons. The original mixed-plane test 359187 remains at
27/28 under #208. Preserve the independent 21/21 in 359198. Repeating
the same seeds provides no new samples.

## Two-node measurements

[Reactive points](reactive/summary.tsv) and [rigid bodies](rigid/summary.tsv)
used n048 and n049, both AMD EPYC 7662. The strong speedup is relative to
one rank with the same number of threads. Placement, traffic, timings
and per-step counts are retained for both models.

| Model | Threads per rank | Four-rank strong median ms | Speedup | Efficiency | Communication | Wait | Peak load / mean | Weak efficiency |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Reactive points | 1 | 713.023 | 2.5542 | 63.86% | 19.270% | 18.727% | 1.0430 | 59.00% |
| Reactive points | 2 | 612.443 | 2.4431 | 61.08% | 42.347% | 41.825% | 1.0430 | 59.08% |
| Rigid | 1 | 132.420 | 2.1399 | 53.50% | 40.316% | 36.631% | 1.2734 | 68.57% |
| Rigid | 2 | 102.896 | 1.8038 | 45.10% | 46.626% | 41.772% | 1.2734 | 59.27% |

The [balance trial](balance/summary.tsv) reduced peak occupancy from
512 to 128 with four ranks using conditional cuts. With one thread per rank,
the sum of the slowest rank times over 12 steps fell from 61.493
to 27.819 ms. Both layouts
had 270 associations and 251 releases. The two-thread, four-rank
strong reactive trials range from 599.462 to 1210.818 ms. Keep that
spread with the reported median.

## Reproduce

Set `Q` from the current available resources and backlog.
The replay must report all three different tables and exit 1.

```sh
python3 -B rust/tools/round_priorities.py 9ta --check
python3 -B rust/tools/round_review.py 9ta --ledger
qsub -q "$Q" -v REVISION=f9f3ae9c64f93dc742bb06b7f31135ab5cf4ffd3,STAGE=9ta,MODE=replay rust/pbs/regression_round.pbs
```
