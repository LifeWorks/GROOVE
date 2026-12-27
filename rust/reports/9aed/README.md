# Spatial grouping for complementary sites

PBS [376433](376433.log.txt) compared [7e56da75](https://github.com/LifeWorks/GROOVE/commit/7e56da75187adeaf648ece58e48ec50709e9b05c) with [71e1c680](https://github.com/LifeWorks/GROOVE/commit/71e1c680d86ec6aae769f146a2ff263d432a8cf7) on the same core of [n100](376433.hardware.txt) (AMD EPYC 9654 96-Core Processor). The serial programs used release optimization level 3, the 1.4 profile, seed 20260810 and the [same inputs](../9adz/376277.input-hashes.tsv). Each pair of builds alternated across a warmup and three measured blocks. Times include launch and normal output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.46191 | 1.47691 | +1.03% | 1.45816–1.46472 | 1.47413–1.47811 |
| sphere | 0.90444 | 0.81808 | -9.55% | 0.90417–0.90801 | 0.81774–0.81962 |
| catalyst | 9.11611 | 8.60661 | -5.59% | 9.10967–9.14154 | 8.60585–8.61012 |

The search constructs reaction masks once per template site in each query. If every product has complementary masks on its two sides, the cell key also includes the reactant role. A site that has several partners keeps the shared cell chain. Unused sites need no probe. Each lookup still checks the masks, cell coordinates, distance, state and occupancy. Colliding buckets keep input order. The tests compare both paths with unfiltered enumeration, including reverse worker scheduling. See the preceding [motion comparison](../9aec/README.md).

All [42 output digests](376433.agreement.tsv) agree across the eight runs per input and with the [earlier manifest](../9adr/376254.agreement.tsv), including the native checkpoints. The targeted suite passed 136 tests. Its 6 ignored cases belong to the [extended suite](../9aea/README.md). Clippy passed. [Measurements](376433.cpu.tsv) and the [reconstructed summary](376433.summary.tsv) refer to this pair only.

## Recheck

Run from the repository root. For new PBS runs use the revision pair and variables in [queue.tsv](queue.tsv), select a [currently available queue](../../TESTING.md#queue-selection) and preserve the original job directories.

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aed | diff -u rust/reports/9aed/376433.summary.tsv -
(cd rust/reports/9aed && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
