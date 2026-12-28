# Indexing only sites with a later partner

PBS [376853](376853.log.txt) compared [2e30e641](https://github.com/LifeWorks/GROOVE/commit/2e30e641c099914b0efc4c9842dd4c7cf4e7cc81) with [480913c5](https://github.com/LifeWorks/GROOVE/commit/480913c5492e21cbce44f9a869391ff2423731af) on CPU 0 of [n100](376853.hardware.txt) (AMD EPYC 9654 96-Core Processor). The test used the [same three workloads](../9aeu/README.md), seed 20260810, `--nerdss-1.4` and release optimization level 3. For each workload the two programs alternated across one warmup and three measured blocks. Times include process startup and output. Negative changes mean less elapsed time.

| Workload | Before, s | After, s | Median change | Before range, s | After range, s |
|---|---:|---:|---:|---:|---:|
| planar | 0.80551 | 0.81085 | +0.66% | 0.80477–0.80825 | 0.80932–0.81140 |
| sphere | 0.61712 | 0.62555 | +1.37% | 0.61315–0.62241 | 0.61889–0.62725 |
| catalyst | 5.00928 | 5.02791 | +0.37% | 4.99766–5.01200 | 5.01532–5.03062 |

**Exclude this experiment.** Inserting a site into the spatial index only when a later reactant could query it preserved the contact order, but all three elapsed medians rose. The slowest catalyst baseline still finished before the fastest modified run. The [frozen version](https://github.com/LifeWorks/GROOVE/commit/e77683dd06d4b61d26679fd2dbddddfe0cada682) restores the search used in [376848](../9afe/README.md).

The retained test `spatial::tests::terminal_reactants_visit_all_earlier_partners_in_order` compares the full six-contact sequence for a mixture of reactants, a missing role and a prefix under serial and reverse chunk execution. The experiment also checked which three sites entered its temporary index. That implementation-specific observation is in the [original trial](https://github.com/LifeWorks/GROOVE/commit/480913c5492e21cbce44f9a869391ff2423731af).

258 targeted tests passed and Clippy passed. The 12 extended cases skipped by these commands are accounted for in the [extended inventory](../9aea/README.md). Each model reproduced all 14 files across the eight processes, including the native restart. The [42 digests](376853.agreement.tsv) match the [frozen manifest](../9adr/376254.agreement.tsv). See the [individual measurements](376853.cpu.tsv) and [summary](376853.summary.tsv).

## Recheck

From the repository root run the following commands. For a fresh PBS measurement use the recorded request and [current queue availability](../../TESTING.md#queue-selection).

```bash
python3 -B rust/tools/check_cpu_changes.py rust/reports/9aff | diff -u rust/reports/9aff/376853.summary.tsv -
(cd rust/reports/9aff && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
