# Compartment reaction order with the ordinary sphere retained

[342999](wall.tsv) at `dcff5a6f` agrees with 316507 on counts,
names and generator states in 192 of 192 fresh histories. 189 agree
on printed XYZ. Retain three last-place differences of at most
0.000001 nm, at steps 3, 8 and 6. At step 3 all three restart
directions agree in all 192 terminal comparisons. [343000](groups.tsv)
retains both 9je tables for 96 centered histories. [343001](343001.log.txt)
passes 805 serial cases and [343002](343002.log.txt) passes 695
functional cases. Their coverage overlaps. They include the original
default and serial sphere, cube and compartment fixtures. This resolves
the scope regression of [#315](https://github.com/LifeWorks/GROOVE/issues/315).

[343086](review/trace.tsv) reproduces the corrected visitor trace.
[343451](archive/summary.tsv) at `73f52284` checks all five
revisions of the 192 histories, 2,112 frames per engine per revision,
all six centers and changes by body. On this revision there are
385 entries, 192 exits, 62 steps with both directions, 97 steps
with more than one transfer in the same direction and 167 steps
with a transfer and at least one new bond. No center is on the
wrong side. The count of protrusions measures individual arm tips
in each Rust frame, including the initial placement. See
[all internal restart steps](../9kp/README.md) for the distinct
handoff issue. Retain #87 and #167 separately.
