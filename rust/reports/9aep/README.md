# Read the first visit directly from the computed encounter

PBS [376491](376491.log.txt) compared [8623c827](https://github.com/LifeWorks/GROOVE/commit/8623c82704d8329943b684e523e2b04bc3affdd7) with [21d5529d](https://github.com/LifeWorks/GROOVE/commit/21d5529dd10d678eb477239302705d4e14d320bf) on CPU 0 of [n049](376491.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9ael/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.09611 | 1.10470 | +0.78% | 1.09562–1.09744 | 1.10319–1.10480 |
| sphere | 0.97649 | 0.96762 | -0.91% | 0.97520–0.97857 | 0.96688–0.97169 |
| catalyst | 8.97329 | 8.86147 | -1.25% | 8.97231–8.99427 | 8.85672–8.86353 |

**Retain for the combined comparison.** The catalyst used 1.25% less time and the sphere 0.91% less. Planar elapsed time rose by 0.78% in this allocation. The final comparison will measure all changes together against the initial development build.

When an [assembly encounter](../../src/assembly.rs) produces an event, the initial visit now carries its computed probability. The reverse visit can still read the shared history after a rejected proposal. Zero-mobility loops still resolve their current rate during selection. Exclusion visits, random draws, removal on compartment passage and the native file format retain the old behavior.

An existing [cluster threshold test](../../src/assembly/cluster.rs) now replays the same contacts with precomputed probabilities. Each result must have the same complete snapshot as the original sweep, including the transition between a rigid retry and a stationary group.

233 targeted tests passed and Clippy passed. The 9 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376491.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376491.cpu.tsv) and [summary](376491.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aep | diff -u rust/reports/9aep/376491.summary.tsv -
(cd rust/reports/9aep && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
