# Centered motion and encounter history

PBS [376432](376432.log.txt) compared [d1e319b3](https://github.com/LifeWorks/GROOVE/commit/d1e319b3951e16a9d482ba36a4c832d0ea88bd83) with [7e56da75](https://github.com/LifeWorks/GROOVE/commit/7e56da75187adeaf648ece58e48ec50709e9b05c) on the same core of [n049](376432.hardware.txt) (AMD EPYC 7662 64-Core Processor). The serial programs used release optimization level 3, the 1.4 profile, seed 20260810 and the [same inputs](../9adz/376277.input-hashes.tsv). Each pair of builds alternated across a warmup and three measured blocks. Times include launch and normal output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.96823 | 1.97224 | +0.20% | 1.96811–1.97253 | 1.96183–1.97271 |
| sphere | 1.18081 | 1.16742 | -1.13% | 1.17449–1.18769 | 1.16397–1.16850 |
| catalyst | 13.33732 | 11.77271 | -11.73% | 13.29990–13.35144 | 11.76076–11.79013 |

An isolated box molecule with every site at its center needs only a deferred position. Translation and angular draws still occur in order. The proposal retains any rounding difference between the weighted center and the original point and respects late cancellation. The general rigid path supplies the reference for a bitwise position and random-stream test. Spheres, reservoirs, compartments, linked particles and off-center sites keep their general motion. The previous encounter tree is retained on the old state while a new tree is built for the trial. The catalyst benefits most. The small change in the planar median lies within overlapping ranges.

All [42 output digests](376432.agreement.tsv) agree across the eight runs per input and with the [earlier manifest](../9adr/376254.agreement.tsv), including the native checkpoints. The targeted suite passed 135 tests. Its 6 ignored cases belong to the [extended suite](../9aea/README.md). Clippy passed. [Measurements](376432.cpu.tsv) and the [reconstructed summary](376432.summary.tsv) refer to this pair only.

## Recheck

Run from the repository root. For new PBS runs use the revision pair and variables in [queue.tsv](queue.tsv), select a [currently available queue](../../TESTING.md#queue-selection) and preserve the original job directories.

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aec | diff -u rust/reports/9aec/376432.summary.tsv -
(cd rust/reports/9aec && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
