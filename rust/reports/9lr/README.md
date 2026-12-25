# First concurrent surface controls

[347175 and 347176](receipts.tsv) at `7a43552e`, driver `5675d7a8`,
passed the first nine independent-point cases per schedule. Both
points converted in the first step. All 18 C++ imports and 36 returns
agreed. The [slow](slow_steps.tsv) and [stop](stop_steps.tsv) rows
retain both labels over time.

Both runs stopped on the same first competing case. The [start](contest.txt)
at seed 123 places two active tips next to a single plane point.
The [step-one failure](parent.log.txt) under
[#343](https://github.com/LifeWorks/GROOVE/issues/343)
arises before any rate edits. Preserve both partial tables and
the [original protocol](protocol.md). The remaining 45 cases per
schedule were absent in these two jobs.
