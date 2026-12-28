# Parallel performance review for GROOVE 0.4.0

The candidate targets two measured costs in reaction–diffusion simulations. Ordered contact routing was dominated by already occupied slots and the resulting merge. Distributed reaction searches were repeatedly indexing particles and exchanging trial positions that could not participate in a conflict. [Profiling and the call paths](PERFORMANCE_AUDIT.md) explain why simply adding ranks did little for the ordered writer. The large independent model still requires global RNG stream advancement for deterministic reproduction.

## Changes and independent controls

Each row compares the indicated implementation to its immediate predecessor on n048 and n049. Each side has one warmup and three timed repetitions. Percentage savings apply only to that row. The three improvements cannot be added or multiplied to predict performance. [Full evidence and input records](reports/9agt/README.md).

| Change | Implementation and scope | Builds, checks, paired timing | Wall before → after | Saved wall / solver |
|---|---|---|---:|---:|
| 1 | [Filter deterministic requests](https://github.com/LifeWorks/GROOVE/commit/ffa5a81584a86970961c2ae08ece16aa481368af) after release, before packing. B, 2,000 × 600, 8 ranks. | 377210, 377212 (44 tests), 377213 | 5.355 → 3.116 s | 41.8% / 55.9% |
| 2 | [Free-site index and retry radius](https://github.com/LifeWorks/GROOVE/commit/5c8fd640aa3d06085b7f6289eeda2b2aae48b87f) in distributed point reactions. D, 8,192 × 24, 8 ranks. | 377214, 377215 (27 tests), 377217 | 1.792 → 1.546 s | 13.7% / 38.6% |
| 3 | [Restrict eligible trial halos](https://github.com/LifeWorks/GROOVE/commit/36e76c89cb50abc936d7c9d55467c01705e7e03b) while preserving votes, complex pathways and migration. D, 8,192 × 480, 16 ranks. | 377220, 377221 (27 tests), 377222 | 3.063 → 2.689 s | 12.2% / 19.8% |

The first change cut submitted bytes by 79.8%. The second reduced root resolution time from 271 to 66 ms. The third cut remote payload by 63.5%. These were the only three solver projects, each with one implementation round. No RNG, precision, physics, output settings, fixture-specific dispatch or restart policy was changed. [Shared instrumentation](MPI_BACKEND_AUDIT.md) is opt-in. The production code is pinned at [8b817a1d](https://github.com/LifeWorks/GROOVE/commit/8b817a1d23339aba301298cb9468bb51ce942ab7). The [build record](reports/9agu/README.md) covers 377224, 377227 and 377229.

## Results against the previous release

The [0.3.1 release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.1) is the baseline. The [benchmark protocol](PERFORMANCE_BASELINE.md), [raw samples](reports/9agv/README.md) and [scaling report](PARALLEL_SCALING_REPORT.md) separate workloads, process costs and deployment choices.

| Problem and setting | v0.3.1 | v0.4.0 | Old time / new time |
|---|---:|---:|---:|
| A, 65,536 × 6,000, native 4 TCP, 8 ranks on two hosts | 38.294 s | 39.048 s | 0.98× |
| A, same layout, native 5 TCP | 38.978 s | 38.603 s | 1.01× |
| A, native 5 TCP, 4 ranks with 2 workers each | 46.899 s | 47.891 s | 0.98× |
| B, 2,000 × 4,000, native 4 TCP, 8 ranks on two hosts | 28.529 s | 9.060 s | 3.15× |
| B, same model and placement, native 5 TCP | 29.162 s | 9.491 s | 3.07× |
| D, 32,768 × 480, native 4 TCP, 8 ranks on two hosts | 31.779 s | 6.684 s | 4.75× |
| D, same layout, native 5 TCP | 31.852 s | 6.863 s | 4.64× |
| D, same layout, native 4 UCX | 31.085 s | 6.582 s | 4.72× |
| D, same layout, native 5 UCX | 31.261 s | 6.576 s | 4.75× |

The 20% large-model target was exceeded on D. Absolute MPI waiting fell on the matched two-host D runs. Its fraction of elapsed step time grew where local computation shrank faster than waiting. Changing the candidate from TCP to UCX on the same Open MPI 5 installation reduced that fraction from 15.88% to 9.12%. Ordered binding is still a poor fit for excess ranks. Serial B took 3.644 s, substantially less than any of its MPI configurations.

The [optimized C++ controls](reports/9agv/README.md#optimized-c-controls) cover only comparable one-core workloads. Rust used 3.73% less wall time for B than the archived original and 5.82% more for C than the optimized 1.4 peer. Neither comparison supports a universal language ranking. C retained the same Rust outputs as the earlier 1.4 test. Its timing changed by +0.11% relative to 0.3.1. No serial path was optimized for a particular benchmark.

## Correctness and follow-up boundaries

The [integrated verification](reports/9agw/README.md) covers 43 positive runs in 377239, all 17 statistical intervals and 8,192 original seed pairs in 377241 and 15 negative cases in 377243. The [testing guide](TESTING.md) maps these and the existing evidence to P0–P11. No reference result was replaced. The [adapter decision](MPI_BACKEND_DECISION.md) and [tuning guide](MPI_TUNING_GUIDE.md) keep the implementation, adapter and transport choices independent. See the [candidate inventory](reports/9agx/README.md) and [release notes](releases/v0.4.0.md) for deployment.

The [UCX probe](reports/9agr/README.md), [archived source preparation](reports/9ags/README.md), [abort harness](reports/9agw/README.md) and [example export](reports/9agx/README.md) retain failed jobs and the corrections for [#643](https://github.com/LifeWorks/GROOVE/issues/643), [#644](https://github.com/LifeWorks/GROOVE/issues/644), [#645](https://github.com/LifeWorks/GROOVE/issues/645) and [#646](https://github.com/LifeWorks/GROOVE/issues/646). The [n100/n097 startup issue](https://github.com/LifeWorks/GROOVE/issues/641) is site-specific and remains open. The [n097 hold in 377225](reports/9agu/377225.held.txt) produced no measurements. The completed alternative used the same code.

Global convergence and count exchanges, the ordered writer, serial stream traversal and rising surface-to-volume ratio remain scaling limits. Relaxing ordering or changing the reaction decision protocol would require a separate scientific assessment. No architecture rewrite, automatic default change, tag or release belongs to this candidate review.
