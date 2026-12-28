# Reusing assembly contact lists across steps

PBS [376842](376842.log.txt) compared [4af3ba03](https://github.com/LifeWorks/GROOVE/commit/4af3ba0354a4d1656403f1d75448afb3b67c3ea8) with [9df197f4](https://github.com/LifeWorks/GROOVE/commit/9df197f4dea28a63e048ec6209bcf32a8df5db2f) on CPU 0 of [n100](376842.hardware.txt) (AMD EPYC 9654 96-Core Processor). The test used the [same three workloads](../9aeu/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 0.80744 | 0.81595 | +1.05% | 0.80702–0.81444 | 0.80787–0.82812 |
| sphere | 0.62997 | 0.61591 | -2.23% | 0.62964–0.63046 | 0.61562–0.61671 |
| catalyst | 5.30755 | 5.06399 | -4.59% | 5.30608–5.30764 | 5.05989–5.07055 |

**Retain the change.** The catalyst time fell 4.59% and the sphere time fell 2.23%. The separate planar control took 1.05% longer in this run. Use the final same-core comparison for the combined effect.

The [assembly step](../../src/assembly.rs) can use the preceding lists again after a committed or rejected motion proposal. Each search clears all visits and both surface cursors and restores the selection flags. Copies start with an empty pool. Restart data is unchanged. `assembly::tests::candidate_rows_reuse_space_without_reusing_visits_or_surface_cursors` checks a shrinking, growing, empty and repopulated list and a separate clone.

256 targeted tests passed and Clippy passed. The 12 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376842.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376842.cpu.tsv) and [summary](376842.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9afd | diff -u rust/reports/9afd/376842.summary.tsv -
(cd rust/reports/9afd && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
