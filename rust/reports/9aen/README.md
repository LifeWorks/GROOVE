# Skip empty partner searches and distant cell corners

PBS [376475](376475.log.txt) compared [734566d3](https://github.com/LifeWorks/GROOVE/commit/734566d319de80daf72be61a80099e79661b5ad7) with [5ec1dfba](https://github.com/LifeWorks/GROOVE/commit/5ec1dfbaa2c006aa730bceab54470299bacdd7a9) on CPU 0 of [n049](376475.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9ael/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.09603 | 1.09489 | -0.10% | 1.09209–1.09923 | 1.09288–1.09891 |
| sphere | 1.03876 | 0.96984 | -6.63% | 1.03472–1.03963 | 0.96962–0.97159 |
| catalyst | 10.47218 | 9.69218 | -7.45% | 10.46391–10.47650 | 9.68996–9.69583 |

**Retain both filters.** The catalyst and sphere ranges are disjoint from their respective baselines. The two planar ranges overlap.

The [spatial scan](../../src/spatial.rs) accumulates roles in the already visited prefix. A query with no earlier compatible role has no partner to return. Prefix and halo sites still contribute their roles, and every later worker chunk conservatively allows all roles from preceding chunks. Candidates far outside the reaction sphere skip both `hypot` calls. The squared-distance test only rejects distant corners. Its rounding margin keeps close cases for the original inclusive distance comparison. Near very small or very large cutoffs that comparison still decides the result.

The new diagonal case compares the scalar distance with the grid and streaming results at the cutoff and at the adjacent floating-point values, including scales where squaring alone would be inconclusive. The existing tests compare the exact contact sequence for distinct, repeated and shared reaction roles with serial and reverse chunk execution.

232 targeted tests passed and Clippy passed. The 9 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376475.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376475.cpu.tsv) and [summary](376475.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aen | diff -u rust/reports/9aen/376475.summary.tsv -
(cd rust/reports/9aen && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
