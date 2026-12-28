# Contact history lookup and sorted export

PBS [376990](376990.log.txt) compared [6b387e6f](https://github.com/LifeWorks/GROOVE/commit/6b387e6f32b51eb315f5e43e565dfec1977fe6e8) with [790a4826](https://github.com/LifeWorks/GROOVE/commit/790a48263bc24b7881d90a2c6c8a9881b5ca3a3d) on CPU 0 of [n049](376990.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9afj/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.06201 | 1.06633 | +0.41% | 1.05736–1.06543 | 1.06411–1.06767 |
| sphere | 0.79367 | 0.79235 | -0.17% | 0.79246–0.79830 | 0.78699–0.79566 |
| catalyst | 6.39386 | 6.21827 | -2.75% | 6.38361–6.39450 | 6.21697–6.23523 |

**Retain the change.** All catalyst measurements were shorter than the fastest preceding measurement. The planar control and sphere median changes were below 0.5% in magnitude.

The [assembly pass](../../src/assembly.rs) reserves space for bulk events and looks up stored survival by endpoints. The [checkpoint writer](../../src/checkpoint.rs), [C++ exporter](../../src/export_assembly.rs), [distributed records](../../src/distributed/space/assemblies/piece.rs) and checkpoint checks use sorted endpoint order. The new test compares replacement, deletion and export order with the preceding ordered map. The later functional checks must verify native and imported restarts and distributed output together.

270 targeted tests passed and Clippy passed. The 12 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376990.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376990.cpu.tsv) and [summary](376990.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9afm | diff -u rust/reports/9afm/376990.summary.tsv -
(cd rust/reports/9afm && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
