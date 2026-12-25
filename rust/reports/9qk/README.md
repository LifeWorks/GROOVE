# Agree before distributing rigid components

[349228](349228.log.txt) passed 62 space tests and repeated the
[93 rank frames](space.tsv) on 1, 2, 4, 8 and 16 MPI ranks.
The frames match [9oz](../9oz/space.tsv) byte for byte.
[349229](349229.log.txt) passed 910 serial tests and
[349230](349230.log.txt) passed 791 release tests. These sets overlap.

In `a81e8fc7` the [startup exchange](../../src/distributed/space/assemblies.rs)
for [#398](https://github.com/LifeWorks/GROOVE/issues/398) replaces
the root broadcast with a collective on the model, seed and grid.
A rank without the expected source contributes a rejection in that
same collective. Only the root supplies step, next ID and clock
metadata. Pose, partner, local ordering and encounter data still
go to the component owners. Seven disagreement cases now return
on both ranks of the test transport. [9ql](../9ql/README.md)
also checks failures during initial placement and import.
