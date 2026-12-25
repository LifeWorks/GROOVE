# Adding state reactions to existing rigid bodies

The solver at `eab9b028` accepts new one-way state changes on a
previously declared site as part of a rigid batch. The combined compiler
rejects competing changes across files. The original model stays
unchanged until the requested cut. A return to the first state starts
its counter at the original template count if it declares the label first.
See the [protocol](protocol.md) and [tests](../../tests/rigid_rates.rs).

| Solver | PBS evidence | Result |
|---|---|---|
| eab9b028 | [346816](346816.log.txt) | 24 tests pass |
| eab9b028 | [346819 and 346820](bridge/receipts.tsv) | 77 rows per spelling before the first failed sphere |
| 4df0e4a8 | [346824](before/346824.log.txt) | 24 pass, the new test fails at step eight |
| 6ec144a9 | [346826, 346831 and 346832](receipts.tsv) | 25 rate, 814 serial and 704 functional tests pass |
| 6ec144a9 | [346827 and 346828](review/receipts.tsv) | All sites now match the counters, three cases per spelling differ on both C++ returns |
| 4fc32778 | [346837 to 346839](replay/receipts.tsv) | 25 rate tests and the 96 cases per spelling pass |

The sphere with a P gate at seed 17 exposes two separate changes.

* [#328](https://github.com/LifeWorks/GROOVE/issues/328) kept the
  reverse count but reset the site during a motion retry. Compare the
  [counts](bridge/compact/copy_numbers_time.csv) and
  [events](bridge/compact/observables_time.csv) at 2.4 µs. A retry now
  restores only the center and orientation. This also applies to the
  two surface sweeps. A failed whole step still discards the trial.
* [#329](https://github.com/LifeWorks/GROOVE/issues/329) then moved the
  switched monomer a second time. Its motion had already been consumed.
  Keep it eligible for binding but redraw only the incoming competitor
  in a collision. Another member of a linked group can still propose a
  move. The [intermediate](review/compact/copy_numbers_time.csv) and
  [final counts](replay/compact/copy_numbers_time.csv) agree through
  step eight. Now E binds at step nine and A converts at step ten, as
  in both [original](replay/compact/initial_copy_numbers_time.csv) and
  [later](replay/compact/later_copy_numbers_time.csv) C++ returns.

The three changed rows correspond to three declaration positions. The
other 93 rows are identical across the last two solvers. The [short
form](replay/compact.tsv) and [full form](replay/full.tsv) agree byte for
byte. Each covers 480 native cuts, 384 serial cuts, 96 original imports
and 192 returns. The [summary](summary.tsv) reports 30 releases to P
from the old partners and 30 from the new ones. See [9lb](../9lb/README.md)
for the MPI controls. Recheck with `python3 -B rust/reports/9la/check.py`.
