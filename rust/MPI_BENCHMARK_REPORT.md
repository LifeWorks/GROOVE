# Open MPI 4 and 5 comparison

## 0.4.0 joint evaluation

Keep the [377122 short comparison](reports/9ago/README.md) as evidence for startup-sensitive jobs. For long runs use the [joint timing and scaling report](PARALLEL_SCALING_REPORT.md) and [recorded samples](reports/9agv/README.md). The latter distinguish native and portable Rust calls within the same MPI, compare MPI versions over the same provider and then compare providers within one installation. For example, 377230 measured 6.582 s and 6.576 s with native 4 and 5 over their respective UCX stacks. The ranges overlap. Moving from TCP to UCX with native 5 reduced solver time by 8.10% on that distributed model. See the [qualified network paths](reports/9agv/377230.transports.tsv) and [layout advice](MPI_TUNING_GUIDE.md).

[377231](reports/9agv/377231.runs.tsv) measured 6,000 steps of independent motion. At eight pure ranks, native Open MPI 5 took 38.603 s versus 39.048 s on 4. At four ranks with two workers it took 47.891 s versus 47.824 s. [377257](reports/9agv/377257.runs.tsv) used 5 + UCX for the common 1–128 core series. The distributed 32-rank single-node optimum does not compare MPI majors. These results alone favored retaining the 4.1.8 baseline. The [0.4.0 maintainer decision](MPI_BACKEND_DECISION.md) selects rsmpi with 5.0.8 and retains 4.1.8 as an option.

## 0.3.1 short comparison

**For 0.3.1 the Kodiak default was Open MPI 4.1.8, with 5.0.8 optional.** All 18 matched end-to-end medians favored 4.1.8. Open MPI 5.0.8 took 6.47% to 48.85% longer for the same work. Relative throughput was 6.08% to 32.82% lower. This recommendation is specific to these two workloads, launch settings and machines. The run provides no estimate for an entire production-length trajectory.

[Job 377122](reports/9ago/377122.log.txt) completed on n048 and n049 with AMD EPYC 7662 CPUs. [All 216 application launches](reports/9ago/377122.runs.tsv) matched the serial files for their model, including the 54 warmups. [The compatibility checks](MPI_COMPATIBILITY.md) cover restarts and distributed physics separately.

## Protocol fixed before measurement

Use one two-node allocation. Single-host runs use only the lead node. Match CPU placement across MPI implementations, check the physical hostname and mask of every rank and keep the same application, model, seed 123, output cadence and step count throughout each comparison. Use release builds, OB1 with the local shared transport and TCP on the same interface between nodes. MPICH uses rsmpi and the OFI TCP provider as a supplemental reference.

* The 2,000-particle reversible model uses [the original 3D input](../sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_3D/parms3d.inp) through step 64 with local contact work, as in [the adapter evaluation](reports/9aci/README.md).
* The motion model uses the 65,536-particle, 1,800 nm [resident benchmark](pbs/resident_scale.pbs) through step 48 with the original unimolecular rates.
* Use serial, Rayon on 1, 2, 4 and 8 CPUs, direct Open MPI 4 and 5 on 1, 2, 4 and 8 ranks and 4 ranks with two Rayon workers per rank. Two-host layouts start at 2 ranks. Include MPICH at 4 and 8 ranks. The serial and Rayon controls use the lead node. The single-host and two-host MPI runs use identical total core counts at a given layout.
* One warmup and three measured rounds per configuration. Rotate execution order. Retain individual elapsed times, launch time through initialization, rank-wise collective profiles and file digests. Include I/O and launcher shutdown in elapsed time. Report medians, serial speedup, efficiency per allocated application CPU and two-host scaling at fixed total CPUs. Check all deterministic results against serial.
* Treat overlapping timing ranges cautiously. Examine startup, repeated differences and absolute time alongside ratios. Keep both versions available. A default change requires correct outputs, stable launches and a practical benefit across supported use cases. No tuning sweep or repeated best-of selection.

## How to read the measurements

Times are in milliseconds. Each row uses three measured launches after its own warmup. Time change is 100 × (T5 / T4 − 1). The [paired table](reports/9ago/matched.tsv) also lists throughput change, 100 × (T4 / T5 − 1). Four pairs had overlapping observed ranges. None of their medians reverses the overall direction. Three repetitions give descriptive comparisons only. All samples are retained, including slower cross-host launches.

* A parent process uses a monotonic clock from immediately before launching the command through its exit. This includes process startup, binding, the MPI runtime, solver, scheduled output, finalization and teardown. The serial and Rayon commands use the same rank wrapper and CPU policy without an MPI launcher. The [PBS receipt](reports/9ago/receipts.tsv) reports zero accounted elapsed time even though its start and end timestamps differ. No PBS accounting value is used as a performance sample.
* Startup is the time from the parent launching the command to rank zero completing MPI initialization and rank setup. Parent and rank zero use the same host clock. Initialization alone uses a monotonic timer per rank. The solve interval wraps the application callback, including output. For these last two quantities use the maximum over ranks on each launch. No cross-node clock subtraction or extra synchronization is involved.
* Collective time is the largest per-rank sum of the five [collective counters](reports/9ago/377122.calls.tsv). It includes waiting and exchange work inside the instrumented operations. It is part of solve time and does not measure raw link latency. Medians of stages are computed independently and need not add to the median of the total.
* [All 54 layouts](reports/9ago/medians.tsv) include observed ranges, initialization, solve and collective medians. Serial speedup is Tserial / Tlayout. Efficiency divides that ratio by ranks × workers. Scaling uses the one-core run of the same engine, including one direct MPI rank for the hybrid configurations. MPICH has no single-rank reference here. The fixed-core two-host ratio is Tone-host / Ttwo-host. Zero in a local runner's MPI counters means that stage is inapplicable.

## Matched Open MPI medians

### Reversible contacts

| Hosts | Ranks × workers | 4 total | 5 total | Time change | 4 startup | 5 startup | 4 collectives | 5 collectives | Ranges overlap |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 1 | 1 × 1 | 506.1 | 705.5 | +39.41% | 330.0 | 532.6 | 0.16 | 0.17 | No |
| 1 | 2 × 1 | 498.9 | 742.6 | +48.85% | 332.1 | 568.2 | 101.14 | 105.75 | No |
| 1 | 4 × 1 | 530.8 | 736.6 | +38.78% | 364.6 | 575.3 | 103.27 | 103.00 | No |
| 1 | 8 × 1 | 570.0 | 751.7 | +31.88% | 405.5 | 582.7 | 107.84 | 108.34 | No |
| 1 | 4 × 2 | 544.4 | 703.5 | +29.23% | 378.8 | 536.2 | 105.38 | 105.84 | No |
| 2 | 2 × 1 | 1140.0 | 1292.1 | +13.34% | 904.1 | 1058.0 | 167.70 | 167.55 | No |
| 2 | 4 × 1 | 1130.6 | 1304.5 | +15.38% | 897.5 | 1065.8 | 172.36 | 173.79 | No |
| 2 | 8 × 1 | 1224.4 | 1329.0 | +8.55% | 989.2 | 1086.5 | 177.59 | 184.36 | Yes |
| 2 | 4 × 2 | 1138.1 | 1299.1 | +14.15% | 902.4 | 1064.8 | 173.04 | 172.66 | Yes |

### Resident motion

| Hosts | Ranks × workers | 4 total | 5 total | Time change | 4 startup | 5 startup | 4 collectives | 5 collectives | Ranges overlap |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 1 | 1 × 1 | 1570.0 | 1744.7 | +11.13% | 325.5 | 532.3 | 0.50 | 0.48 | No |
| 1 | 2 × 1 | 1482.3 | 1708.0 | +15.23% | 335.2 | 572.3 | 548.07 | 547.22 | No |
| 1 | 4 × 1 | 1311.5 | 1545.1 | +17.81% | 347.7 | 574.9 | 559.94 | 557.30 | No |
| 1 | 8 × 1 | 1273.9 | 1463.3 | +14.87% | 410.8 | 583.2 | 560.01 | 560.06 | No |
| 1 | 4 × 2 | 1328.7 | 1508.0 | +13.49% | 379.6 | 577.1 | 556.46 | 541.30 | No |
| 2 | 2 × 1 | 2073.5 | 2240.5 | +8.05% | 879.4 | 1046.2 | 618.25 | 623.56 | No |
| 2 | 4 × 1 | 1917.6 | 2094.2 | +9.20% | 887.2 | 1061.8 | 633.17 | 636.46 | Yes |
| 2 | 8 × 1 | 1886.8 | 2046.7 | +8.48% | 911.8 | 1088.6 | 654.39 | 655.51 | No |
| 2 | 4 × 2 | 1931.2 | 2056.1 | +6.47% | 915.9 | 1046.9 | 625.91 | 622.51 | Yes |

## Serial, Rayon and portable controls

| Workload | Serial | Rayon 1 | Rayon 2 | Rayon 4 | Rayon 8 | MPICH 1 host × 4 | 1 host × 8 | 2 hosts × 2 | 2 hosts × 4 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Reversible contacts | 84.7 | 86.4 | 81.5 | 78.2 | 92.7 | 827.1 | 889.6 | 1491.6 | 1582.8 |
| Resident motion | 1099.3 | 1079.0 | 1057.3 | 1048.8 | 1072.4 | 1666.1 | 1619.8 | 2284.6 | 2427.7 |

MPICH 4.1.1 uses the optional rsmpi adapter. The column headings count ranks per host. Hydra used fork locally and SSH to the allocated hosts for two-node runs, with the OFI TCP provider. These measurements include different launcher and adapter costs.

## Implications

* **Startup dominates the version difference.** Open MPI 5 needed 97.3–237.2 ms more startup time across the matched medians. The median of those 18 differences was 175.7 ms. Inside the application, the change in the maximum solver interval was −0.4 to +6.7 ms for contacts and −29.1 to +11.5 ms for motion. Some solver intervals were shorter on 5.0.8, especially motion at one rank and four ranks with two workers. None offset the additional launch cost. The timers cannot attribute the entire difference to a single runtime component.
* **Resident motion benefited from additional local ranks within each MPI build.** Going from one to eight ranks yielded 1.232× on 4.1.8 and 1.192× on 5.0.8, or 15.4% and 14.9% one-rank scaling efficiency. Against serial the eight-rank speedups were 0.863× and 0.751×. The corresponding one-to-eight contact ratios were 0.888× and 0.939×. The 4 × 2 hybrid layout did not consistently improve on eight direct ranks.
* **Two hosts cost more at the same total CPU count.** The two-host speed ratios were 0.438–0.575 for contacts and 0.675–0.762 for motion, including both hybrid configurations. No tested MPI launch beat serial on these short runs. Rayon with four workers had the lowest median for both, 1.082× and 1.048× serial throughput. These small differences do not justify changing other defaults.
* This was a deployment decision for the native and hybrid Open MPI runners. It does not rank UCX, fabric-specific tuning, distributed reaction scaling or other cluster installations. The tested 5.0.8 path remains useful where that is the installed module. Keep 4.1.8 for comparable short jobs on Kodiak.
