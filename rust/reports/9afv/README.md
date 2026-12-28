# Stable dense neighbor order in a single sort

PBS [377034](377034.log.txt) compared [ae3d02c6](https://github.com/LifeWorks/GROOVE/commit/ae3d02c61abe9f49c3e223c0482c0af6bbbce371) with [449bc03e](https://github.com/LifeWorks/GROOVE/commit/449bc03e6c658e02e0a4e0f25b9228cead72d376) on CPU 0 of [n050](377034.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9afj/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.05244 | 1.06029 | +0.75% | 1.05141–1.05471 | 1.05818–1.06070 |
| sphere | 0.79022 | 0.78234 | -1.00% | 0.78929–0.79104 | 0.78190–0.78482 |
| catalyst | 5.35685 | 5.13972 | -4.05% | 5.35121–5.38866 | 5.13751–5.15489 |

For dense lists that fit a single integer key, the [serial ordering pass](../../src/serial_order.rs) filters neighbors from the forward stencil while constructing the key. The original input index is the final tie breaker. The dense and sparse test compares 65 contacts, including duplicates, reordered sites and distant particles with and without the neighbor filter. Sparse and wider keys keep the preceding implementation.

Retain the change. The catalyst median decreased by 4.05% and the sphere median by 1.00%. The planar median increased by 0.75%. This node differs from [377030](../9aft/README.md), so use only the two programs within each job to assess individual changes.

275 targeted tests passed and Clippy passed. The 12 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](377034.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](377034.cpu.tsv) and [summary](377034.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9afv | diff -u rust/reports/9afv/377034.summary.tsv -
(cd rust/reports/9afv && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
