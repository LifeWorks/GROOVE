# Free-site indexing for point trajectories

PBS [376434](376434.log.txt) compared [71e1c680](https://github.com/LifeWorks/GROOVE/commit/71e1c680d86ec6aae769f146a2ff263d432a8cf7) with [4bfbe4a1](https://github.com/LifeWorks/GROOVE/commit/4bfbe4a16ce41917f7a27c9843c65005c4dfffb0) on the same core of [n049](376434.hardware.txt) (AMD EPYC 7662 64-Core Processor). The serial programs used release optimization level 3, the 1.4 profile, seed 20260810 and the [same inputs](../9adz/376277.input-hashes.tsv). Each pair of builds alternated across a warmup and three measured blocks. Times include launch and normal output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 2.00647 | 1.49279 | -25.60% | 2.00115–2.00867 | 1.49157–1.50150 |
| sphere | 1.06028 | 1.06680 | +0.61% | 1.05772–1.06038 | 1.06504–1.06713 |
| catalyst | 11.13413 | 11.22274 | +0.80% | 11.12712–11.13675 | 11.21509–11.22485 |

Each local point query builds the grid from its available slots. The active mask excludes retained dimers and removed particles. The sweep recomputes it after new associations. Newly released and free state-changing sites retain the same visits. The MPI dispatchers still accept the complete routed list and apply the common filter. A regression compares every native snapshot of eight planar steps against the full query and checks the final ordered free contacts.

The planar model took about a quarter less time. The two assembly medians were slightly slower on this host, with no change in their point visitation because they use a separate solver. The final multi-engine run reports the net effect.

All [42 output digests](376434.agreement.tsv) agree across the eight runs per input and with the [earlier manifest](../9adr/376254.agreement.tsv), including the native checkpoints. The targeted suite passed 184 tests. Its 6 ignored cases belong to the [extended suite](../9aea/README.md). Clippy passed. [Measurements](376434.cpu.tsv) and the [reconstructed summary](376434.summary.tsv) refer to this pair only.

## Recheck

Run from the repository root. For new PBS runs use the revision pair and variables in [queue.tsv](queue.tsv), select a [currently available queue](../../TESTING.md#queue-selection) and preserve the original job directories.

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aee | diff -u rust/reports/9aee/376434.summary.tsv -
(cd rust/reports/9aee && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
