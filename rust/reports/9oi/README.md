# Free translations for paired slab owners

Solver `d5d933da` adds [SlabDiffusion](../../src/legacy_wire/diffusion.rs).
It draws a displacement per global group ID in sorted order. Molecules
and sites in that group move together. Record arrival order does not
determine which group consumes the next draw. Each rank keeps its own
stream when a primary migrates. A [paired call](../../src/legacy_wire/peers.rs)
sends that stream to the motion peer and restores the returned state.

[348253](ci/348253.log.txt) passed 874 serial tests.
[348254](ci/348254.log.txt) passed 762 functional tests. Coverage
overlaps. The new data case uses the step-20 pair and other groups,
an idle owner with ghosts, a frozen axis, reversed arrival order and
a restored GSL stream. [9oj](../9oj/README.md) and [9ok](../9ok/README.md)
compare C++ and Rust updates in one MPI communicator.
