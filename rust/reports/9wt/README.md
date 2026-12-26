# Continue the stock parked surface

[366132](366132.log.txt) at `fc037a21` passed the exact
[park, drain and reopen check](../../tests/surface_add.rs) and all
42 tests in that module including the targeted check. The archive
records four existing anchors and four previous associations even
though the current rate is zero. The new path validates a disabled
contact using the recorded particle, site, height, geometry and
bond accounting. It cannot infer the old on-rate. A complete input
still uses its own rate history.

At the archived fourth step the inputless import and the explicit
model were both given the same drain edit and generator. Four releases
occur at step 5. The trajectories, copy numbers and association logs
match the original staged continuation through step 7. The initial
[rejection](../9wr/366128.log.txt) and [compile error](../9ws/366130.log.txt)
remain recorded. See [launch](queue.tsv) and [receipt](receipts.tsv).
