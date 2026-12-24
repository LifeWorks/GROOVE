# Two-node sampling after host discovery failures

Use [900e662](queue.tsv) for the solver and driver. Discover the two
hosts with a 90-second limit on the same TCP and shared-node transports
used for timing. Require exactly one CPU description per allocated
host before sampling. Jobs 331120 and 333315 remain incomplete under
[#263](https://github.com/LifeWorks/GROOVE/issues/263). On the 9ig
revision job 335322 completed the original free diffusion control.
Keep those records separate from this follow-up.

The [two runs](receipts.tsv) used n045 and n046 with AMD EPYC 7662
processors. See the archived hardware and binding files under
[free](free/hardware.txt) and [reactions](reactions/hardware.txt).
Both PBS receipts show zero elapsed time despite distinct start and
end times. Use the measured solver timings for the comparisons.
Each series uses the median of three slowest-rank durations over 20
steps. The [free diffusion protocol](../9cl/protocol.md) uses 8192
particles for strong scaling and 4096 per rank for weak scaling. The
[reversible model](../9if/protocol.md) uses 2048 and 1024 respectively.
Each speedup compares with one rank at the same worker count.

| Four ranks | Strong speedup | Strong efficiency | Weak efficiency |
| --- | ---: | ---: | ---: |
| Free, one thread | 3.45 | 86.2% | 69.3% |
| Free, two threads | 3.17 | 79.3% | 50.2% |
| Reactive, one thread | 2.57 | 64.3% | 59.2% |
| Reactive, two threads | 1.79 | 44.9% | 59.1% |

Keep the slow observations, including 664.64 ms for one hybrid weak
free run. See [free summary](free/summary.tsv) and
[reactive summary](reactions/summary.tsv) for the ranges,
communication cost and peak imbalance. No rigid speedup follows from
these point workloads. The [review](335389.log.txt) checks 84 rank
timings, 1,680 steps and 420 collective rows per workload. It also
replays the separate rigid intervals. The [PBS inputs](reviews/queue.tsv)
identify the exact review version.

From the repository root run `python3 -B rust/reports/9ij/check.py | diff -u rust/reports/9ij/free/summary.tsv -`.
For the reactive comparison, copy `rust/reports/9if/check.py` and the
three reactive input tables into a fresh directory on a compute node.
The [capture script](capture.py) automates this for the archived runs.
