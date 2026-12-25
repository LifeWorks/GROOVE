# C++ additions from a common step-three input

Use the [registered cases](protocol.md) and the [saved inputs](../9me/reference).
The 316507 reader restores the full box interval under #4. The historical
311745 reader places each new center at x = 0 in a box. Both restore
the random stream after placement, and an addition has an extra carrier
proposal. These are distinct from a plain restart.

[347396 and 347397](receipts.tsv) expose an incorrect first XYZ count in
both the [box](box.xyz.txt) and [sphere](sphere.xyz.txt). Each frame says
nine and has six rows. Keep [#350](https://github.com/LifeWorks/GROOVE/issues/350)
separate from comparisons of the printed coordinates. In the diagnostic
the next iteration header delimits the frame. Each table retains the
declared and actual counts. The historical reader repeats the difference
on later frames as well.

[347400 and 347401](review/receipts.tsv) compared 48 original starts
per geometry against two Rust policies. The [box](review/box.tsv)
and [sphere](review/sphere.tsv) tables repeat each original attempt
twice. All 48 single-type launches across both readers emitted results.
Among 48 three-type attempts, 15 emitted complete results. Keep
[the remaining 33](https://github.com/LifeWorks/GROOVE/issues/352)
as unavailable in subsequent tests.

Historical placement matches the available historical trajectories and
all their active generator words. Applied to the current reader, it
matches 0/24 box and 17/24 sphere cases including unavailable attempts.
Both jobs exited 1. The separate [full-width replay](../9me/protocol.md)
uses the exact available records. For reproduction see
[the commands](../../TESTING.md#implicit-surface-batches).
