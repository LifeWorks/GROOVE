# Verification of the optimized Rust solver after 0.2.0

**All seven jobs passed on [c5f7c18a](https://github.com/LifeWorks/GROOVE/commit/c5f7c18af13e46d4746848a86eda50d43c53bbb5).** The solver matches [186746de](../9aei/README.md) after removal of the [rate-cache experiment](../9aej/README.md). The published 0.2.0 release remains available separately. [CPU comparison](../9ael/README.md) uses this same development executable.

## Test inventory

PBS [376462](376462.log.txt) built an offline installation from an exported checkout and ran the [default suite](376462.tests.log.txt). All 1,046 previous passes, including the documentation example, are present. Eight new passes cover site selection, particle reuse, paired probabilities, motion and reflection, serial order and spatial grouping. A checkpoint at step 17 and continuation through step 39 produced the same final native file as an uninterrupted run. The installed analysis command read the results.

The 63 tests skipped in the default invocation have a one-to-one match by target and name with the [63 explicit passes](376463.results.tsv) from [376463](376463.log.txt). They match the [release inventory](../9aea/README.md). **1,117 distinct tests passed** across these two jobs. The checks below are counted separately because some exercise the same paths or use other features.

## Compatibility, physical controls and parallel execution

| PBS job | Result |
|---|---|
| [376461](376461.log.txt) | [13/13 groups](376461.candidate.tsv), [33/33 imports](376461.imports.tsv) and [17/17 exchanges](376461.exchange.tsv) match the [original scope](../9adw/README.md). All nine expected rejections have the same case names and exit codes as the baseline. |
| [376464](376464.log.txt) | The [P11 rotation protocol](../9fb/protocol.md) produced the original digest of all 8,192 rows for each of 1, 2 and 4 MPI ranks. The [17 intervals](376464.intervals.tsv) match the archived values and all pass. This run leaves the [historical launcher observation](../9aeg/README.md) open. |
| [376466](376466.log.txt) | Offline rsmpi build with Open MPI 4.1.8. Six collective rounds at both 1 and 4 ranks passed. The 4-rank rsmpi and hybrid output directories each matched serial at step 10. |
| [376467](376467.log.txt) | All 2,712 planar values passed the original 1e-6 bound. The largest error was 2.649e-9 rounded up. All 14 annular controls passed the 1e-8 area and 1e-14 release bounds using the [independent calculation](376467.release_precision.txt). |
| [376468](376468.log.txt) | 11/11 tests with the optional CPU search interface passed, including a fully bound system with no free sites. Device performance requires separate measurements. |

In 376461 the serial, Rayon, deterministic MPI and hybrid runners produced identical sets of 14 files. Native split runs and the continuation of the gathered two-rank archive agreed. Distributed point and rigid snapshots included the empty case. Spherical motion preserved all 900 points and six conserved totals. Both creation runs recorded 36,234 births. The four reversible fractions and three catalyst fractions reproduce the [earlier observations](../9adw/README.md) within the existing 0.25 ± 0.06 and 1/6 ± 0.04 criteria. The [serial binary](376461.binaries.sha256) also matches the installed program, the [rsmpi job](376466.binaries.sha256) and the timed development build.

For [#631](https://github.com/LifeWorks/GROOVE/issues/631), key 6 still has a raw difference of 2.0731e-7 against the upstream result. The scaled area error against the independent calculation is 2.8052e-17. The precision file matches the [original evidence](../9adn/README.md) byte for byte. The exchange archive quotes empty detail fields. The checker restores the original spelling and compares its [raw digest](376461.exchange.raw.sha256).

## Recheck

Run `python3 -B rust/reports/9aek/check.py` from the repository root. It reads only committed evidence and compares the complete old and new test lists. For a fresh PBS run use the [recorded requests](queue.tsv) and select [available resources](../../TESTING.md#queue-selection). The input jobs are [376070–376072](../9acl/README.md), [376111](../9acr/README.md) and [376230](../9adm/README.md). If the cluster has purged the job directories, rebuild those inputs first, verify their digests and supply the replacement job IDs. Keep new results separate.

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
