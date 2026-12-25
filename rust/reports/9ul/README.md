# Owner histories for new resident passages

PBS 361032 passed all [234 segments](segments.tsv) in the
[protocol](protocol.md) with solver `c558c653` and driver `cb0dbb7e`.
Compare one rank with altered grids, empty edits in time, the
step-eight continuation and owner changes. The driver matched
the per-rank transfer events to each slot and the region of its
center, then compared nine merged outputs for matching intervals.
The two occupied placements formed two bonds and released both.

The [205 transfer rows](transfers.tsv) include repeated segments.
The 18 distinct one-rank paths have 66 prior-route transfers and
ten changes of the original I slot, five before the pause and five
after reopening. Slot 3 never crossed at seed 123. See the
[additional seeds](../9um/protocol.md). The following command
also checks the [9uk](../9uk/README.md) paths and counts only
distinct intervals. I and O in the headings identify original slots.

```sh
python3 -B rust/reports/9ul/check.py | diff -u rust/reports/9ul/summary.tsv -
```

[Queue](queue.tsv) and [receipts](receipts.tsv) retain the resources and result.
