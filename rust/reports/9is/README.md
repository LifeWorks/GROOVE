# P11 rigid reaction regions across two nodes

The [protocol](protocol.md) fixes the 12 cells and three repetitions per
cell. Each of the three builds used the same driver `bc7cd88` and
the same pair of EPYC 7662 nodes, n045 and n046. For one and two ranks
only n045 ran the solver. Four ranks used both hosts. The [queue](queue.tsv)
retains both interrupted launches on n099/n100. Jobs 335555 and 335578
reached the hardware collection timeout [#263](https://github.com/LifeWorks/GROOVE/issues/263)
before measuring a step. Keep their logs and receipts.

| Variant | Solver | Completed job | Change |
|---|---|---|---|
| [Baseline](baseline/summary.tsv) | 32fab54 | 335468 | Dispatch the search within each region |
| [Workers](workers/summary.tsv) | bceb70b | 335590 | Split independent regions across workers, then commit in order |
| [Optimized](optimized/summary.tsv) | 757bb2c | 335607 | Keep retries and geometry searches on the enclosing worker |

Jobs 335553 and 335557 caught 14 first-step dispatches where two were
expected [#279](https://github.com/LifeWorks/GROOVE/issues/279).
The fix passed nine focused tests in 335574, 767 serial tests in 335576,
and 660 functional tests in 335586. The suites overlap. 335580, 335582
and 335584 match the prior 35 ordinary, five replay and 90 rate segments.
The physical digests, event counts and timing-independent work counters
agree across the three measured versions. There are 5,040 individual
rank steps and 1,260 collective profile rows in all.

## Timing

[All 12 comparisons](review/rigid.tsv) use the median of the largest
per-rank sum over 20 steps. Efficiency uses the same thread count at
one rank. The two-thread strong series at N = 1,024 gave these values.

| Ranks | Baseline ms | Workers ms | Optimized ms | Baseline / optimized | Optimized efficiency |
|---|---:|---:|---:|---:|---:|
| 1 | 552.525 | 191.933 | 184.539 | 2.9941 | 1.0000 |
| 2 | 319.168 | 122.651 | 115.409 | 2.7655 | 0.7995 |
| 4 | 239.648 | 125.982 | 122.771 | 1.9520 | 0.3758 |

Two ranks were quickest in this series. At four ranks communication
accounted for 50.189% and waiting for 45.967% of measured time. Waiting
is part of communication. Strong efficiency dropped from 0.5764 to
0.3758 at four ranks as the single-rank baseline got faster. With a
single thread per rank the four-rank strong median regressed from
147.297 to 153.187 ms. Two-thread weak efficiency fell from 0.6576 to
0.6083 at four ranks despite a decrease from 420.189 to 156.435 ms.
This is a fixed-seed measurement on one node pair. See
[9il](../9il/README.md) for the separate statistical experiment and
[9iu](../9iu/README.md) for concentrated populations.

[335639](review/335639.log.txt) and [335726](review/335726.log.txt)
recomputed the measurements using committed files. The second review
also verifies [9it](../9it/README.md). From the repository root run

```bash
python3 -B rust/reports/9is/compare.py | diff -u rust/reports/9is/review/rigid.tsv -
```
