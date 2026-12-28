# Parallel performance review for GROOVE 0.4.0

The candidate targets two measured costs in reaction–diffusion simulations. Ordered contact routing was dominated by already occupied slots and the resulting merge. Distributed reaction searches were repeatedly indexing particles and exchanging trial positions that could not participate in a conflict. [Profiling and the call paths](PERFORMANCE_AUDIT.md) explain why simply adding ranks did little for the ordered writer. The large independent model still requires global RNG stream advancement for deterministic reproduction.

**Performance scope closed.** [PBS 377325](reports/9agy/README.md) verified the [candidate 8031d65bfe19](https://github.com/LifeWorks/GROOVE/commit/8031d65bfe19c26cb4f5c0113f0c8ca4456de72b) using [evidence 06ccdacaa52f](https://github.com/LifeWorks/GROOVE/commit/06ccdacaa52f1a488a30b2c34c72473dc9ff2496). [Four original package digests](reports/9agx/SHA256SUMS) are available. All 38 PBS records are final and [four nonzero exits](reports/9agy/README.md#accounting-and-stop-point) are accounted for. The [subsequent maintainer decision](MPI_BACKEND_DECISION.md) changes the default to rsmpi with Open MPI 5. See the [current distributions](reports/9aha/README.md) for `groove` and the direct fallbacks. [PBS 377356](reports/9ahb/README.md) verified all four revised packages and compared the production paths to the measured candidate. The measured comparisons below retain their original adapter labels. The [0.4.0 release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.4.0) uses the [9d047caa4739 build](https://github.com/LifeWorks/GROOVE/commit/9d047caa4739c48b9f0135a1fbdb0d12a25dfd23).

## Result and scope

**The largest gains are in spatial reactions and ordered contact routing.** With 32,768 particles on two hosts, eight direct Open MPI 5 ranks and UCX, total time fell from 31.261 to 6.576 s. For the same problem on four hosts with 128 ranks, the candidate improved the old wall time by 27.9% but still lost to one host with 32 ranks. A faster solver makes communication a larger fraction of a step. Hardware, rank count and the choice of algorithm matter more here than the Rust interface.

The [pilot, PBS 377201](reports/9ags/README.md) set the four workloads. [377230, 377231, 377233, 377234 and 377257](reports/9agv/receipts.tsv) ran one common comparison of 85 layouts. The [340 launches](reports/9agv/README.md) include one warmup and three measured samples per layout. Tables use medians of complete runs. The [83 comparisons](reports/9agv/comparisons.tsv) preserve both directions of change. Each pair used the same assigned hardware, CPU masks, model, step count, seed and output policy. [Build and timing details](PERFORMANCE_BASELINE.md) distinguish the optimized C++ controls from the two Rust builds. The [candidate source](https://github.com/LifeWorks/GROOVE/commit/8031d65bfe19c26cb4f5c0113f0c8ca4456de72b) is separate from later evidence commits.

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

## Scaling and the six performance goals

[377257](reports/9agv/377257.runs.tsv) used n050, n051, n049 and n048, all EPYC 7662. The table compares fixed-work D runs with Open MPI 5 and UCX. Version ratios divide the old wall time by the candidate time on the **same layout**. Scaling ratios divide the candidate's one-rank spatial time by the candidate time on each layout. The one-rank run uses the spatial algorithm.

| Hosts / ranks | v0.3.1 s | Candidate s | Version ratio | Scaling ratio | Wall efficiency |
|---|---:|---:|---:|---:|---:|
| 1 / 1 | 280.992 | 43.448 | 6.47× | 1.00× | 100% |
| 1 / 32 | 9.683 | 2.715 | 3.57× | 16.00× | 50.01% |
| 2 / 64 | 8.259 | 4.026 | 2.05× | 10.79× | 16.86% |
| 4 / 128 | 8.255 | 5.951 | 1.39× | 7.30× | 5.70% |

![Measured strong speedup relative to each version's single MPI rank](reports/9agv/speedup.svg)
![Measured strong efficiency](reports/9agv/efficiency.svg)

| Goal | Finding |
|---|---|
| ≥20% faster on a large workload | **Met.** D was faster even at 128 ranks. A, the independent-motion control, stayed close to the release. |
| Lower communication or wait share | **Mixed.** In [377230](reports/9agv/377230.traffic.tsv), mean wait per rank fell from 1.679 to 0.435 s on 5 + UCX. Its share grew from 5.72% to 9.12% against the old release. For the candidate, switching 5 from TCP to UCX cut exchange share from 19.17% to 11.26%. |
| Better multi-host efficiency | **Missed.** The one-host run improved more. At 1,024 particles/rank, four-host [weak efficiency](reports/9agv/weak.svg) fell from 75.90% to 51.97% despite a 2.63× absolute speedup. Strong efficiency also fell. |
| Advantage for hybrid | **Missed.** At 32 cores [16 ranks × 2 workers](reports/9agv/workers.svg) led the hybrids. It took 22.13% longer on one host and 10.10% longer on two than direct 32×1. |
| Choose implementation and transport | **Met.** Direct Open MPI 4 remains the measured baseline. For D, 5 + UCX saved 4.17% wall and 8.10% solver time versus 5 + TCP, but 4 + UCX was within 0.1% in wall time. [Verified providers](reports/9agv/377230.transports.tsv) include the MPICH OFI/TCP control. |
| Avoid material unexplained losses | No large repeatable loss observed on the measured main layouts. [A](reports/9agv/377231.runs.tsv) retained losses of up to 2.44%. The separate [adapter assessment](RSMPI_EVALUATION_REPORT.md) retains the uncertain four-host rsmpi result. |

Use eight local ranks for near-linear scaling on D (95.35% wall efficiency), 16 for a compromise or 32 for the shortest elapsed time. If D must span nodes, the best tested native layouts used 32 total ranks on two hosts (3.751 s) or four (3.946 s). With 128 ranks exchange occupied 86.71% of step time, including 70.16% wait. More ranks increase the domain surface relative to local work and retain the count and convergence collectives. [Rank phases](reports/9agv/phases.tsv) and [all layouts](reports/9agv/medians.tsv) include throughput, CPU cost and imbalance. The [practical guide](MPI_TUNING_GUIDE.md) covers each model class.

## Correctness and follow-up boundaries

The [integrated verification](reports/9agw/README.md) covers 43 positive runs in 377239, all 17 statistical intervals and 8,192 original seed pairs in 377241 and 15 negative cases in 377243. The [testing guide](TESTING.md) maps these and the existing evidence to P0–P11. No reference result was replaced. The [adapter decision](MPI_BACKEND_DECISION.md) and [tuning guide](MPI_TUNING_GUIDE.md) keep the implementation, adapter and transport choices independent. See the [candidate inventory](reports/9agx/README.md) and [release notes](releases/v0.4.0.md) for deployment.

The [UCX probe](reports/9agr/README.md), [archived source preparation](reports/9ags/README.md), [abort harness](reports/9agw/README.md) and [example export](reports/9agx/README.md) retain failed jobs and the corrections for [#643](https://github.com/LifeWorks/GROOVE/issues/643), [#644](https://github.com/LifeWorks/GROOVE/issues/644), [#645](https://github.com/LifeWorks/GROOVE/issues/645) and [#646](https://github.com/LifeWorks/GROOVE/issues/646). The [n100/n097 startup issue](https://github.com/LifeWorks/GROOVE/issues/641) is site-specific and remains open. The [n097 hold in 377225](reports/9agu/377225.held.txt) produced no measurements. The completed alternative used the same code.

Global convergence and count exchanges, the ordered writer, serial stream traversal and rising surface-to-volume ratio remain scaling limits. Relaxing ordering or changing the reaction decision protocol would require a separate scientific assessment. The subsequent maintainer choice of MPI defaults is recorded separately. The [release notes](releases/v0.4.0.md) describe the supported configurations and limitations.
