# Three-axis polar batches in general diffusion

PBS [377014](377014.log.txt) compared [fb691da3](https://github.com/LifeWorks/GROOVE/commit/fb691da3bbb58c49499af4f5e6dad98d89f9bba6) with [0ad9deef](https://github.com/LifeWorks/GROOVE/commit/0ad9deef4ac65cf1e9bb4b935f89d107c4669926) on CPU 0 of [n049](377014.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9afj/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.05009 | 1.08663 | +3.48% | 1.04549–1.05781 | 1.08379–1.09101 |
| sphere | 0.78623 | 0.78108 | -0.65% | 0.78610–0.78667 | 0.77583–0.78437 |
| catalyst | 5.56029 | 5.44404 | -2.09% | 5.55904–5.57259 | 5.44330–5.44479 |

The trial collected one accepted polar pair for each of three mobile axes before scaling the variates, including the remote skip path. A direct comparison with the scalar rejection loop covered mixed active and frozen axes across refills.

**Reverted in [58ca361e](https://github.com/LifeWorks/GROOVE/commit/58ca361ea832ae393d83eb19a87cdc0d493df646).** The catalyst run was 2.09% shorter, but planar time increased by 3.48%. The planar ranges do not overlap. Keep the general path unchanged and test batching locally where six active axes are known in advance. The original trial and its test remain at the measured revision.

273 targeted tests passed and Clippy passed. The 12 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](377014.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](377014.cpu.tsv) and [summary](377014.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9afq | diff -u rust/reports/9afq/377014.summary.tsv -
(cd rust/reports/9afq && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
