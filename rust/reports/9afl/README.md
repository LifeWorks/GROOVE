# Preserving the simulation draw stream with fixed offsets

PBS [376985](376985.log.txt) compared [8fb33ad5](https://github.com/LifeWorks/GROOVE/commit/8fb33ad5874a210c585d7078c44b7a10a8f364d9) with [6b387e6f](https://github.com/LifeWorks/GROOVE/commit/6b387e6f32b51eb315f5e43e565dfec1977fe6e8) on CPU 0 of [n049](376985.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9afj/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.10954 | 1.06981 | -3.58% | 1.10532–1.11358 | 1.06869–1.07283 |
| sphere | 0.80276 | 0.79176 | -1.37% | 0.80239–0.80383 | 0.79068–0.79277 |
| catalyst | 6.56970 | 6.38888 | -2.75% | 6.56969–6.57883 | 6.38601–6.39739 |

**Retain the change.** All three measured medians decreased. The first catalyst warmup took 6.6079 seconds with 6.3631 seconds of user CPU time. Warmups are recorded and excluded for both programs under the same protocol.

The [simulation generator](../../src/math.rs) separates the two parts of its recurrence at the wrap and returns pairs of uniforms for the polar sampler and the [reaction draw](../../src/selection.rs). It retains the exact order of draws, including pairs spanning two successive refills. The new reference test checks every draw, cursor and saved word against the previous recurrence over several refills. The targeted test filter now includes the math and selection modules.

269 targeted tests passed and Clippy passed. The 12 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376985.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376985.cpu.tsv) and [summary](376985.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9afl | diff -u rust/reports/9afl/376985.summary.tsv -
(cd rust/reports/9afl && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
