# Single unconditional reaction rate

PBS [376820](376820.log.txt) compared [d9d617fb](https://github.com/LifeWorks/GROOVE/commit/d9d617fb8c992ce424a3c7ce5719beea11ce0128) with [cac5a2ec](https://github.com/LifeWorks/GROOVE/commit/cac5a2ec9b6b082f8b59f77a324648269c6c92f0) on CPU 0 of [n049](376820.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9aeu/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.10906 | 1.09896 | -0.91% | 1.10778–1.11014 | 1.09645–1.10279 |
| sphere | 0.95466 | 0.94984 | -0.51% | 0.95322–0.95559 | 0.94894–0.95147 |
| catalyst | 8.10662 | 7.98452 | -1.51% | 8.10569–8.11233 | 7.98078–7.98684 |

**Retain this change.** Each measured catalyst run was faster than its paired control. The other two inputs had small decreases in median time. The [preceding grid experiment](../9aex/README.md) is absent from both programs.

Once the [product lookup](../../src/site_rules.rs) has matched the two reacting sites, a single rate row without additional state or occupancy conditions has the same value in either orientation. That case now returns the rate directly. The original rule ordering and symmetric fallback still apply to all other cases. A new test checks both orientations and rejects a missing ancillary state or bond. The paired test driver now includes the site-rule tests, bringing the number of explicitly skipped cases in this subset to ten. Both the default and extended inventories are checked separately.

243 targeted tests passed and Clippy passed. The 10 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376820.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376820.cpu.tsv) and [summary](376820.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aey | diff -u rust/reports/9aey/376820.summary.tsv -
(cd rust/reports/9aey && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
