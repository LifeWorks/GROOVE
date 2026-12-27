# Decision on the reaction-rate cache

**Exclude the additional cache from the development candidate.** The [preceding solver](../9aei/README.md) retains the six earlier optimizations. PBS [376459](376459.log.txt) compared `186746de` and `dd007304` on the same [EPYC core](376459.hardware.txt). The experiment stored the reaction index and rate at discovery and reused a bulk kernel for identical parameters within one step.

| Case | Before, median s | With cache, median s | Change |
|---|---:|---:|---:|
| Planar | 1.09288 | 1.11471 | +2.00% |
| Sphere | 1.03582 | 1.03549 | −0.03% |
| Catalyst | 10.46777 | 10.31883 | −1.42% |

The catalyst's improvement is repeatable within this run. All three planar blocks slowed, with disjoint ranges. The planar solver uses a different path and this test cannot identify the cause of its timing change. We prefer the simpler common implementation with the stronger planar measurement. This choice restores exactly the solver files at `186746de`. The expanded assembly test filter stays in place.

All 231 targeted tests passed with nine separately scheduled extended checks and Clippy passed. The [42 distinct outputs](376459.agreement.tsv) matched across all runs. Recompute the [summary](376459.summary.tsv) from the [raw elapsed and CPU times](376459.cpu.tsv) with `python3 -B rust/tools/check_cpu_changes.py rust/reports/9aej`. The same three inputs, seed and alternating order were used throughout.

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
