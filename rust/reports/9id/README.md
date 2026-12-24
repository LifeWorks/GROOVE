# Free-state draws after a removal

[Issue #259](https://github.com/LifeWorks/GROOVE/issues/259) is covered
by `52d500199f6563496d109a08ed3c2b560709e23c`. In the
[fixture](../../tests/fixtures/point_types/remove_change.inp) B disappears
before two A sites undergo a 50% free change. In serial traversal the
former tail is first. The test draws from a copy of the saved random
state and compares both outcomes by original particle ID, including
cases in which exactly one site changes. It also compares the complete
next native snapshot after replay and checks ordinary ID order with
the serial option off.

330379 passed 749 serial checks, including this unit test. 330380 passed
646 functional checks with overlapping coverage. The
[job list](queue.tsv), [queue snapshots](scheduling/decisions.tsv)
and [terminal records](receipts.tsv) retain the actual revision and
resources. See [9ie](../9ie/README.md) for comparisons with stock files.
