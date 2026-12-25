# Native and serial cuts for every rod grouping

Solver `5441023428e7bd88e8bb483e5332a86516f4c889` and driver
`95789f1a8b5dc46505d1816cb4dffd23a1865ac7` used the [registered matrix](protocol.md).
[347391 and 347392](receipts.tsv) each exited 1. Preserve both complete
tables, [box](box.tsv) and [sphere](sphere.tsv), and the two original
comparison failures. The [summary](summary.tsv) splits the comparisons
by geometry and placement policy.

All 192 original parent imports, 576 native cuts and 576 SA1 imports
matched their controls. With advancing placement draws, all four ways
of grouping the files give the same physical state for every start.
The 96 histories match all 192 subsequent C++ returns.

Restoring the placement stream once per file gives 48 distinct placements
in the box and 36 in the sphere. In this diagnostic the Rust continuation
keeps the extra motion draws of an ongoing addition. The 316507 reader
receives no further addition. All 192 plain returns disagree. The first
difference is the generator at step 4 or 7 except for the sphere with
eight free A, seed 123 and one BCD file, where the count already differs
at step 4.

[#349](https://github.com/LifeWorks/GROOVE/issues/349) separates this
plain reload from the [actual additive restart](../9md/README.md).
Use the [reproduction commands](../../TESTING.md#implicit-surface-batches)
for the original comparison.
