# Compact site searches in lattice order

PBS [376996](376996.log.txt) compared [790a4826](https://github.com/LifeWorks/GROOVE/commit/790a48263bc24b7881d90a2c6c8a9881b5ca3a3d) with [3286d023](https://github.com/LifeWorks/GROOVE/commit/3286d023395871906fb75b484ba9828978b01ac4) on CPU 0 of [n049](376996.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9afj/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.06535 | 1.05830 | -0.66% | 1.06534–1.07177 | 1.05811–1.05984 |
| sphere | 0.79078 | 0.79062 | -0.02% | 0.79016–0.79293 | 0.78973–0.79128 |
| catalyst | 6.23469 | 5.67574 | -8.97% | 6.22858–6.27067 | 5.66691–5.71618 |

A compact disjoint-role search intersects prefix sets along each coordinate. Bit order follows the old cell and insertion order. It retains the final distance, owner, partner and acceptance checks. The reference test compares ordered contacts against the ordinary cell path, including partial words and the fallback for wide populations. Parallel, partitioned and non-disjoint queries still use the ordinary path.

The [first attempt](../9afn/README.md) stopped before timing because Clippy found an unused type alias. [#638](https://github.com/LifeWorks/GROOVE/issues/638) removed that declaration. This job repeated the checks with the original comparison baseline. Retain the change for the 8.97% reduction on the catalyst workload. The other two medians changed by less than one percent.

271 targeted tests passed and Clippy passed. The 12 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376996.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376996.cpu.tsv) and [summary](376996.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9afo | diff -u rust/reports/9afo/376996.summary.tsv -
(cd rust/reports/9afo && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
