# Multiple state requirements on rigid assemblies

Solver `632e036` checks every declared auxiliary state on each endpoint.
It compares requirements by site, keeps the declaration order for serial
exchange and tests the occupancy of each site when selecting free switches.
[#162](https://github.com/LifeWorks/GROOVE/issues/162) tracks the free
switch that enables binding at a different site in the same step.

PBS 317418 used driver `69d9090` and the 316507 serial control from
[9bt](../9bt/README.md). The [108 cases](wide_states.tsv) cover three,
four or seven sites, nine choices of gates and kinetics and four seeds.
Each trajectory uses two bodies and ten steps in a reflecting box. Both
ends can require spectator states in opposite declaration orders.

All 108 comparisons matched the species labels, counts, coordinates and
random streams. Each test resumes from the first step in native format
and in both directions of serial exchange. All 324 continuations passed.
Of the 108 runs, 45 bind at least once. The traces show 123 associations,
102 releases and 48 changes at the spectator site. Six fast-switch runs
bind at step one. The slow switch runs activate but never bind in ten
steps. Neither set establishes long-time kinetics.

317413 passed 632 serial checks. 317414 passed 543 overlapping functional
checks. 317415 and 317417 reproduced both 24-row two-site tables from
9bt. 317419 at `b84a094` checked the original files and reference identity.
See [commands](../../TESTING.md#rigid-bodies-with-multiple-state-conditions).
