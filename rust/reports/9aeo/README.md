# Interleave the density and association calculations for a continuing encounter

PBS [376481](376481.log.txt) compared [5ec1dfba](https://github.com/LifeWorks/GROOVE/commit/5ec1dfbaa2c006aa730bceab54470299bacdd7a9) with [8623c827](https://github.com/LifeWorks/GROOVE/commit/8623c82704d8329943b684e523e2b04bc3affdd7) on CPU 0 of [n100](376481.hardware.txt) (AMD EPYC 9654 96-Core Processor). The test used the [same three workloads](../9ael/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 0.80881 | 0.81192 | +0.38% | 0.80875–0.81418 | 0.81032–0.81838 |
| sphere | 0.74147 | 0.74645 | +0.67% | 0.74016–0.74197 | 0.74443–0.75069 |
| catalyst | 7.33516 | 6.79153 | -7.41% | 7.32716–7.34073 | 6.79145–6.80092 |

**Retain this change for catalyst contacts.** The single-core catalyst improvement was 7.41%. Planar time increased 0.38% with overlapping ranges. Sphere time increased 0.67% with disjoint ranges. These costs are recorded for the final comparison against the start of this series.

A continuing contact needs the prior survival and four scaled error-function values. The [bulk kernel](../../src/pair.rs) pairs the two nearby arguments and then advances the shared part of all four continued fractions together. Every argument retains its original depth, order of operations and power-series crossover. The old encounter still determines survival and the new kernel still determines the density. [Selection](../../src/assembly.rs) uses this path only for continuing changes of state on contact. The new test checks the bits of the resulting weight, probability and next gap value against separate density and association calls, with both locally computed and imported history.

233 targeted tests passed and Clippy passed. The 9 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376481.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376481.cpu.tsv) and [summary](376481.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aeo | diff -u rust/reports/9aeo/376481.summary.tsv -
(cd rust/reports/9aeo && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
