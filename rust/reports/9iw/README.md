# Single-template turnover on spatial owners

[335833](335833.log.txt) ran solver `1de75e3` and driver `c5d4364`
on four slots. The [protocol](protocol.md) produced [60 segments](turnover.tsv)
and [310 NRAM4 cuts](turnover_components.tsv) in two geometries. The
[ten histories](summary.tsv) start from two bodies each. The peak
column counts updates 1–10, excluding the starting pair.

| Mode | Sites | Created | Retired | Final live | Box bonds formed / released | Sphere bonds formed / released |
|---|---:|---:|---:|---:|---:|---:|
| Extinction | 3 | 0 | 2 | 0 | 0 / 0 | 0 / 0 |
| Source only | 4 | 23 | 0 | 25 | 11 / 10 | 17 / 11 |
| Replacement | 5 | 23 | 21 | 4 | 0 / 0 | 0 / 0 |
| State filter | 6 | 23 | 13 | 12 | 3 / 3 | 3 / 3 |
| Shared label | 7 | 23 | 13 | 12 | 3 / 3 | 3 / 3 |

Each geometry reached the counts above. The reference keeps every pose.
Other paths use alternate steps and cut endpoints. Checkpoint components,
including orientation, state, order and prior encounters, match even
between samples. Distinct output periods change the input identity.
The independent source and sink checks use the same specified keyed
streams and start-of-step eligibility. The serial generator has a
different stream. These results establish layout and restart agreement
for the registered configurations. They do not measure ensemble agreement.

[335834](review/335834.log.txt) replayed each [saved three-rank example](state_box/restart-7/manifest)
from Git on one, two and four ranks. All 30 continuations matched seven
output categories and 90 component digests. The [review](check.py)
also checks the dense event ledgers against the checkpoint tables.

[335824](335824.log.txt) exposed the missing live-count receipt in the
test transport [#285](https://github.com/LifeWorks/GROOVE/issues/285).
[335826](335826.log.txt) passed 12 checks after the correction.
The subsequent [serial](335828.log.txt), [functional](335829.log.txt)
and [spatial](335830.log.txt) suites passed 773, 664 and 50 overlapping
checks, plus 93 [MPI frames](space.tsv). The two [9iv](../9iv/README.md)
tables and the rate table from [9iq](../9iq/README.md) were unchanged in
335831 and 335832. See the [job ledger](queue.tsv), [receipts](receipts.tsv)
and [reproduction commands](../../TESTING.md#spatial-rigid-turnover).
