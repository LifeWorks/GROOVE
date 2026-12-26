# Correct the serial contact costs before final acceptance

[373153](373153.log.txt) and [373222](373222.log.txt) used n049, the [registered pair and rigid inputs](../9abi/protocol.md) and the [phase probe](../../pbs/contact_cost.pbs). Both compare **every output file** directly to the first measured Rust run of [373062](../9abi/README.md). The [two](before.zip) [archives](after.zip) contain the exact instrumentation and raw log lines. The [receipts](receipts.tsv) and [job inputs](queue.tsv) distinguish the tested commits. These diagnostics include nested phases and extra timestamps. They must not replace the independent speed measurements.

| Inclusive phase | [ee7c9557 ms](before.tsv) | [7a1c86ea ms](after.tsv) |
|---|---:|---:|
| 1,999 point steps | 10337.636 | 2923.239 |
| 3,998 point queries | 8807.131 | 1410.483 |
| 999 rigid steps | 8316.152 | 5258.800 |
| 2,067 rigid queries | 3613.887 | 1658.479 |
| 999 rigid candidate passes including queries | 4799.895 | 2251.220 |

* [#564](https://github.com/LifeWorks/GROOVE/issues/564). Sparse reversible binding paid for 27 dictionary probes per site twice per advance. Most probes returned no contacts. [CellList](../../src/spatial.rs) uses one set of linked indices per query. Bucket membership alone never qualifies a pair. Require exact lattice cells and prior indices, retain original traversal order, reject separations beyond the radius on any axis, then apply the original Euclidean test. The same read-only index supplies disjoint worker ranges.
* [#565](https://github.com/LifeWorks/GROOVE/issues/565). Rigid assemblies paid for the same query and repeatedly recovered cells, slots and site ranks during sorting. [Serial ordering](../../src/serial_order.rs) now computes the stable keys once per contact per pass. The complete search still visits the [cross-layer pair](../9abl/README.md).
* All nine [focused tests](373222.log.txt) passed. They include exact comparisons against streaming enumeration, a deliberately shared bucket, skipped-prefix visits, worker order and independent pair distances. All 12 [point files before](before-pair.sha256) and [after](after-pair.sha256) agree, as do all 13 [rigid files before](before-rigid.sha256) and [after](after-rigid.sha256), including restart, RNG and transitions. Results apply to these two real inputs.
