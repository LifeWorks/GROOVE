# Initial and continuing bulk encounters

PBS [376835](376835.log.txt) compared [ca3f2026](https://github.com/LifeWorks/GROOVE/commit/ca3f20269fc5540dccc198f8f0927c0e03128c7e) with [b32b05e0](https://github.com/LifeWorks/GROOVE/commit/b32b05e078b32d5ffae6e373104e8b8ef4ea7bb1) on CPU 0 of [n049](376835.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9aeu/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.11081 | 1.12028 | +0.85% | 1.10766–1.11286 | 1.11972–1.12260 |
| sphere | 0.93469 | 0.87070 | -6.85% | 0.93404–0.93738 | 0.87048–0.87142 |
| catalyst | 7.20483 | 7.09745 | -1.49% | 7.20129–7.20888 | 7.09249–7.09886 |

**Retain the change.** The sphere case takes 6.85% less time and the catalyst case takes 1.49% less. The planar case takes 0.85% more in this run. The combined comparison will measure all three again on the same core. `pair::point_selection_tests::mixed_bulk_contacts_keep_the_scalar_history_and_selection_rules` compares first contacts, surviving ordinary reactions and catalyst histories with the original scalar path. Histories requiring a different previous kernel continue to use that path. Only the independent numerical evaluations are grouped. Selection follows the original encounter order.

246 targeted tests passed and Clippy passed. The 10 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376835.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376835.cpu.tsv) and [summary](376835.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9afb | diff -u rust/reports/9afb/376835.summary.tsv -
(cd rust/reports/9afb && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
