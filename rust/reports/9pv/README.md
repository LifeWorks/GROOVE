# MPI call and payload comparison for point histories

[348892](348892.log.txt) compared the [9pr](../9pr) and [9pt](../9pt)
rank-local outputs using `6501b5fd` and the [predeclared checks](protocol.md).
Event files match exactly. Ownership before and after balancing,
convergence flags and all-gather call counts agree on each of 10,098
rank steps. The [918 paired segments](counts.tsv) include 153
zero-length imports. Repeated and resumed segments are counted here
because they incurred the measured traffic.

| Mode | Rank steps | Neighbor rounds before / after | Messages before / after | Bytes before / after |
|---|---:|---:|---:|---:|
| Contact state | 5,346 | 37,815 / 32,469 | 16,431 / 16,035 | 1,672,222 / 1,672,786 |
| Release | 1,782 | 11,656 / 11,656 | 6,037 / 6,244 | 912,576 / 924,790 |
| Turnover | 2,970 | 43,791 / 43,791 | 34,576 / 34,631 | 7,615,125 / 7,630,759 |
| All | 10,098 | 93,262 / 87,916 | 57,044 / 56,910 | 10,199,923 / 10,228,335 |
| Direct four-rank subset | 4,080 | 38,360 / 36,200 | 32,356 / 32,343 | 4,818,249 / 4,831,551 |

The first trial halo saves a full neighbor exchange at each contact
step. Across layouts the number of all-to-all calls summed over ranks
falls from 186,524 to 175,832. The other two models can report new
partners at a cost of nine bytes per destination. Total measured payload
rises by 28,412 bytes (0.279%). [Timings](timing.tsv) are observations
on different machines. Do not infer a speedup from them.

```bash
python3 -B rust/reports/9pv/check.py | diff -u rust/reports/9pv/summary.tsv -
```

To repeat the full measurement with [the PBS reader](../../pbs/rank_state_cost.pbs),
use the six jobs in the two queue tables while their original output
directories are available. For new runs regenerate both sets with the
same three modes and the recorded solver and driver revisions. Record
their IDs in separate reports along with the terminal receipts and run
tables. Point the PBS reader to those reports and pin that new driver.
Retain the six historical IDs and the two archived measurements here.
