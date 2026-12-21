# MPI contact selection and spherical addition

## Candidate order across ranks

Mode 4 with `--local-contacts` uses the mode 3 population pass and mode
2 probability calculation. For a slot with two or more eligible contacts
the writer previews the draws on a cloned stream. Each worker tests a
contiguous range and returns the first hit in that range. The writer
takes the earliest hit in the original order and consumes draws only
through that position. Cleared contacts still consume their draws.
Force-association and deferred evaluations use the serial scan.

316581 and 316582 found [#97](https://github.com/LifeWorks/GROOVE/issues/97).
The four-candidate case now uses three workers with ranges of 2, 1 and 1.
316587 had matching output directories but the last metrics line was split
by another rank's summary. [#99](https://github.com/LifeWorks/GROOVE/issues/99)
is addressed by using rank zero stderr for metrics.

316601 and 316602 at `725803e` compare 42 and 24 full output trees
against serial, including six shared four-candidate runs. The first
suite recorded 448 contests, 118 selections, 26 selections beyond the
first candidate and 29 contests using three workers. The second suite
reproduces all 162 population updates from 9by. The 108 contests there
are the same four-candidate controls. Additional collective rounds per
contested slot are a cost. Timing and scaling are still separate tasks.

## Adding soluble bodies to a sphere

`2e39e8c` reuses spherical initial placement and checks template spans
and binding distances as for fresh runs. 316585 and 316592 agree on
24 spherical additions, native splits and 48 serial comparisons with the
311745 spherical reference. Radii were 100 and 25 nm. All sampled centers
and sites remained inside the sphere. Five trajectories show binding to
new partners. Seed 1 with twelve copies per added type switches from D
to E. 316586 and 316593 reproduce the 9cb box table.

At `543853c`, 316588 reproduced the population mode 4 results. 316589
and 316591 match modes 3 and 2. 316590 passed 456 tests. 316594–316599
reproduce 9cc concurrent, 9ca state competition, 9bz transfer, 9bt
fiber modes, 9bu events and 9bp migration, and 9bm cluster results.
