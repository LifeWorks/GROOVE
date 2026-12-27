# Dense contact ordering in the serial traversal

PBS [376497](376497.log.txt) compared [868226d5](https://github.com/LifeWorks/GROOVE/commit/868226d55c55dfd3cbc480bfe3e2d7d854634329) with [8addf0e9](https://github.com/LifeWorks/GROOVE/commit/8addf0e9aeaa94e349788fa7dc4760c3cf229800) on CPU 0 of [n100](376497.hardware.txt) (AMD EPYC 9654 96-Core Processor). The test used the [same three workloads](../9ael/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 0.80510 | 0.81569 | +1.31% | 0.80409–0.80952 | 0.81438–0.81829 |
| sphere | 0.74593 | 0.72906 | -2.26% | 0.74528–0.74712 | 0.72881–0.73250 |
| catalyst | 6.42079 | 6.11585 | -4.75% | 6.41852–6.42187 | 6.11519–6.11800 |

The [ordering code](../../src/serial_order.rs) represents the two endpoints' cell, particle, neighbor and site ordering as a single integer when the grid and site counts allow it. The original tuple order remains available for sparse multi-site lists and for ranks that do not fit. A fixed lookup keeps the original 14 neighbor positions. The tests compare actual contact sequences, including duplicates, site order and gaps left by population changes.

The dense order reduced elapsed time on the catalyst and sphere cases. All three planar measurements were slower than their controls. The planar model uses a sparse single-site order, so we checked this case separately in [376500](../9aes/README.md). Do not combine percentages from different hosts.

235 targeted tests passed and Clippy passed. The 9 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376497.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376497.cpu.tsv) and [summary](376497.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aer | diff -u rust/reports/9aer/376497.summary.tsv -
(cd rust/reports/9aer && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
