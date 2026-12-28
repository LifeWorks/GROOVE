# Rotational diffusion for multiple sites on one body

PBS [376848](376848.log.txt) compared [9df197f4](https://github.com/LifeWorks/GROOVE/commit/9df197f4dea28a63e048ec6209bcf32a8df5db2f) with [2e30e641](https://github.com/LifeWorks/GROOVE/commit/2e30e641c099914b0efc4c9842dd4c7cf4e7cc81) on CPU 0 of [n049](376848.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9aeu/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.10460 | 1.11033 | +0.52% | 1.10204–1.11334 | 1.10443–1.11160 |
| sphere | 0.80936 | 0.80549 | -0.48% | 0.80811–0.81422 | 0.80491–0.80662 |
| catalyst | 6.57490 | 6.57302 | -0.03% | 6.56868–6.57922 | 6.57268–6.57696 |

**Retain for the sphere workload.** All three sphere times were below the fastest baseline, with a median reduction of 0.48%. The other two ranges overlap their controls. This step shows no clear catalyst or planar benefit.

The [search](../../src/assembly.rs) evaluates the angular factor once per particle and uses a zero lever for a site exactly at the body center. Each other lever keeps its original norm. `assembly::tests::site_diffusion_keeps_the_original_lever_and_rotation_order` compares both rotation dimensions with the original expression bit for bit. An unanchored reservoir monomer shares the existing per-template drag calculation. Its center is calculated from the current position. Attached monomers and larger groups retain the full calculation with carriers.

257 targeted tests passed and Clippy passed. The 12 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376848.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376848.cpu.tsv) and [summary](376848.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9afe | diff -u rust/reports/9afe/376848.summary.tsv -
(cd rust/reports/9afe && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
