# Strong and weak scaling with reversible reactions

[PBS 330393](receipts.tsv) on maggard ran the [registered protocol](protocol.md)
at `5fc01b9e9e6fd4eb9316c792bea24ea189398004`. It completed 36 timed
launches. All nine earlier P11 statistical protocols remain
separate from this performance measurement. This run adds a reversible
model to the previous free-motion scaling evidence.

Both [hosts](hardware.txt) use AMD EPYC 9654 processors. The
[allocation](allocation.txt) supplied four cores on each of n100 and n097.
Ranks 0 and 1 run on n100. Ranks 2 and 3 join them on n097 in the
four-rank runs. The [MPI](binding-4-1.txt) and [hybrid](binding-4-2.txt)
processes use one and two cores per rank respectively. See the
[build](build.txt), [jobs](queue.tsv) and [live queue choices](scheduling/decisions.tsv).
The scheduler recorded zero elapsed time despite start and end stamps
214 seconds apart. The timing data below come from the solver clocks.

| Ranks × threads | Strong median ms | Speedup | Strong efficiency | Weak median ms | Weak efficiency |
|---|---:|---:|---:|---:|---:|
| 1 × 1 | 1431.423 | 1.000 | 100% | 587.331 | 100% |
| 2 × 1 | 776.186 | 1.844 | 92.2% | 776.380 | 75.7% |
| 4 × 1 | 562.130 | 2.546 | 63.7% | 1000.319 | 58.7% |
| 1 × 2 | 1233.642 | 1.000 | 100% | 508.135 | 100% |
| 2 × 2 | 680.634 | 1.813 | 90.6% | 683.445 | 74.4% |
| 4 × 2 | 475.729 | 2.593 | 64.8% | 866.257 | 58.7% |

**Communication and variation.** At four ranks the strong cases exchange
5,156,520 bytes per run, the weak cases 5,239,639 bytes. The peak particle
load is 1.043 and 1.037 times the mean, respectively. The
[summary](summary.tsv) includes the full range. On four ranks, summed
wait time accounts for 47.6% of weak MPI rank time and 49.4% of weak
hybrid rank time. The second MPI repeat takes 3,930.9 ms with 71.5%
waiting and the third hybrid repeat takes 4,815.2 ms with 72.7%
waiting. The other four weak repeats spend 9.8–11.4% waiting.
All repeats are retained. These data do not determine the cause of
the slow runs. Each [collective profile](collectives.tsv) has zero
gather and broadcast calls. The all-to-all exchanges and convergence
flags are included in the timings.

**Physics and reproducibility.** Every trajectory at the same N has the
same merged frame and event hashes. The 2,048-particle runs record 1,487
associations and 1,019 releases, leaving 468 pairs. At four ranks they
include 44 cross-domain bindings and 131 migrations of bound pairs.
The 4,096-particle cases include 59 cross-domain bindings and 123
migrations. The [driver](../../pbs/reaction_scale.py) checks conservation
on every step and reciprocal partners on the three retained frames.
The [archive replay](check.py) verifies the [84 rank runs](timings.tsv),
[1,680 rank steps](steps.tsv) and 420 process-level counters. See the
[reproduction commands](../../TESTING.md#reactive-strong-and-weak-scaling).
