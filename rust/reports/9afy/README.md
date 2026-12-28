# One state check in the serial candidate path

PBS [377045](377045.log.txt) compared [1eb27f9b](https://github.com/LifeWorks/GROOVE/commit/1eb27f9bfaa36120501a207ee17add99ebc75ae0) with [2d0def16](https://github.com/LifeWorks/GROOVE/commit/2d0def1663029a685d517b34128f9b92e81082f1) on CPU 0 of [n049](377045.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9afj/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.07264 | 1.07174 | -0.08% | 1.07032–1.07273 | 1.06983–1.07233 |
| sphere | 0.73562 | 0.73042 | -0.71% | 0.73514–0.73800 | 0.72571–0.73112 |
| catalyst | 4.65379 | 4.55776 | -2.06% | 4.63889–4.65411 | 4.55080–4.57200 |

The [serial search](../../src/spatial.rs) can leave the state check on free sites to the [ordered visit pass](../../src/assembly.rs). That pass filters inactive pairs before a visit or draw. Searches involving bound-site exclusions, distributed regions or overlap checks retain their filter. The probability scan also identifies the canonical first particle from the current row before resolving its partner. A direct test compares the entire next checkpoint with eager state filtering when the spatial hits are inactive.

**Retain the change and freeze [2d0def16](https://github.com/LifeWorks/GROOVE/commit/2d0def1663029a685d517b34128f9b92e81082f1).** The catalyst time fell by 2.06% and both other medians decreased. The 5.039 s catalyst baseline warmup is recorded and excluded under the same rule as all other warmups. The final control jobs and four-program measurement use this solver.

276 targeted tests passed and Clippy passed. The 12 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](377045.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](377045.cpu.tsv) and [summary](377045.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9afy | diff -u rust/reports/9afy/377045.summary.tsv -
(cd rust/reports/9afy && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
