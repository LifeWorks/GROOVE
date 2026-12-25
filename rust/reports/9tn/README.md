# Entry costs in the two-node profiles

PBS 358545 used archived [9oa](../9oa/README.md), [9pa](../9pa/README.md),
[9qa](../9qa/README.md) and [9ra](../9ra/README.md) rank reports.
All 96 full medians agree with their original summaries over 288
repetitions and 13,440 rank steps. Of 121 individual rank-step waits
over 20 ms, 95 are on the first step. Both models show this effect.

Four ranks with one worker each on the 1,024-particle rigid model give
the following [diagnostic results](phases.tsv). Times are milliseconds.

| Round | All 20 | First | First wait | Later 19 | Full speedup | Later speedup |
|---|---:|---:|---:|---:|---:|---:|
| 9oa | 127.674 | 11.738 | 7.202 | 116.831 | 2.2223 | 2.3036 |
| 9pa | 133.248 | 13.684 | 9.077 | 118.596 | 2.1395 | 2.2828 |
| 9qa | 952.178 | 828.274 | 825.492 | 116.880 | 0.2989 | 2.3089 |
| 9ra | 898.315 | 780.877 | 776.342 | 119.530 | 0.3133 | 2.2361 |

Each duration is a separate median of three rank maxima. The maxima
may come from different ranks. Use the full 20-step results for P11.
The shorter windows locate a delay, but cannot distinguish file setup,
rank arrival times and MPI progress. Measure those separately on the
same physical model before choosing a change.

```sh
python3 -B rust/reports/9tn/verify.py
```
