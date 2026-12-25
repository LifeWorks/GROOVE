# Conversion followed by a state-specific capture

[348028 to 348030](receipts.tsv) used the [registered placements](protocol.md)
with solver `2fa07d7e` and driver `6ee44b30`. The [check](check.py)
matches the three rows of [summary.tsv](summary.tsv). Each group has
54 starts, ten positive-time frames and all three declaration orders.
Both initial distances from AP2 are at least 1.001 nm under #377.
All 1,620 frames conserve the point and the labels. All native splits
and all Rust serial reimports agree.

At D = 1 and 25 nm²/µs, each group has 19 starts with attachment
and 54 exact copy, label, trajectory, generator, import and return
comparisons. At D = 0.001 there are 16 starts with attachment and
20 matching trajectories, 17 matching imports and 36 matching returns.
The original head tilts by up to 0.000123907 nm in 15 cases under
[#376](https://github.com/LifeWorks/GROOVE/issues/376). Another 20
step-two files are rejected for their mixed displacement counters
under [#378](https://github.com/LifeWorks/GROOVE/issues/378). Retain
these [slow results](slow.tsv) and compare [the fix](../9nr/README.md)
with this exact set. All comparisons use the stock 316507 binary.
