# Free monomer proposals with six active axes

PBS [377030](377030.log.txt) compared [68a3794a](https://github.com/LifeWorks/GROOVE/commit/68a3794ad02ff6334c159811e106da7e5c79a37b) with [ae3d02c6](https://github.com/LifeWorks/GROOVE/commit/ae3d02c61abe9f49c3e223c0482c0af6bbbce371) on CPU 0 of [n049](377030.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9afj/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.05746 | 1.05433 | -0.30% | 1.05664–1.05930 | 1.05232–1.05956 |
| sphere | 0.78193 | 0.78186 | -0.01% | 0.78087–0.78458 | 0.78138–0.78638 |
| catalyst | 5.25934 | 5.06037 | -3.78% | 5.25823–5.26854 | 5.05988–5.06827 |

For a centered, unlinked molecule in a box with six mobile axes, [pose sampling](../../src/math.rs) collects exactly six accepted polar pairs in the original order. The [rigid proposal](../../src/rigid.rs) uses the first three for translation. It rotates a nonzero residual even when that residual arises only from mass weighting. With an exactly centered body the wall intervals are unchanged. Immobile axes still use ordinary displacement sampling. The general sampler remains the version restored after [377014](../9afq/README.md).

A scalar comparison checks all accepted polar pairs and the saved stream position at every pose across refills. The rigid comparison checks positions bit for bit against the full component transform with unit and fractional mass and with fixed rotation axes.

**Retain the change.** Catalyst time decreased by 3.78%. Both other workloads have overlapping measurement ranges.

274 targeted tests passed and Clippy passed. The 12 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](377030.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](377030.cpu.tsv) and [summary](377030.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aft | diff -u rust/reports/9aft/377030.summary.tsv -
(cd rust/reports/9aft && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
