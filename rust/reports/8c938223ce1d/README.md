# Serial, Rayon and MPI verification

The final solver and adapters are from
`8c938223ce1d293f6b347636a798a68bd2993825`. All PBS job IDs below use
suffix `.bcm11`. Run the following from the repository root.

```bash
bash rust/reports/8c938223ce1d/verify.sh
bash rust/reports/8c938223ce1d/verify.sh --local
```

The first command checks the saved tables and digests. The second
also checks job logs, source trees and package manifests retained in
`target/pbs`. See [test procedures](../../TESTING.md#optional-rayon-runner)
for reproducing the workloads. See the [serial reference](../862475ae9e0a/README.md)
for the remaining high-rate numerical differences from C++.

## Build and restart controls

| Stage | PBS jobs | Evidence |
| --- | --- | --- |
| P1, 502460f | 313645, 313646 | Adapter with a private pool, clean-cache serial build |
| P2, 4a7425c | 313647–313652 | Parallel grid and independent motion, 491 release tests, MPI, 23 primary models, 60 C++ reference frames |
| P3 and P4, 4a7425c | 313653, 313654, 313661, 313663, 313673–313675 | Timing build and single-node sweeps through 16, 32 and 64 workers |
| P5, e5c1c20 | 313655–313659 | Shared owner-local motion, 491 release tests, MPI and Rayon comparisons, empty-cache serial build |
| P6, 8c93822 | 313660, 313662, 313664 | Hybrid restart, two-host comparison and timing at four CPUs |
| Packaging and serial checks | 313665–313671 | Release packages, clean offline source rebuild, 92 continuations and upgrades, growth, joined data |

The P1, P2 and P5 checksums in `rayon.tsv` are identical for 25 inputs
with 1, 2 and 4 workers. They cover the 23 primary models through step
10, a fixed-group case through 60 and the growth case through 200.
Each PBS job compared full output directories and changed worker counts
on restart. The 92 serial end states at step 200 matched the P0 digests.
All 92 corresponding step-97 snapshots from 313639 resumed successfully.
The original 600-frame growth table was reproduced, including all 79
weight differences. These checks do not establish full-model parity.

Job 313667 built a separate source archive with six vendored crates.
It rebuilt the serial, Rayon, MPI and hybrid executables from the unpacked
sources with a new empty Cargo home and networking disabled in Cargo.
The four smoke-test output directories matched. The serial and MPI binary
archives remain separate. All three checksums are in `archives.sha256`.

## Single-node timing

Job 313661 ran on an AMD EPYC 7532 node with 16 CPUs allocated. It used
65,536 independent particles in a 1,800 nm box, seed 123. For each
mode, a warm-up block precedes five timed blocks. Values are median wall
times. Each motion block includes eight updates and each search uses
a 40 nm radius. Initialization, output and hashing are excluded. See
[raw blocks](threads16/timings.tsv) and [derived metrics](threads16/results.tsv).

| Workers | Motion (ms) | Search (ms) | Search speedup vs serial |
| --- | ---: | ---: | ---: |
| Serial | 91.50 | 217.58 | 1.00× |
| 1 | 120.12 | 265.69 | 0.82× |
| 2 | 106.08 | 179.59 | 1.21× |
| 4 | 97.94 | 107.32 | 2.03× |
| 8 | 108.83 | 80.33 | 2.71× |
| 16 | 103.34 | 63.19 | 3.44× |

The motion workload includes scalar random draws and state changes. It
was slower with the pool at every tested width in this sweep. The grid
search benefited from additional workers. The same ordered pair IDs,
distance bits and final snapshot were obtained for every mode. Both
the 48-particle growth case and the large box also passed the worker
count changes on restart. The timings apply to the recorded machine and
workload.

Job 313663 repeated the sweep on an AMD EPYC 7F72 node with 32 CPUs
allocated. Its [timings](threads32/timings.tsv) and [metrics](threads32/results.tsv)
use the serial measurements from that same node. Median search time fell
from 208.73 ms to 47.76 ms at 32 workers (4.37×, 13.7% efficiency).
Eight motion updates took 124.51 ms at 32 workers and 87.42 ms in serial
(0.70×). All six worker counts passed the restart and binary distance
checks. Job 313675 rehashed the raw outputs.
Job 313654 ran on gpu014 in the kevlishvili queue with 64 CPUs allocated
(Intel Xeon 6740P, CPU affinity 0–63). All calculations used CPUs. Job
313674 verified all output hashes and the [derived metrics](threads64/results.tsv)
against the [raw timings](threads64/timings.tsv). The [restart checks](threads64/restarts.tsv)
passed through 64 workers. Use the serial row on this node as the baseline.

| Workers | Motion (ms) | Search (ms) | Search speedup | Search efficiency |
| --- | ---: | ---: | ---: | ---: |
| Serial | 57.48 | 227.76 | 1.00× | — |
| 1 | 59.26 | 309.15 | 0.74× | 73.7% |
| 2 | 83.10 | 238.32 | 0.96× | 47.8% |
| 4 | 70.34 | 139.58 | 1.63× | 40.8% |
| 8 | 61.17 | 84.96 | 2.68× | 33.5% |
| 16 | 62.28 | 52.40 | 4.35× | 27.2% |
| 32 | 61.26 | 36.91 | 6.17× | 19.3% |
| 64 | 67.24 | 34.32 | 6.64× | 10.4% |

Doubling the worker count from 32 to 64 reduced median search time by
about 7%. Motion remained slower than serial. The results support keeping
the serial default for this workload. Compare different worker counts
within one allocation because the three sweeps used different CPUs.

## Hybrid comparison

Job 313660 compared first and final segments in seven cases at 1×4,
2×2 and 4×1 ranks × workers, followed by a final reload into the original
MPI-only executable. Job 313662 launched one rank per host on n062 and
n078, each with two workers. All three resumed directories matched serial.
The binding diagnostics for these two hosts reported unbound or all
available processors. The test establishes placement on distinct hosts
and checks output equivalence. It does not establish core isolation.

Job 313664 ran a separate four-CPU single-node test with three repetitions
per layout, rotating the launch order. Median elapsed times were 1.59 s
(1×4), 1.61 s (2×2) and 1.54 s (4×1). These include MPI launch, 48 resident
updates and output. The nine outputs all matched serial. The small timing
differences here do not justify choosing a default topology.
