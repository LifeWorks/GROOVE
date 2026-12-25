# Disentangling mixed displacement, tilt and side contacts

[348040](348040.log.txt) repeated [9nr](../9nr/README.md) on
`ae2e2cc3` with driver `3f2a2c42`. At step two the 20 affected
[original saves](stock_counters.tsv) contained 35 mixed displacement
rejections in total. Every full set of eight counters survived import,
immediate serial export and a second native save. All 20 affected
saves used v51. The 19 remaining readable saves used v19. Keep the
15 original tilt rejections and all subsequent differences.

[348041](348041.log.txt) used a [temporary modification](../../pbs/anchor_reference.py)
to the [C++ build](build.log.txt.gz) only. For a mixed approach use
the membrane partner to orient the pair. The unchanged comparison
chooses the slower partner by the sum of its diffusion coefficients.
Here AP2 has sum 0.003 and the point has sum 2 nm²/µs. The [diagnostic](preferred_anchors.tsv)
removes all 15 tilts and raises matching copies, labels, XYZ, imports
and returns to 36 of 54 each. This explains the additional discrepancy
at P, seed 832, north, where the original records a displacement
rejection and Rust binds. All 54 diagnostic imports were readable.

[check.py](check.py) separates [#379](https://github.com/LifeWorks/GROOVE/issues/379).
The remaining 18 starts have a step-one free sy–ap separation below
one nm in both C++ builds. They are the five near starts at seed
17 and the south start at seed 832 in each declaration order.
All corresponding Rust distances remain above one nm. At seed 17,
P, upward, the two distances are 0.632214719 and 1.001074748 nm.
The point is already P in C++ and remains U in Rust. Keep the
[stock distances](stock_gaps.tsv) and [diagnostic distances](preferred_gaps.tsv)
independently. No standard reference or production geometry changed.
