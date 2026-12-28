# Grouped contact history and legacy record reconstruction

PBS [377027](377027.log.txt) compared [fb691da3](https://github.com/LifeWorks/GROOVE/commit/fb691da3bbb58c49499af4f5e6dad98d89f9bba6) with [68a3794a](https://github.com/LifeWorks/GROOVE/commit/68a3794ad02ff6334c159811e106da7e5c79a37b) on CPU 0 of [n049](377027.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9afj/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.04656 | 1.05506 | +0.81% | 1.04502–1.04902 | 1.05416–1.05637 |
| sphere | 0.78542 | 0.77888 | -0.83% | 0.78419–0.78571 | 0.77614–0.78248 |
| catalyst | 5.54278 | 5.24781 | -5.32% | 5.53630–5.54333 | 5.24453–5.25209 |

The [site history store](../../src/assembly/history.rs) places short runs with the same first particle in a contiguous array. Remapped or imported records, long runs, sparse particle IDs and interleaved runs can use the ordinary map. Checkpoint, export and distributed callers still request canonical endpoint order. The row test compares the result with an independent map through filtering, replacement, deletion, fallback and particle ID remapping.

The [previous job](../9afr/README.md) found missing conversions in the legacy assembly reader. [#639](https://github.com/LifeWorks/GROOVE/issues/639) adds recovery and iterator collection for that reader. This rerun used the original baseline and passed the build. Broader legacy format coverage stays in the existing final checks.

**Retain the change.** The catalyst time fell by 0.295 seconds (5.32%). Planar time increased by 0.81% and sphere time decreased by 0.83%. Recheck the net differences in the four-program comparison.

273 targeted tests passed and Clippy passed. The 12 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](377027.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](377027.cpu.tsv) and [summary](377027.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9afs | diff -u rust/reports/9afs/377027.summary.tsv -
(cd rust/reports/9afs && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
