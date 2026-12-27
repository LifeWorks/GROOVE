# Staged particles and point-dimer translation

PBS [376458](376458.log.txt) compared [417dd6ad](https://github.com/LifeWorks/GROOVE/commit/417dd6adb5eb93ce9218dc547f99c5be0848b3a4) with [186746de](https://github.com/LifeWorks/GROOVE/commit/186746de8e4349bf0f4cbd02d4e4da4ab1ffb1bc) on the same core of [n049](376458.hardware.txt) (AMD EPYC 7662 64-Core Processor). The serial programs used release optimization level 3, the 1.4 profile, seed 20260810 and the [same inputs](../9adz/376277.input-hashes.tsv). Each pair of builds alternated across a warmup and three measured blocks. Times include launch and normal output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.50734 | 1.09431 | -27.40% | 1.50612–1.50992 | 1.09421–1.09527 |
| sphere | 1.05326 | 1.03506 | -1.73% | 1.05207–1.06120 | 1.03289–1.03937 |
| catalyst | 10.82841 | 10.45177 | -3.48% | 10.79023–10.84397 | 10.44792–10.45392 |

After committing a step the previous particle rows can supply the next proposal. The preparation pass rewrites ID, type, center, offsets and states. It handles changes in both row count and site count. A simulation clone and a checkpoint carry only the physical state. Dimer translations with zero rotation and centered sites retain the full center-relative arithmetic and the same reflected interval. Other poses continue through the general rigid transform. The [motion test](../../src/rigid.rs) compares both reflected centers bitwise. The [staging test](../../src/binding.rs) checks shrinkage, growth, changed IDs, changed types and a different site count. The main improvement is on the 1,600-particle planar input.

All [42 output digests](376458.agreement.tsv) agree across the eight runs per input and with the [earlier manifest](../9adr/376254.agreement.tsv), including the native checkpoints. The targeted suite passed 210 tests. Its 6 ignored cases belong to the [extended suite](../9aea/README.md). Clippy passed. [Measurements](376458.cpu.tsv) and the [reconstructed summary](376458.summary.tsv) refer to this pair only.

## Recheck

Run from the repository root. For new PBS runs use the revision pair and variables in [queue.tsv](queue.tsv), select a [currently available queue](../../TESTING.md#queue-selection) and preserve the original job directories.

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aei | diff -u rust/reports/9aei/376458.summary.tsv -
(cd rust/reports/9aei && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
