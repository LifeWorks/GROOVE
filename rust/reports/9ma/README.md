# Distributed catalyst insertion with scheduled output

Solver `bccb329dc0de6a2f56976e3cf859b47e8b464694` inherits the parent's
transition period while accepting an explicit override. Driver
`7c6e5379f207e77df80c051fef28f05f47572e9f` follows the
[predeclared matrix](../9lz/protocol.md). The two successful jobs retain
the complete [first attempt](../9lz/README.md) as their initial rows.
See [#347](https://github.com/LifeWorks/GROOVE/issues/347) and
[replay commands](../../TESTING.md#distributed-catalyst-insertion).

[347372, 347373 and 347375](receipts.tsv) passed 15 focused tests,
839 serial checks and 728 release checks. These sets overlap. The
tests include both carrier geometries, serial imports, native restarts
and replacement periods.

[347374 and 347376](review/receipts.tsv) each completed 30 histories.
The slow and disabled intervals use five initial states, three label
assignments and one or two batches. Check [slow](review/slow.tsv)
and [stop](review/stop.tsv) against their [slow](review/slow_steps.tsv)
and [stop](review/stop_steps.tsv) observations with [check.py](check.py).

All 240 complete comparisons agree across eight merged outputs.
The 60 step-five restarts match their uninterrupted suffixes. Each
immediate insertion kept the old values and initialized new labels
to zero. Each empty rank still participated in the run. The
[summary](summary.tsv) counts 810 segments, 3,390 observations and
1,284 empty rank observations. Event totals use the two four-rank
continuations per history, excluding controls and suffix replays.
Of 252 associations, 108 crossed rank boundaries. Neither of these
continuations migrated a linked complex. For that case see
[9lv](../9lv/README.md).
