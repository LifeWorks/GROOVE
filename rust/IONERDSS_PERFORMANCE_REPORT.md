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
