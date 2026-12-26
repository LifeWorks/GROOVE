# Explicit states on the passage site

[367957](367957.log.txt) ran [72554024](queue.tsv). The focused
[transit test](../../tests/coupled/transit.rs) and the complete
coupled module passed with 348 passes, zero failures and 41 existing
ignores. In this test P is state 1 on A and state 2 on B. The first
particle enters B at step one and returns at step two. Both B sites
are written as absolute species 4 at step one. In the U control neither
particle changes identity through step ten. Native and self-contained
TX1 continuations agree on kinds, generator, final pose and counts.

[Source selection](../../src/compartment.rs) precedes the draw and
determines whether a site is eligible for the entrance reflection.
The [directed rule writer](../../src/legacy_binary.rs) pairs each
site base with the required label. The [live reader](../../src/legacy_assembly.rs)
can recover a nonzero product from its exact local state and label at
a positive cut on a channel with an enabled incoming direction, even
if C++ left its free species at the site base. See [9xy](../9xy/README.md)
for #479 and #480 and [9ya](../9ya/README.md) for the original files.
