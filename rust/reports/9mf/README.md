# End diagnostic motion at an explicit reload boundary

[9mc](../9mc/README.md) compared an ongoing additive run with a
plain C++ continuation. The additive run consumes an extra variate
before propagation on each step and proposes an initial carrier move.
The plain reader does neither. This explains
[#349](https://github.com/LifeWorks/GROOVE/issues/349).

Solver `b3075d2320eaf6759285ddfbd5be67446a2a381b` adds
`Simulation::finish_serial_add` and the CLI flag
`--finish-serial-add`. Supply the same input and file sequence.
The placement option identifies the source. Existing geometry,
the generator, links and counters survive. A pending contact retains
the corresponding rate table, including when it was written before
the first addition. Later outputs use the ordinary model identity.

[347423, 347426 and 347427](receipts.tsv) passed 42 focused, 849
serial and 738 release checks, with overlap. Driver
`94929ec4fbad7412a9ac04058ed947c138d11d1c` followed the
[protocol](protocol.md). Both [347424 and 347425](review/receipts.tsv)
passed. The [box](review/box.tsv) and [sphere](review/sphere.tsv)
tables extend the original 192 histories by 96 full-width cases.
Earlier placements, states and file digests are unchanged.

The [summary](summary.tsv) verifies 288 original parent imports,
864 native and 864 SA1 comparisons. All 576 plain returns match.
On each of 384 changes of mode the SA1 import reproduces the new
continuation and a second native split without placement flags
reproduces its final bytes. Under both diagnostics the spherical
controls have equal states and distinct writer identities.
See [reproduction](../../TESTING.md#ending-a-serial-placement-comparison).
