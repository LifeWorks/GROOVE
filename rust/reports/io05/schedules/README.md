# Reading untracked histories without losing other tables

[Receipts](receipts.tsv) · [Original corpus](../performance/README.md) ·
[Reader](../../../src/bin/nerdss-data/transitions.rs) ·
[Tests](../../../tests/data/history.rs)

GROOVE and NERDSS retain a time, transition heading and lifetime heading
at every scheduled write with tracking disabled. [#18](https://github.com/LifeWorks/GROOVE/issues/18)
and [#528](https://github.com/LifeWorks/GROOVE/issues/528) document that
writer behavior. The raw outputs are valid inputs to the analyzer.

* [378405](../performance/378405.log.txt) failed on line 3 of the first
  segment. [#673](https://github.com/LifeWorks/GROOVE/issues/673) is
  addressed in bea7ef03. An implicit history returns empty lists for a
  complete disabled schedule. Explicit CLI statistics, missing requested
  types, incomplete headers, mixed schedules and decreasing times still
  error. [378406](378406.log.txt) checked 63 reader and three UX tests.
* [378407](378407.log.txt) reached data comparison. The first table has
  a single timestamp written as 0. The reference reported int64, the
  wrapper reported float64. 20408e36 preserves integer time tokens in
  [#674](https://github.com/LifeWorks/GROOVE/issues/674), including the
  distinction between a literal zero and a floating zero.
* [378408](378408.log.txt) executed the [same targeted comparison](check.body.sh)
  at 20408e36 and checked three short segments and both 1,001-frame series.
  Counts, times, compositions, sparse values, empty transitions and explicit
  type errors passed. [378409](378409.log.txt) passed 64 reader and three
  UX tests. The scheduler [held 378410](378410-before.json) after 21
  unsuccessful launch attempts on n045. No program ran. After ending
  the held job, [378411](378411.log.txt) ran the same revision on n048
  and checked empty, integer, decimal and exponent columns, both original
  tables, typed analysis and figures in a new offline environment.
* [378412](378412.log.txt) at 96a2a1af checked identical build inputs
  against 378408 and exercised both loaders on all 1,944 saved segments
  of PBS 374447. Every sparse table, copy-number table and empty history
  matched. Both produced this exact [summary CSV](combined.csv).
  Use the [performance driver](../../../pbs/io05_performance.pbs) with
  `VERIFY_DIRECTORY=1` for this untimed acceptance.

The original five-frame and two-type tests are [retained](../analysis/README.md).
An explicit request to compute a matrix from a disabled schedule is still
an error. No simulation or output format changed.
