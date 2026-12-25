# Third post-maintenance common revision

The [protocol](protocol.md) pins both code and driver to
`42c7d464e3bd40890cd892277f0cedc67c61342f`. All 322 [producers](queue.tsv)
finished. There were [306 zero and 16 expected nonzero exits](decisions.tsv),
with no interrupted launches. The overlapping focused tests include
776 serial, 667 functional, 50 spatial and 12 rigid tests.

[336314](reviews/336314.log.txt) compared all 453 [tables](comparison.tsv).
436 match without exclusions. The other 17 match after the registered
columns are removed. Keep the [11 earlier reference corrections and
39 additions](updates.tsv) distinct from the original 9ig comparison.
335892 through 335894 restored the three original #278 tables, including
contact and both population additions. [335873](reviews/335873.log.txt)
still reports all three differences on [9ir](../9ir/README.md).
[198 of 199 intervals](statistics.tsv) passed. The retained plane
failure belongs to [#208](https://github.com/LifeWorks/GROOVE/issues/208).

## Two nodes and four ranks

The times are medians. The strong speedup compares to one rank at
the same thread count. The weak column gives the weak scaling efficiency.

| Workload | Threads per rank | Strong ms | Speedup | Efficiency | Communication | Waiting | Weak |
|---|---:|---:|---:|---:|---:|---:|---:|
| [Rigid](rigid/summary.tsv) | 1 | 135.556 | 2.1083 | 0.5271 | 40.416% | 36.715% | 0.6950 |
| Rigid | 2 | 110.643 | 1.6528 | 0.4132 | 53.628% | 49.392% | 0.6145 |
| [Reactive](reactive/summary.tsv) | 1 | 708.177 | 2.5618 | 0.6405 | 19.160% | 18.483% | 0.5882 |
| Reactive | 2 | 597.283 | 2.5072 | 0.6268 | 23.110% | 22.227% | 0.5941 |

Waiting is part of communication. The four-rank rigid runs sent
the same mean bytes with both thread counts. For two threads, the
maximum strong time was 235.867 ms. Keep the [raw timings](rigid/timings.tsv)
and [partition study](balance/summary.tsv) for further comparison.

## Replay

[336315](reviews/336315.log.txt) reconstructed 1,090 files including
808 unique contents using [9ig](../9ig/raw.zip) and [delta.zip](delta.zip).
It rechecked all three profiles and reproduced every decision.
Inspect the [review receipts](reviews/receipts.tsv). Select an
available queue before repeating this job.

```sh
python3 -B rust/tools/round_review.py 9jc --check
python3 -B rust/tools/round_review.py 9jc --ledger
qsub -q "$QUEUE" -v REVISION=563d51330b76ac1a92c590f31a5f6fe96db7e770,STAGE=9jc,MODE=replay rust/pbs/regression_round.pbs
```
