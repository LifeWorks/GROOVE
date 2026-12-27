# CUDA candidate search decision for [#102](https://github.com/LifeWorks/GROOVE/issues/102)

**Keep the CPU runners as the default. Stop at G2.** A single GPU helped
the large reacting trajectory once initialized. Context creation and PTX
loading cost roughly the same as the saving in one 64-step run. For 2,000
particles the prototype took 2.71 times as long as serial even when warm.
The most promising future use is a long or repeated large point workload
that can reuse a CUDA context. No GPU runner is included in the distribution.

## End-to-end comparison

Times in the table are milliseconds. Each cell is the median of three
measurements after one warmup. The five modes rotated in order across
repetitions. The timer covers loading the input, creating the CPU pool
when used, initialization, all simulation steps, transfers, sorting,
output and writing the restart. The CUDA context was created once before
the comparisons. The last column adds the measured setup time to the warm
median to estimate a standalone run. It is an estimate, separate from
the measured wall times. Compilation and result validation are excluded.

| Particles | Steps | Serial | Rayon 4 | Rayon 16 | Rayon 32 | CUDA warm | Setup | CUDA + setup |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2,000 | 1,999 | 1,672.24 | 2,129.40 | 2,170.73 | 3,218.91 | 4,525.81 | 546.04 | 5,071.86 |
| 100,000 | 64 | 4,066.51 | 3,440.83 | 3,154.51 | 3,125.91 | 2,684.98 | 456.42 | 3,141.40 |

- PBS [375912](375912.log.txt) used the [acceptance input](../9ach/inputs.sha256)
  at [aad91d59](https://github.com/LifeWorks/GROOVE/commit/aad91d5957e2d839645bd71ef988e26256353450).
  There were 3,998 batches and 418,522 candidates per GPU trajectory.
  Upload and sort alone took about 1,500 and 1,465 ms. Every run matched
  the [12 previously verified files](../9ach/files.tsv) byte for byte.
  The [final counts](375912.counts.csv) include 119 bound pairs.
  See [all runs](375912.runs.tsv), [medians](375912.summary.tsv)
  and [checkpoint digests](375912.outputs.tsv).
- PBS [375913](375913.log.txt) used the 100,000-particle, 64-step case
  from [the earlier scaling study](../e2e89a33e784/scale.tsv) at
  [72752b2e](https://github.com/LifeWorks/GROOVE/commit/72752b2ee02b46e5b9a53fe4b23529fe40922f29).
  Only the exported [input](375913.inputs.sha256) changes in size and
  volume, using the [original rule](../../pbs/scaling_profile.pbs).
  The probe can now widen cells for this larger box while keeping the
  original cutoff. The GPU took 2,670–2,718 ms across the timed runs and
  Rayon 32 took 3,097–3,161 ms. The saving was 14.1% when warm. With setup,
  the 15.5 ms difference is smaller than the observed spread. This does
  not establish a single-run win. There were 128 batches and 294,925
  candidates per GPU trajectory. Each of the 20 runs matched the
  [11 serial output files](375913.files.tsv). The native restart matches
  all 18 historical runs of the same size and length. The [final counts](375913.counts.csv)
  include 213 bound pairs. See [all runs](375913.runs.tsv),
  [medians](375913.summary.tsv) and [checkpoint digests](375913.outputs.tsv).

Both sizes use the same reversible point model, seed 123, time step 0.1
microseconds, count interval 100 and trajectory interval 500. The original
restart and checkpoint intervals are 1,000,000 and 10,000,000. Final files
are written at the stopping step. Particle counts and duration both change
between these two cases, so these points do not locate a universal crossover.
The comparisons address one trajectory. Ensemble throughput, multiple GPUs,
distributed GPU execution and G3–G9 remain open proposals.

## Isolated contacts

The sites use independent uniform coordinates from SplitMix64 with seed 123.
At radius 5 nm, the side of the box is 10 times the cube root of the
site count divided by the specified mean occupancy of a 10 nm cube.
Each measurement includes candidate generation, transfers, sorting,
filtering, owner exclusions and final ordering. It excludes population
generation, creating the pool and CUDA setup. The ratio divides the
fastest measured CPU median by the GPU median. All six warm comparisons
favor CUDA from the smallest tested population. Smaller populations and
a specific crossover remain unmeasured.

| Occupancy | Sites | Candidates | Contacts | Best CPU | CPU ms | CUDA ms | Ratio |
|---:|---:|---:|---:|---|---:|---:|---:|
| 0.125 | 10,000 | 633 | 344 | Rayon 16 | 0.738 | 0.265 | 2.79 |
| 0.125 | 100,000 | 6,262 | 3,318 | Rayon 32 | 5.185 | 1.389 | 3.73 |
| 0.125 | 1,000,000 | 62,139 | 32,594 | Rayon 32 | 39.824 | 13.889 | 2.87 |
| 1 | 10,000 | 4,871 | 2,539 | Rayon 32 | 1.226 | 0.958 | 1.28 |
| 1 | 100,000 | 49,296 | 26,039 | Rayon 32 | 7.941 | 5.306 | 1.50 |
| 1 | 1,000,000 | 495,982 | 260,268 | Rayon 32 | 69.882 | 62.590 | 1.12 |

The [raw timers](375912.runs.tsv) also separate host preparation, upload,
histogram and sort, pair enumeration and download. These are synchronized
wall times for each stage, including launching the kernels and handling
their results. Host filtering, final ordering and the rest of the solver
are included in wall time. Stage medians need not sum to the wall median.

## Implementation and evidence

- G0 uses the [four CPU profiles](../9ach/README.md#stage-profiles-and-cuda-g0).
  The [375898 survey](375898.log.txt) on gpu014 saw one assigned RTX PRO
  6000 Blackwell Server Edition, compute capability 12.0, 188 SMs, driver
  620.70.10 and CUDA 12.9.86. The median of three warmed
  [FP64 arithmetic trials](../../pbs/cuda_survey.cu) was 1,479.783 GFLOP/s.
  This synthetic result measures arithmetic only. The archived survey log
  replaces the device identifier with the allocation count.
- G1 adds the opt-in [batch interface and CPU reference](../../src/spatial/batch.rs)
  to [local searches](../../src/spatial.rs). The [375906 run](375906.log.txt)
  passed all eight selected spatial tests and built the API documentation.
  CPU-only builds require no CUDA installation.
- G2 uses [counting sort and a prefix scan](../../cuda/src/search.cu)
  to index cell ranges. The [probe](../../cuda/src/main.rs) compares raw
  candidate membership with an independent CPU grid, checks for duplicates
  and compares final ordered contacts with the production CPU path. Controls
  cover equality at the cutoff, the next representable value above it,
  projection onto a plane, shared ownership, 1,128 coincident pairs, and
  the wider-cell rule. The ordinary Rust solver controls events, random
  draws, checkpoints and output.
- Both G2 jobs used 32 physical cores on one NUMA node of the same
  Xeon 6740P host, Rust 1.100.0 release builds and identical PTX compiled
  with `nvcc -O3 -arch=compute_80 --ptx --fmad=false`.
  [375912 hardware](375912.hardware.txt) · [source and inputs](375912.manifest.sha256)
  · [binary digests](375912.binaries.sha256).
  [375913 hardware](375913.hardware.txt) · [source and inputs](375913.manifest.sha256)
  · [binary digests](375913.binaries.sha256).

Use `python3 -B rust/reports/9acj/check.py` to reconcile [receipts](receipts.tsv),
[queue decisions](scheduling/decisions.tsv), [GPU availability](scheduling/devices.tsv),
all 160 measurements, both sets of counts and restart digests against the
two earlier studies. See the [probe guide](../../cuda/README.md) and
[revision register](queue.tsv) for reproduction.
