# Wall competition before reflection

[342342](342342.log.txt) used `9fa9383e`, the
[driver](queue.tsv) at `9081b0a6` and unchanged 316507 reference.
Only 28 of [192 histories](wall.tsv) agree on counts, XYZ and generator.
All 192 native splits agree with Rust. At step 3, 28 imports and 184
returns agree with the uninterrupted Rust suffix. The import metric
can also fail when the C++ parent already differs at the cut.
[342347](342347.log.txt) reproduces both [9je](../9je/README.md)
tables over 96 centered histories. No center is on the wrong side
in either set of [wall frames](wall_steps.tsv).

In held entry with seed 1, separation 1.05 nm and 1 nm clearance,
the first Rust frame misses the interior bond. See
[#312](https://github.com/LifeWorks/GROOVE/issues/312) and the
[first revision](../9kk/README.md).
