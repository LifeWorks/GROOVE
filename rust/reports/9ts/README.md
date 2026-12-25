# Rigid directory setup and full timing windows

Solver `f7390bfe` creates the parent directory once per rank. [359029](359029.log.txt)
used the same n048 and n049 nodes as [9tp](../9tp/README.md). The
[comparison job](review/359223.log.txt) recomputed 108 profile
summaries and verified all non-time fields and scientific digests
for the rigid runs, including 1,680 step records, 420 collective rows
and 252 startup records. [359039](cuts.tsv) matched all 36 changed-grid
segments from [9tq](../9tq/cuts.tsv) byte for byte. [359056, 359058
and 359061](receipts.tsv) passed space, serial and release tests.

The passive four-rank launch shows the following medians in milliseconds.
Each figure uses all three trials and takes a maximum over ranks first.
[All timings](review/compare.tsv) include the base and sync controls.

| Series | Threads | Open before | Open after | From entry before | From entry after |
|---|---:|---:|---:|---:|---:|
| Strong | 1 | 30.042 | 26.257 | 155.703 | 150.597 |
| Strong | 2 | 26.955 | 25.184 | 124.649 | 125.003 |
| Weak | 1 | 29.265 | 25.715 | 227.809 | 222.309 |
| Weak | 2 | 29.542 | 26.688 | 172.607 | 174.561 |

All four opening medians fell on these nodes. Durations including
the initial frame and all 20 steps were lower for the one-worker
trials and higher for the two-worker trials. The change removes
redundant calls without establishing an overall speedup. See the
[protocol](protocol.md) and [Git comparison](compare.py).
