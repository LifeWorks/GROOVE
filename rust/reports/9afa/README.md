# Reduce empty neighbor lookups in dilute overlap sweeps

PBS [376831](376831.log.txt) compared [b02cc529](https://github.com/LifeWorks/GROOVE/commit/b02cc529e32256b17a6f975f05d90c551055323d) with [ca3f2026](https://github.com/LifeWorks/GROOVE/commit/ca3f20269fc5540dccc198f8f0927c0e03128c7e) on CPU 0 of [n049](376831.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9aeu/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.10592 | 1.11186 | +0.54% | 1.10522–1.10674 | 1.10978–1.11522 |
| sphere | 0.94750 | 0.93521 | -1.30% | 0.94467–0.95025 | 0.92774–0.93702 |
| catalyst | 7.27597 | 7.18004 | -1.32% | 7.27455–7.27650 | 7.18001–7.19557 |

**Retain for the final comparison.** The three measured sphere and catalyst runs each finished faster than their respective controls. All three planar observations were slower. That path keeps its previous cell width. The direct multi-program comparison will measure the overall effect on this input.

The [search](../../src/spatial.rs) tries wider cells for the short overlap cutoff only if the box is wide enough in every dimension and contains at least as many wide cells by volume as particles. The physical radius, ownership halo and final inclusive distance check stay the same. Before any redraw, a stable sort within each later endpoint restores the original cell order for its earlier partners. The new test uses both sides of zero, a coarse-cell boundary, tied cells and one exact-cutoff contact. The [earlier grid experiment](../9aex/README.md) is excluded.

245 targeted tests passed and Clippy passed. The 10 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376831.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376831.cpu.tsv) and [summary](376831.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9afa | diff -u rust/reports/9afa/376831.summary.tsv -
(cd rust/reports/9afa && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
