# Discarded reaction draws

PBS [377010](377010.log.txt) compared [3286d023](https://github.com/LifeWorks/GROOVE/commit/3286d023395871906fb75b484ba9828978b01ac4) with [fb691da3](https://github.com/LifeWorks/GROOVE/commit/fb691da3bbb58c49499af4f5e6dad98d89f9bba6) on CPU 0 of [n049](377010.hardware.txt) (AMD EPYC 7662 64-Core Processor). The test used the [same three workloads](../9afj/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 1.06079 | 1.04783 | -1.22% | 1.05295–1.06151 | 1.04661–1.04879 |
| sphere | 0.78969 | 0.78578 | -0.50% | 0.78710–0.79453 | 0.78263–0.78737 |
| catalyst | 5.65751 | 5.54555 | -1.98% | 5.65647–5.66064 | 5.54494–5.55225 |

Cleared and excluded candidates still advance the random stream by two words and count as visits for a forced choice. Loop closures involving just-released particles retain their original no-draw rule. A nonmoving reaction and a moving encounter with zero on-rate remain distinct. The new selection test starts one word before a refill and checks the forced and ordinary choices, all generator words and the cursor against explicit draws.

Retain the change. The largest absolute saving was 0.112 seconds on the catalyst run. Only the planar and catalyst measurement ranges are separated.

272 targeted tests passed and Clippy passed. The 12 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](377010.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](377010.cpu.tsv) and [summary](377010.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9afp | diff -u rust/reports/9afp/377010.summary.tsv -
(cd rust/reports/9afp && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
