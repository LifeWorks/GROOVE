# Group continuing catalyst calculations by continued fraction depth

PBS [376829](376829.log.txt) compared [cac5a2ec](https://github.com/LifeWorks/GROOVE/commit/cac5a2ec9b6b082f8b59f77a324648269c6c92f0) with [b02cc529](https://github.com/LifeWorks/GROOVE/commit/b02cc529e32256b17a6f975f05d90c551055323d) on CPU 0 of [n100](376829.hardware.txt) (AMD EPYC 9654 96-Core Processor). The test used the [same three workloads](../9aeu/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 0.81933 | 0.80393 | -1.88% | 0.80904–0.82231 | 0.80317–0.81441 |
| sphere | 0.71866 | 0.71879 | +0.02% | 0.71828–0.71995 | 0.71769–0.72937 |
| catalyst | 5.97431 | 5.46874 | -8.46% | 5.97241–5.97935 | 5.46499–5.46954 |

**Retain the change.** All three catalyst observations were below every control observation. Sphere timings overlapped. The planar median also fell, but that input uses a different solver and is a control.

Continuing bulk state changes use four scaled complementary error functions. The [pair kernel](../../src/pair.rs) groups arguments by the original continued fraction depth. Eight independent lanes execute together after each longer fraction reaches the common depth. The power series for arguments below one, the original number of terms, per-argument operations, previous survival and current kernel remain unchanged. Short lists use the previous paired calculation. The [assembly pass](../../src/assembly.rs) saves the results in contact order before sampling.

The new test compares weights, probabilities and the next stored gap value bit for bit against separate density and association calls. It checks local and transferred histories, a change in mobility and rate, and both full and partial groups. See also the preceding [rate check](../9aey/README.md).

244 targeted tests passed and Clippy passed. The 10 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376829.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376829.cpu.tsv) and [summary](376829.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aez | diff -u rust/reports/9aez/376829.summary.tsv -
(cd rust/reports/9aez && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
