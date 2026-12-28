# Compact lattice blocks for assembly roles

PBS [376814](376814.log.txt) compared [d9d617fb](https://github.com/LifeWorks/GROOVE/commit/d9d617fb8c992ce424a3c7ce5719beea11ce0128) with [2483872f](https://github.com/LifeWorks/GROOVE/commit/2483872f04c1d7069dfa68080a99f7bae4637701) on CPU 0 of [n049](376814.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9aeu/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.10649 | 1.12008 | +1.23% | 1.10368–1.10775 | 1.11658–1.12482 |
| sphere | 0.95977 | 0.96230 | +0.26% | 0.95966–0.96404 | 0.96098–0.96233 |
| catalyst | 8.16787 | 8.19943 | +0.39% | 8.14913–8.17875 | 8.19595–8.20068 |

**Exclude this experiment.** Separate blocks indexed by role and coordinate did not shorten any of the three elapsed medians. Planar and catalyst measured ranges were disjoint from their respective controls. Sphere timings overlap. The [follow-up commit](https://github.com/LifeWorks/GROOVE/commit/f7c1c7d5d758b8578491b9422b63e4c070051e38) restores the previous index. It keeps a test of the original contact sequence for compact and sparse sites with a missing partner, a noninteracting prefix and a reverse worker schedule.

The following comparison uses the original starting solver again. This experiment is excluded from the final performance results.

236 targeted tests passed and Clippy passed. The 9 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376814.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376814.cpu.tsv) and [summary](376814.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aex | diff -u rust/reports/9aex/376814.summary.tsv -
(cd rust/reports/9aex && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
