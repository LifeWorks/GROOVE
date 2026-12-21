# Repeated additions to two-site assemblies

`013ea5f` adds new types to fixed soluble two-site bodies in a box.
Native v5 and v6 record the identity of each expanded model. Restore
applies only missing batches. Existing event counters, clocks, free-site
order, bonds and pending encounters stay with the parent. Clocks for new
types start at addition. An integration test also inserts the second batch
after further simulation and checks an existing bond.

316576 at `3b01094` added D then E after step one. Each type contributes
one or twelve copies. The three regimes keep bonds, rapidly dissociate
them or switch A from U to P. C and B require U in the switching case.
D and E require P. Four traces show capture of D or E. Seed 123 in the
switching case with twelve copies switches from B to E.

All 24 native splits at step four agree byte for byte. All 48 serial
comparisons agree on counts, final coordinates and numbered random
states. Rust placed the new particles in both directions. These results
do not compare the C++ add-file placement algorithm. The first driver
in 316572 confused the saved frame with a duplicate terminal sample.
316573 passed 456 tests. 316574 and 316575 reproduced the 9bw and 9ca
tables byte for byte.
