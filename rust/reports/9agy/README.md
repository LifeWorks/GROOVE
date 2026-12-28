# GROOVE 0.4.0 candidate verification

**Ready for a maintainer decision.** [PBS 377325](377325.log.txt) completed on n050 with exit 0. [Accounting](receipts.tsv) · [inputs](queue.tsv) · [queue selection](scheduling/decisions.tsv) · [placement](scheduling/hosts.tsv) · [exact submission](scheduling/submissions.tsv). The [receipt driver](../../pbs/perf_receipt.pbs) read an isolated Git export. It launched no simulations.

| Role | Immutable revision | Verification |
|---|---|---|
| Published base | [v0.3.1](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.1) | [Tag, main, downloads and CI](../9agr/README.md) |
| Timed solver | [8b817a1d2333](https://github.com/LifeWorks/GROOVE/commit/8b817a1d23339aba301298cb9468bb51ce942ab7) | [Three release builds and library probes](../9agu/README.md) |
| Source of all four archives | [8031d65bfe19](https://github.com/LifeWorks/GROOVE/commit/8031d65bfe19c26cb4f5c0113f0c8ca4456de72b) | [Candidate CI](https://github.com/LifeWorks/GROOVE/actions/runs/52252317997) and [installation evidence](../9agx/README.md) |
| Combined evidence | [06ccdacaa52f](https://github.com/LifeWorks/GROOVE/commit/06ccdacaa52f1a488a30b2c34c72473dc9ff2496) | [Verified checkout](377325.log.txt) and [CI run](https://github.com/LifeWorks/GROOVE/actions/runs/52253547220) |

The driver compared solver sources, library adapters, build configuration and resolved versions across the timed, packaged and evidence revisions. The portable manifest adds the [rotation test example](../../rsmpi/examples/rsmpi_rotation.rs) after timing. The comparison excludes only that example stanza. Later evidence and status records do not change the candidate.

* [Performance](../9agv/README.md) reproduced 340 launches, 85 medians, 83 matched comparisons, six Rust output controls and ten derived files. See [speedup](../9agv/speedup.svg), [efficiency](../9agv/efficiency.svg), [adapter changes](../9agv/adapters.svg) and [all samples](../9agv/medians.tsv).
* [Integrated checks](../9agw/README.md) recovered 43 ordinary runs, five restart edges, 36 reads, 8,192 seed pairs, 17 statistical intervals and 15 expected error cases. [Installation](../9agx/README.md) recovered 1,078 passing tests, 42 packaged references, guide examples and three portable installations.
* The four archive-level [SHA256SUMS](../9agx/SHA256SUMS) and all 4,115 entries in the inner manifests matched. The reader checked serial tool digests, exact distribution file sets, runtime requirements, vendor entries and source versions. See the [four local files](../9agx/archive-sizes.tsv) and [candidate instructions](../../releases/v0.4.0.md).

## Accounting and stop point

All 38 jobs are terminal. Of these, 34 exited zero. The entire record consists of the [runtime probe](../9agr/receipts.tsv), [pilot](../9ags/receipts.tsv), [individual changes](../9agt/receipts.tsv), [builds](../9agu/receipts.tsv), [shared comparison](../9agv/receipts.tsv), [regression](../9agw/receipts.tsv), [deployment](../9agx/receipts.tsv) and [this receipt](receipts.tsv).

| Nonzero result | Disposition |
|---|---|
| [377225](../9agu/README.md), −3 | PBS held the job on n097 before the script started. 377229 built the same revision on n049. |
| [377239](../9agw/README.md), 1 | The 43 positive cases finished. The test expected argument parsing before rank agreement. [#645](https://github.com/LifeWorks/GROOVE/issues/645) and 377243 cover the corrected negative checks only. |
| [377266](../9agx/README.md), 2 | [#646](https://github.com/LifeWorks/GROOVE/issues/646) corrected the guide export. 377268 ran both printed examples. |
| [377314](../9agx/377314.log.txt), 1 | The historical input directory was absent in this worktree. 377318 used the original verified inputs, reproduced the pending archive digest and passed all 42 comparisons. |

The first [UCX reduction](../9agr/README.md) exited zero with an incompatible 1.18.0 library on Open MPI 5. Only the corrected library selection was accepted. [Issue reconciliation](../maintenance/performance-646.txt) has no open delivery gates. The [performance assessment](../../PERFORMANCE_OPTIMIZATION_REPORT.md) and [decision B](../../MPI_BACKEND_DECISION.md) record the unmet efficiency and hybrid goals. Keep both adapters and all release defaults. No additional timing, backend migration, merge, tag or publication is planned without a new decision.
