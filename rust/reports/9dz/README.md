# Distributed restarts with schedule and rate edits

Solver `705f627` accepts restart schedules and ordered reversible point
rate files on the spatial owners. An immediate save after an edit
preserves the original rates for pending encounter survival, even if
several edits precede the next motion. A disabled reverse direction
retires its encounters. Signed label counts, bonds and sparse IDs
continue across a rank change.

PBS 317369 at driver `e13483e` ran the [original 270 segments](rates.tsv)
for three seeds. This exercised disabling the reverse direction, but the
initial high-state controls did not switch. Driver `c9cbf87` added seed 5
to cover both directions at the first step. The [360 segments](extended.tsv)
in 317384 include the original 270 unchanged. Counts below include repeated
layouts and common prefixes. These are deterministic engineering checks.

| Measurement | Total |
|---|---:|
| Time points including boundaries | 3,060 |
| Decoded v1 to v5 shards | 6,940 |
| Stored encounters | 2,054 |
| Encounters from an earlier rate table | 64 |
| Encounters with a prior contact direction | 21 |
| Retired reverse histories | 8 |
| Weight updates using previous survival | 1,928 |

The independent Python calculation uses the previous probability and
the new density ratio. Maximum absolute error in a weight was
6.67 × 10⁻¹⁵ or less. Checks cover 57 bonds, 81 breaks, 18 state changes,
74 births and 95 removals. The segments include no-motion saves, rate
reversions before motion, intrinsic to macroscopic conversion and an
extended schedule. The reverse input switched twice in the expanded set.

317362 passed 622 serial checks, 317363 passed 23 partition checks
and 93 MPI rows, and 317364 passed 533 overlapping functional checks.
317365 repeated 16 capture runs and 317366 verified the 105 collective
summaries. 317396 at `7bc090a` verified the archive and [9dy](../9dy/README.md).
See [commands](../../TESTING.md#distributed-schedule-and-rate-edits).
