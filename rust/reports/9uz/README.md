# New binding products during rigid turnover

Commit `5693d2cb` extends [fixed binding edits](../9uu/README.md)
to soluble assemblies with ongoing creation and removal. It reuses
the existing population compiler on an unchanged template list.
A new product uses the next available index. No new placement, clock
advance or template insertion boundary occurs on the edit.

Both geometries keep the same surviving particles and original
AB bond after losses of C. Separate AC and CB additions with a
zero-step cut give the same native and tagged continuation outputs
as a joint addition. A new homomer binding on a four-site template
also preserves the original sampling order relative to a fresh model.

[Serial CI](362188.log.txt) passed 951 tests and the [release
suite](362189.log.txt) passed 830. See [launches](queue.tsv) and
[receipts](receipts.tsv).
