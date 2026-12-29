# Studio 0.6.0 performance

[Raw measurements](reports/studio06/performance/raw.tsv) · [Medians and ranges](reports/studio06/performance/summary.tsv) · [Deployment comparison](DEPLOYMENT_COMPARISON.md) · [Input digests](reports/studio06/performance/builds.sha256)

## Findings

On gpu015 the integrated desktop opened 39% sooner. The smaller
movie and desktop environments installed faster. Data processing did
not accelerate. Count reading and the directory workload took about
0.5% and 0.4% longer. These observations do not establish a change in
solver throughput.

| Operation in milliseconds | 0.5.0 | 0.6.0 | Change in time |
|---|---:|---:|---:|
| Base import | 30.550 | 31.183 | +2.07% |
| Full import | 30.565 | 30.744 | +0.58% |
| First visible Qt application window | 1,965.880 | 1,199.703 | −38.97% |
| First visible Rust explorer window | unavailable | 45.392 | new limited viewer |
| Read 64 tables of 1,001 observations | 17.408 | 17.487 | +0.45% |
| Discover and summarize 1,944 results | 583.244 | 585.355 | +0.36% |
| Inspect 13 official notebooks and serialize a JSON report | unavailable | 89.698 | new static command |

The Rust explorer had a 45.294–47.450 ms range and the integrated Qt
desktop took 1,196.566–1,203.056 ms. The [X11 observer](studio/examples/map_time.rs)
started each process, waited for a visible GROOVE window over 400 pixels
wide, sent the normal close event and checked the exit. The measurement
ends at the first visible window. It excludes interactive work. The Rust
viewer only plots and exports saved copy numbers. Qt also provides
editing, simulation control and playback. Do not extrapolate the opening
time to a complete native replacement. See [the decision](STUDIO_GUI_DECISION.md).

## Reproduction and interpretation

[PBS 378582](reports/studio06/performance/) at
[89e8fca2](https://github.com/LifeWorks/GROOVE/commit/89e8fca27a55be9b149502a574e4ca10f84b62fe)
used one AMD EPYC 9655 host. Release builds used Rust 1.100.0 and
maturin 1.17.3. The control was the checked, released 0.5.0 wheel with
its own installer. The current release-mode wheel came from the same
0.6.0 product paths as the candidate. Runtime used CPython 3.12.8 on CPU
0 with single-threaded math libraries, a private virtual display and
software rendering. Caches, model data, display geometry and task
inputs were shared. Order alternated between versions. Each case has
one excluded warm-up and three timed trials. The six families are
installation, import, window, counts, directory and static migration.
Use the [driver](tools/studio_perf.py) and [PBS recipe](pbs/studio_perf.pbs).

Imports use new processes and time only the import. Static migration
includes interpreter start and JSON generation. [The original data](reports/io05/performance/)
passed 5,846 member digests. Count tables matched exactly across
repetitions and versions. The complete directory export matched
[the PBS 378419 reference](reports/io05/optimized/round2/end_to_end.csv).
All four static passes produced equal digests for the same 13 notebooks.
Three measurements do not justify extrapolating small differences to
other machines. Keep the original analysis benchmarks as the historical
reference. No additional optimization or second full round was warranted.

[378576 and 378581](reports/studio06/performance/) stopped before timing.
The second exposed [#683](https://github.com/LifeWorks/GROOVE/issues/683).
Only 378582 contributed measurements.
