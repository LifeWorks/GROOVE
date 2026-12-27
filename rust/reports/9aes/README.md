# Single-site serial traversal order

PBS [376500](376500.log.txt) compared [8addf0e9](https://github.com/LifeWorks/GROOVE/commit/8addf0e9aeaa94e349788fa7dc4760c3cf229800) with [dcbc1e3f](https://github.com/LifeWorks/GROOVE/commit/dcbc1e3f59550130d8e1c85190c8021e0f190085) on CPU 0 of [n049](376500.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9ael/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.10514 | 1.10356 | -0.14% | 1.10089–1.11198 | 1.10190–1.10870 |
| sphere | 0.95304 | 0.95619 | +0.33% | 0.95240–0.95361 | 0.95598–0.95712 |
| catalyst | 8.12569 | 8.11490 | -0.13% | 8.12508–8.13164 | 8.11185–8.11986 |

Point queries have a single site per particle. The [serial order](../../src/serial_order.rs) can therefore use the same integer order for sparse and dense point lists without scanning site rows. Multi-site queries retain the sparse tuple path. The tests compare the point order with the original tuple key, including the slot order after removals.

The planar medians differed by 0.14% and the measured ranges overlap. This result does not establish that the 1.31% increase in [376497](../9aer/README.md) was recovered. The sphere and catalyst medians changed by less than 0.4%. Retain the common point order for both list densities and assess the total impact by comparing the starting and final executables on the same processor.

235 targeted tests passed and Clippy passed. The 9 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376500.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376500.cpu.tsv) and [summary](376500.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aes | diff -u rust/reports/9aes/376500.summary.tsv -
(cd rust/reports/9aes && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
