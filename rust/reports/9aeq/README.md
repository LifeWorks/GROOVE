# Reuse isolated molecule drag during site search and free diffusion

PBS [376496](376496.log.txt) compared [21d5529d](https://github.com/LifeWorks/GROOVE/commit/21d5529dd10d678eb477239302705d4e14d320bf) with [868226d5](https://github.com/LifeWorks/GROOVE/commit/868226d55c55dfd3cbc480bfe3e2d7d854634329) on CPU 0 of [n049](376496.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9ael/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.10555 | 1.09867 | -0.62% | 1.09962–1.10655 | 1.09740–1.09976 |
| sphere | 0.97194 | 0.97761 | +0.58% | 0.97098–0.98636 | 0.97460–0.98069 |
| catalyst | 8.86991 | 8.39193 | -5.39% | 8.86163–8.87784 | 8.38895–8.39740 |

**Retain the change.** Catalyst time fell 5.39%. The planar and sphere ranges overlap their controls.

The [monomer calculation](../../src/rigid.rs) keeps a single template's drag for consecutive isolated particles in an immutable model. Each center still uses the mass-weighted accumulation and division, including a possible residual after rounding. Assemblies with carriers continue to use the full component. When a moving monomer in a box has all sites at its exact center, rotation cannot affect its proposal. Those cases consume the original polar draws, including rejected attempts, without evaluating unused angular displacements. A nonzero residual still rotates.

The new test compares all three center, translation and rotation values by their bits across alternating templates, anisotropic diffusion and a stationary angular component. The existing reflected motion test also compares the full random stream and proposed positions to ordinary rigid propagation.

234 targeted tests passed and Clippy passed. The 9 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376496.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376496.cpu.tsv) and [summary](376496.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aeq | diff -u rust/reports/9aeq/376496.summary.tsv -
(cd rust/reports/9aeq && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
