# Analysis performance in GROOVE 0.5.0

[Archived inputs](reports/io05/performance/README.md) ·
[Harness](tools/io05_performance.py) · [Direct parser control](tools/io05_counts.rs) ·
[PBS driver](pbs/io05_performance.pbs)

## Fixed design

This comparison covers saved output analysis. It excludes the cost of
generating simulations and makes no claims about engine speed. The public
comparison is the installed ioNERDSS 2.2.5 API against the installed GROOVE
0.5.0 wheel using an optimized build. All trials share the same CPU, process,
dependencies and original bytes. Before the timing loop, copy the archived
inputs into a job-private directory on the node, verify every entry and pin
the process to one core. Native thread pools use one worker. These are warm
local file reads. Cold imports, deployment and network filesystem throughput
are outside the interval.

| Family | Work in one trial | Correctness outside the timer |
|---|---|---|
| Counts | Build 64 complete DataFrames from two 1,001-row tables, 32 passes | Field names, integer counts, times and dtypes |
| Discovery | Construct an Analyzer and discover all 1,944 saved segments | Exact IDs and paths |
| Series | Compute 32 sets of composition counts, largest size and mass-weighted size from loaded histograms | All timestamps, integer series and floating results |
| Transitions | Parse two 500 × 500 matrices and lifetimes, then compute distribution, free energy, growth and shrinkage on the final matrix | All matrix cells, records, counts and calculated columns |
| Exchange | Export five PDB frames to Simularium JSON | Decoded documents and all five saved frames |
| End to end | Discover 1,944 run directories, load every table, compute two size series per run and serialize the final summaries | All tables, compositions and the entire CSV |

Each path has one warm-up (trial 0) and three timed trials, using the median
of trials 1–3. Path order alternates. Figures for speedup divide reference
time by GROOVE time. Values below one represent a slower GROOVE path. All
workloads materialize outputs. The comparison uses strict integer and
identity checks and the established relative bound of 1e-14, zero absolute
tolerance and matching missing values for floating summaries.

The count task has two additional controls. Rust measures the parser inside
an optimized process with no launcher cost. PyO3 measures the same reader
returning Python lists, before constructing DataFrames. Their difference
estimates the cost of crossing the interface and constructing Python objects.
The controls do not return the same objects as the public API, so they
receive no public speedup score. Exchange uses the same third-party converter
on both paths. Its ratio describes adapter costs and run variability.

The schedule allows at most two rounds and four changes justified by the
measurements. Untimed reader acceptance is separate. A real mismatch must
be resolved before the affected comparison can count.

## Results

PBS [378413 and 378415](reports/io05/timing/) established the first round.
PBS [378417, 378418 and 378419](reports/io05/optimized/) tested and measured
[one change](https://github.com/LifeWorks/GROOVE/commit/6b8b158453ed7159610f32268cef536d7a4a59d0).
Both rounds used CPU 0 on gpu015, AMD EPYC 9655, Python 3.12.8,
NumPy 1.26.4, pandas 2.2.3 and rustc 1.100.0. Each public cell is a median
in milliseconds. The ratios compare paired software versions within a
round. See the full [first](reports/io05/timing/round1/summary.tsv) and
[second](reports/io05/optimized/round2/summary.tsv) ranges, and raw
[first](reports/io05/timing/round1/raw.tsv) and
[second](reports/io05/optimized/round2/raw.tsv) trials.

| Task | ioNERDSS 1 | GROOVE 1 | Ratio 1 | ioNERDSS 2 | GROOVE 2 | Ratio 2 |
|---|---:|---:|---:|---:|---:|---:|
| Counts | 23.022 | 35.022 | 0.657× | 23.157 | 17.133 | 1.352× |
| Discovery | 21.890 | 12.289 | 1.781× | 21.827 | 12.359 | 1.766× |
| Series | 5.347 | 4.601 | 1.162× | 5.364 | 4.652 | 1.153× |
| Transitions | 102.507 | 25.500 | 4.020× | 101.975 | 25.443 | 4.008× |
| Exchange | 502.187 | 504.251 | 0.996× | 499.994 | 501.780 | 0.996× |
| End to end | 1823.959 | 622.685 | 2.929× | 1739.787 | 628.318 | 2.769× |

## What changed

In round 1 the count reader took 5.855 ms in Rust and 7.173 ms including
conversion to Python lists. Building the public pandas tables took 35.022 ms
overall. The Python adapter was asking pandas to infer the type of every
element again. The Rust result already identifies homogeneous columns.
[The adapter](python/python/groove/analysis/io/parser.py) now constructs
typed NumPy columns and hands the arrays directly to pandas. It preserves
both integer and decimal time, exact unsigned values and duplicate names.
The public path took 51.1% less time, with non-overlapping measured ranges
of 34.874–35.732 ms before and 17.087–17.162 ms after the change. The Rust
control was unchanged at 5.855 ms. The second PyO3 control took 7.139 ms,
about 1.28 ms extra for 64 tables. That estimate includes materializing
different result objects. It cannot be interpreted as a per-call latency.

Full-directory times overlap across rounds. The typed column change
primarily helps longer tables. The first converter warm-up exposed a
filename-dependent title [#675](https://github.com/LifeWorks/GROOVE/issues/675).
It is recorded in the [interrupted run](reports/io05/timing/first-partial.tsv).
378415 resumed at conversion after a control with distinct names. Every
paired file generated with identical names matched. Round 1 includes an
individual 785 ms GROOVE conversion. The second round took 501.7–502.0 ms,
within the reference range of 499.1–502.1 ms. There is no demonstrated
conversion speedup. Three trials support descriptive comparisons on this
hardware and input set, with no population-wide inference.

The study ends here with six workloads, two rounds and one optimization.
It includes neither new simulation timings nor a claim about the speed of
the optional desktop, external solvers or viewer software.
