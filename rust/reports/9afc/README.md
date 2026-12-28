# Spherical reflection and borrowed component membership

PBS [376838](376838.log.txt) compared [b32b05e0](https://github.com/LifeWorks/GROOVE/commit/b32b05e078b32d5ffae6e373104e8b8ef4ea7bb1) with [4af3ba03](https://github.com/LifeWorks/GROOVE/commit/4af3ba0354a4d1656403f1d75448afb3b67c3ea8) on CPU 0 of [n049](376838.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9aeu/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.11829 | 1.10137 | -1.51% | 1.11793–1.12363 | 1.10024–1.10677 |
| sphere | 0.87295 | 0.82991 | -4.93% | 0.87279–0.87445 | 0.82732–0.83405 |
| catalyst | 7.13413 | 7.00381 | -1.83% | 7.12734–7.15060 | 6.99512–7.00675 |

**Retain the change.** Sphere elapsed time fell by 4.93% and catalyst time by 1.83%. The planar path does not run these changes. Assembly mobility and reservoir visits borrow the existing member list. Spherical proposals defer building the slot vector used by box motion.

For spherical reflection, sites well inside the wall cannot select a reflection direction. The filter uses a conservative squared radius. Candidates close to or beyond the wall still use the original norm, the original order and the same limit. The full calculation also handles exceptional scales. `sphere::tests::interior_filter_matches_full_norm_for_translations_and_wall_contacts` compares the resulting coordinates bit for bit against the full path. The targeted selection now includes the sphere and reservoir tests.

255 targeted tests passed and Clippy passed. The 12 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376838.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376838.cpu.tsv) and [summary](376838.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9afc | diff -u rust/reports/9afc/376838.summary.tsv -
(cd rust/reports/9afc && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
