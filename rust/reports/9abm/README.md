# Serial acceptance speed at 7a1c86ea

[373255](373255.log.txt), [queue](queue.tsv), [accounting](receipts.tsv). On the same gpu015 AMD EPYC 9655, CPU 0 as the [first comparison](../9abi/README.md), GCC 11.5.0 -O3, rustc 1.100.0 --release opt-level 3, GSL 2.6. Identical [protocol](../9abi/protocol.md), three fixed models, warmup, three timed pairs, alternating order. The original C++ target is `8159fc90`. [Input and source manifest](manifest.sha256), [pristine files](pristine.sha256), [binaries](binaries.sha256), [logs, hardware, clocks and first measured sample](evidence.zip).

| Input | Advances | C++ wall s | Rust wall s | Wall ratio C++/Rust | C++ loop s | Rust loop s | Loop ratio C++/Rust |
|---|---:|---:|---:|---:|---:|---:|---:|
| Free switches, 108 | 9,999 | 0.414426 | 0.164381 | 2.521 | 0.357983 | 0.117851 | 3.038 |
| Point binding, 2,000 | 1,999 | 1.315552 | 1.665852 | 0.790 | 1.167364 | 1.621105 | 0.720 |
| Rigid trimer, 300 | 999 | 1.715949 | 3.117442 | 0.550 | 1.657378 | 3.076553 | 0.539 |

These are medians. The [observed ranges](summary.tsv) and [individual measurements](timings.tsv) include 24 completed launches counting warmups. Rust point and rigid wall times fell by 73.4% and 37.3% after [the search and ordering correction](../9abk/README.md). Residual costs over C++ are 26.6% and 81.7%, respectively. These ratios describe the three workloads only. The two remaining slowdowns should inform deployment decisions, especially long serial assembly runs. No speculative tuning is required for functional parity.

[Every species sample](output_rows.tsv) and [cross-engine summary](agreement.tsv) matched the first comparison byte for byte. Columns 1–5 and 8 onward of [timings](timings.tsv) match [the initial data](../9abi/timings.tsv), covering CPU, exit codes and per-launch initial, final and active RNG digests. The free and point cases have identical observed trajectories at all count samples, equal printed endpoints and equal generator states. Rigid counts match in two of eleven samples. The [first-difference control](../9abl/README.md) recovered all 1,000 count rows using the original neighbor restriction, explaining why the default path incurs a different workload. This difference remains disclosed under [#2](https://github.com/LifeWorks/GROOVE/issues/2).
