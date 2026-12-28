# Scaling and network measurements for 0.4.0

[Fixed protocol](PERFORMANCE_BASELINE.md) · [raw evidence and job receipts](reports/9agv/README.md) · [solver builds](reports/9agu/README.md) · [adapter evaluation](RSMPI_EVALUATION_REPORT.md) · [practical configuration](MPI_TUNING_GUIDE.md)

All primary layouts run once for warmup and three times for measurement. Times below are medians of seconds, with the slowest rank supplying each MPI solver sample. The same job, hardware, per-rank CPU lists, build mode, input, starting state, output cadence and seed apply to each head-to-head comparison. The C++ and local Rust controls use one CPU unless noted. Full wall time includes process launch, initialization, output and exit. No timing discounts the cost of regular output or checkpoint writes.

## Long independent motion and state changes

[A, 377231](reports/9agv/377231.runs.tsv) simulated 65,536 particles for 6,000 steps. The serial and Rayon controls used n048. MPI assigned half the ranks to each of [n048 and n049](reports/9agv/377231.topology.tsv) using eight physical cores in total, OB1 with TCP and the same deterministic resident mode. The entire Rust output tree including the native checkpoint was identical for all 64 launches.

| Solver, ranks × workers | 0.3.1 wall | Candidate wall (min–max) | Candidate solver | Core-hours | Wall change |
|---|---:|---:|---:|---:|---:|
| Serial | 70.329 | 69.920 (69.897–69.945) | 69.902 | 0.0194 | −0.58% |
| Rayon 1×8 | 66.619 | 65.919 (65.872–66.117) | 65.904 | 0.1465 | −1.05% |
| Native 4 8×1 | 38.294 | 39.048 (38.810–39.597) | 38.053 | 0.0868 | +1.97% |
| Native 4 4×2 | 46.685 | 47.824 (47.121–48.189) | 46.867 | 0.1063 | +2.44% |
| rsmpi 4 8×1 | — | 38.688 (38.534–38.802) | 37.537 | 0.0860 | — |
| rsmpi 4 4×2 | — | 47.571 (47.228–47.691) | 46.513 | 0.1057 | — |
| Native 5 8×1 | 38.978 | 38.603 (38.556–38.803) | 37.387 | 0.0858 | −0.96% |
| Native 5 4×2 | 46.899 | 47.891 (47.723–48.468) | 46.728 | 0.1064 | +2.11% |
| rsmpi 5 8×1 | — | 38.789 (38.781–38.869) | 37.640 | 0.0862 | — |
| rsmpi 5 4×2 | — | 47.867 (47.858–47.906) | 46.768 | 0.1064 | — |

The fastest measured layout delivered 10.19 million particle updates/s, 1.81× serial speed at 22.64% efficiency against that serial baseline. Serial consumed the fewest core-hours. Rayon took 5.72% less wall time than serial. Native 5 took 1.14% less time than native 4 at eight ranks, but 0.14% more at four ranks with two workers each. On rsmpi those two changes were +0.26% and +0.62%. One small gain in a long job does not generalize to a new MPI default.

Both hybrids regressed slightly against the release. Their [resident motion](reports/9agv/377231.resident.tsv) phase increased by about 1.1 s per rank. Native 4 with eight ranks also spent about 1.0 s more on motion. The three contact changes do not apply to A. The candidate records additional phases and byte counts during these measurements, so the data cannot isolate their contribution. We retain the observed losses. The same work at four ranks with two workers each took 22.48–24.06% longer than pure MPI across all four candidate stacks. On native 5, mean motion rose from 26.44 to 32.28 s and migration from 6.95 to 10.42 s, despite a drop from 67,196 to 36,803 logical bytes per step. Coordination and replicated stream advancement still matter.

## Dense and complex controls

| Workload | Implementation | 0.3.1 wall | Candidate wall | Candidate solver | Wall change |
|---|---|---:|---:|---:|---:|
| B | Serial | 3.701 | 3.644 | 3.631 | −1.52% |
| B | Rayon, 8 workers | 4.087 | 4.053 | 4.036 | −0.84% |
| B | Native 4, TCP | 28.529 | 9.060 | 8.050 | −68.24% |
| B | Native 5, TCP | 29.162 | 9.491 | 8.309 | −67.45% |
| B | rsmpi 4, TCP | — | 9.341 | 8.306 | — |
| B | rsmpi 5, TCP | — | 9.657 | 8.358 | — |
| C | Serial, 1.4 profile | 3.493 | 3.497 | 3.482 | +0.11% |

[B, 377233](reports/9agv/377233.runs.tsv) ran 2,000 particles for 4,000 steps on n046 and n045, EPYC 7662. MPI used eight ranks, four per host. The optimized original C++ reference ran on the same lead core in 3.786 s. The candidate took 3.73% less time, or 1.039× throughput. Even after the contact optimization, the fastest MPI layout took 2.49 times the serial time. Eight Rayon workers took 11.21% longer than one serial core.

The [rank clocks](reports/9agv/377233.ranks.tsv) and [inclusive phase counters](reports/9agv/377233.detail.tsv) explain this result. On native 4, the writer's gather time fell from 10.507 to 1.828 s, and mean per-rank collective time from 24.189 to 7.224 s. Rank zero still spends 3.791 s on binding and 2.038 s generating candidates. Peers wait for the ordered writer. Collective time including the wait amounts to 89.82% of summed solver time. This is not a bandwidth measurement. Unchanged call counts of 7.97 per rank per step also show why reducing payload alone cannot remove that cost.

[C, 377234](reports/9agv/377234.runs.tsv) ran the 300-particle catalyst for 12,000 steps on one n098 EPYC 9654 core. The optimized 1.4 C++ control took 3.305 s. Rust took 5.82% longer, or 0.945× C++ throughput. The two Rust time ranges overlap. Both the small release difference and the C++ advantage are reported. [The file checks](reports/9agv/README.md#optimized-c-controls) distinguish the fixed Rust trajectory from the independent C++ trajectory. Comparing absolute times across B and C would mix processors and workloads.

## Separating the MPI stack, transport and adapter

[D, 377230](reports/9agv/377230.runs.tsv) ran 32,768 particles for 480 steps across two EPYC 7662 hosts with eight ranks and identical masks throughout. [n050 and n051](reports/9agv/377230.topology.tsv) each used cores 0–7 on socket 0. TCP used eth0. Both [UCX probes](reports/9agv/377230.transports.tsv) identified `rc_mlx5/mlx5_0:1`. The MPICH 4.1.1 CH4/OFI comparison used the TCP provider. Solver times include a full output cadence and exchange profiling.

| Candidate | Wall, range | Solver | Launcher | Init | Finalize | Mean collective | Exchange / step time | Wait / step time | Steps/s |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Native 4 TCP | 6.684 (6.667–6.696) | 5.716 | 0.692 | 0.227 | 0.047 | 1.152 | 19.71% | 16.43% | 71.81 |
| rsmpi 4 TCP | 6.721 (6.702–6.875) | 5.719 | 0.720 | 0.223 | 0.047 | 1.145 | 19.84% | 16.57% | 71.41 |
| Native 5 TCP | 6.863 (6.845–6.908) | 5.686 | 1.007 | 0.096 | 0.049 | 1.117 | 19.17% | 15.88% | 69.94 |
| rsmpi 5 TCP | 6.815 (6.786–6.845) | 5.679 | 1.013 | 0.086 | 0.044 | 1.137 | 19.69% | 16.40% | 70.43 |
| Native 4 UCX | 6.582 (6.470–6.933) | 5.424 | 0.694 | 0.396 | 0.092 | 0.784 | 13.50% | 11.47% | 72.92 |
| rsmpi 4 UCX | 6.405 (6.400–6.835) | 5.190 | 0.703 | 0.407 | 0.091 | 0.659 | 11.02% | 8.99% | 74.94 |
| Native 5 UCX | 6.576 (6.561–6.602) | 5.225 | 1.006 | 0.237 | 0.093 | 0.698 | 11.26% | 9.12% | 72.99 |
| rsmpi 5 UCX | 6.598 (6.585–7.083) | 5.242 | 1.018 | 0.231 | 0.093 | 0.722 | 11.59% | 9.33% | 72.75 |
| rsmpi MPICH OFI | 7.273 (7.037–7.275) | 5.770 | 0.227 | 1.263 | 0.003 | 1.215 | 20.26% | 17.65% | 65.99 |

* **Implementation.** Native 5 had 2.67% higher wall time and 0.53% lower solver time than native 4 on TCP. Over UCX the differences were −0.09% and −3.67%, with overlapping ranges. The linked UCX versions also differ. This compares two installed stacks. A 6 ms wall difference gives no basis for changing the default.
* **Transport.** For native 4, UCX reduced wall time by 1.52% and solver time by 5.11% relative to TCP. The respective ranges overlap. For native 5, the reductions were 4.17% and 8.10% with disjoint ranges. The corresponding rsmpi wall / solver reductions were 4.71% / 9.24% on 4 and 3.18% / 7.69% on 5. The [probe logs](reports/9agr/README.md) document the separate UCX 1.18 incompatibility.
* **Adapter.** On the same installation rsmpi changed D wall time by +0.56%, −0.69%, −2.69% and +0.33% for 4/TCP, 5/TCP, 4/UCX and 5/UCX respectively. MPICH has no matched direct backend here. Its initialization dominates its startup cost and its timing cannot isolate the Rust adapter.
* **Release effect.** Native 5 + UCX moved from 31.261 to 6.576 s (4.75×) with solver time falling from 29.791 to 5.225 s. Mean [wait per rank](reports/9agv/377230.traffic.tsv) fell from 1.679 to 0.435 s, but its share rose from 5.72% to 9.12% as compute time fell faster. Remote payload fell from 624,873 to 212,858 bytes per step with 22.00 collective calls per rank per step on both. Packing and unpacking took 5.27 and 2.22 ms per candidate rank over the whole run. The peak integrated population was 1.023× the mean. Effective throughput rose from 0.503 to 2.392 million particle updates/s and application cost fell from 0.06947 to 0.01461 core-hours.
* **Remaining cost.** In the [native 5 UCX counters](reports/9agv/377230.detail.tsv), proposals, conflict resolution and halos account for 38.9%, 19.6% and 25.9% of aggregate solver time respectively. They include nested operations. The neighbor search alone was 14.9%. The output and checkpoint measurements were 4.6% and 1.5%. No output changes were selected.

The screen selected native 5 + UCX for the one shared scaling allocation. The 4 + UCX result was very close, and the rsmpi 4 + UCX wall median was the lowest in this screen. The 0.4.0 comparison uses a single fixed network path for scaling to avoid multiplying models, implementations and host layouts.
