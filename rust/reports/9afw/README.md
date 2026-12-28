# Prepare visible assembly sites and roles together

PBS [377038](377038.log.txt) compared [449bc03e](https://github.com/LifeWorks/GROOVE/commit/449bc03e6c658e02e0a4e0f25b9228cead72d376) with [161b2c7a](https://github.com/LifeWorks/GROOVE/commit/161b2c7a46fb8871a8704ef049291b9b9e22dc19) on CPU 0 of [n049](377038.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9afj/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.06252 | 1.06365 | +0.11% | 1.05733–1.06452 | 1.06322–1.07227 |
| sphere | 0.78043 | 0.73462 | -5.87% | 0.77952–0.78049 | 0.73325–0.73646 |
| catalyst | 4.98423 | 4.76872 | -4.32% | 4.97769–4.99584 | 4.76454–4.76930 |

The [assembly query](../../src/spatial.rs) collects visible points and roles in a single pass. It uses the current particle's template directly, omits sites that participate in no reaction, and checks partner status for linked particles when occupied sites are excluded. The per-site filter still accounts for the halo. The reference comparison now covers both the initial state and a linked pair. Profile builds count the combined work in `grid.points`.

**Retain the change.** The sphere run was 5.87% shorter and the catalyst run 4.32% shorter. The planar ranges overlap. The [prior profile](../9afu/README.md) had identified the sphere's site list as a significant cost.

275 targeted tests passed and Clippy passed. The 12 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](377038.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](377038.cpu.tsv) and [summary](377038.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9afw | diff -u rust/reports/9afw/377038.summary.tsv -
(cd rust/reports/9afw && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
