# Paired evaluations of the scaled error function

PBS [376435](376435.log.txt) compared [4bfbe4a1](https://github.com/LifeWorks/GROOVE/commit/4bfbe4a16ce41917f7a27c9843c65005c4dfffb0) with [54b035ba](https://github.com/LifeWorks/GROOVE/commit/54b035ba96cbf476f9eef73dcc92a97260de0aef) on the same core of [n100](376435.hardware.txt) (AMD EPYC 9654 96-Core Processor). The serial programs used release optimization level 3, the 1.4 profile, seed 20260810 and the [same inputs](../9adz/376277.input-hashes.tsv). Each pair of builds alternated across a warmup and three measured blocks. Times include launch and normal output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.09005 | 1.08575 | -0.39% | 1.08123–1.09072 | 1.08544–1.08834 |
| sphere | 0.81772 | 0.80855 | -1.12% | 0.81723–0.81841 | 0.80775–0.80871 |
| catalyst | 8.61513 | 8.21129 | -4.69% | 8.59865–8.62169 | 8.20665–8.22233 |

The bulk association and density ratio both need two independent scaled error functions. Their Laplace fractions run side by side after the deeper argument catches up. Each argument uses its scalar depth, operations and series switch. No quadrature thresholds, density tolerances or sampling rules changed. The [unit test](../../src/pair.rs) checks both outputs bitwise against scalar evaluation. The [kernel tests](../../tests/pair.rs) cover 224 reference rows, independent quadrature and near-contact survival. Fiber, surface and rate restart tests also passed. The catalyst is the primary beneficiary.

All [42 output digests](376435.agreement.tsv) agree across the eight runs per input and with the [earlier manifest](../9adr/376254.agreement.tsv), including the native checkpoints. The targeted suite passed 208 tests. Its 6 ignored cases belong to the [extended suite](../9aea/README.md). Clippy passed. [Measurements](376435.cpu.tsv) and the [reconstructed summary](376435.summary.tsv) refer to this pair only.

## Recheck

Run from the repository root. For new PBS runs use the revision pair and variables in [queue.tsv](queue.tsv), select a [currently available queue](../../TESTING.md#queue-selection) and preserve the original job directories.

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aef | diff -u rust/reports/9aef/376435.summary.tsv -
(cd rust/reports/9aef && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
