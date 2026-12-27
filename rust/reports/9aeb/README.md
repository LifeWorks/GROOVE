# Assembly mobility and serial visit order

PBS [376431](376431.log.txt) compared [6139f182](https://github.com/LifeWorks/GROOVE/commit/6139f18217fd2c162c96b1689edbff50105455f8) with [d1e319b3](https://github.com/LifeWorks/GROOVE/commit/d1e319b3951e16a9d482ba36a4c832d0ea88bd83) on the same core of [n100](376431.hardware.txt) (AMD EPYC 9654 96-Core Processor). The serial programs used release optimization level 3, the 1.4 profile, seed 20260810 and the [same inputs](../9adz/376277.input-hashes.tsv). Each pair of builds alternated across a warmup and three measured blocks. Times include launch and normal output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.47473 | 1.46592 | -0.60% | 1.47062–1.48475 | 1.46502–1.47689 |
| sphere | 1.02319 | 0.91835 | -10.25% | 1.01653–1.44056 | 0.91538–0.92051 |
| catalyst | 11.07653 | 10.30488 | -6.97% | 11.05636–11.11787 | 10.29517–10.31248 |

The assembly scan borrows group members, stores site speeds in one vector and computes the outer radius only when checking a join. Isotropic rotational drag uses a single cube root per member. The serial sort now resolves the leading cell, neighbor, molecule and both sites in one stable pass. The tests cover sparse particle IDs, a reordered free list, reversed cell order and tail replacement.

[376430](376430.log.txt) on [n049](376430.hardware.txt) measured the [phase fractions](376430.profile.tsv) separately with instrumentation. Candidate mobility and ordering together occupied 8.1% of the catalyst step. Probability evaluation took 31.4% and selection with motion took 23.3%. The [instrumented outputs](376430.agreement.tsv) also match the 42-file manifest. The instrumented numbers serve only to guide the next change. The planar timing ranges overlap. The more substantial improvements are in assembly.

All [42 output digests](376431.agreement.tsv) agree across the eight runs per input and with the [earlier manifest](../9adr/376254.agreement.tsv), including the native checkpoints. The targeted suite passed 134 tests. Its 6 ignored cases belong to the [extended suite](../9aea/README.md). Clippy passed. [Measurements](376431.cpu.tsv) and the [reconstructed summary](376431.summary.tsv) refer to this pair only.

## Recheck

Run from the repository root. For new PBS runs use the revision pair and variables in [queue.tsv](queue.tsv), select a [currently available queue](../../TESTING.md#queue-selection) and preserve the original job directories.

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aeb | diff -u rust/reports/9aeb/376431.summary.tsv -
(cd rust/reports/9aeb && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
