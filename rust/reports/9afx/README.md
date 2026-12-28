# Consecutive draws for a fully mobile pose

PBS [377041](377041.log.txt) compared [161b2c7a](https://github.com/LifeWorks/GROOVE/commit/161b2c7a46fb8871a8704ef049291b9b9e22dc19) with [1eb27f9b](https://github.com/LifeWorks/GROOVE/commit/1eb27f9bfaa36120501a207ee17add99ebc75ae0) on CPU 0 of [n049](377041.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9afj/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.06728 | 1.07972 | +1.16% | 1.06340–1.07413 | 1.07724–1.08894 |
| sphere | 0.73504 | 0.73524 | +0.03% | 0.73220–0.74169 | 0.73171–0.95921 |
| catalyst | 4.77325 | 4.65485 | -2.48% | 4.76914–4.77965 | 4.64952–4.65743 |

Six accepted polar pairs always consume at least twelve words. The [pose sampler](../../src/math.rs) converts the first twelve together when they share a block. Mapping the unsigned word to a signed value centered at zero and scaling by a power of two reproduces the same binary coordinates. Rejected attempts and block crossings retain the original order. The scalar reference checks each accepted pair and the complete saved stream.

Retain for the catalyst workload. Its median fell by 0.118 seconds (2.48%) while planar time rose by 0.012 seconds (1.16%). The sphere median changed by 0.03%. One measured sphere process took 0.9592 seconds. All observations are included in the ranges. Check the net planar cost in the final combined comparison.

275 targeted tests passed and Clippy passed. The 12 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](377041.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](377041.cpu.tsv) and [summary](377041.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9afx | diff -u rust/reports/9afx/377041.summary.tsv -
(cd rust/reports/9afx && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
