# P8–P10 · Distributed dimer rotation

Centered, single-site bulk points can now form dimers with isotropic
rotational diffusion. The current owner combines the member drags,
draws translation and three angles for the whole body and reflects
the rotated centers together. The two centers preserve the bond
direction through ownership changes and checkpoint shards. An
immobile rotational axis on either member locks that axis for both.
The [P11 ensemble](../9fb/README.md) tests equal masses separately.

PBS 317854 and 317855 on solver
`11796d3f05f30279119c2e6853ab96050db7b703` passed 685 serial checks
and 594 functional checks. The suites overlap. The new transport test
compares all groups over 17 frames at one, two and four owners.

## Exact controls

PBS 317856–317858 ran on
`3ddcdf92a0d1071c76ab551919072c9d72687f08`. Each contributes 132
segments and 3,396 frames. The [previous three-rule input](../9dj/README.md)
replayed byte for byte in 317858. The other two jobs set A and R
masses to 1 and 3, A rotational diffusion to 0.8 rad²/µs and R to
either 0.1 or zero. Both jobs used the same four seeds, three rule sets
and eleven launch configurations with balancing and restarts.
These are overlapping trajectory checks. The counts include repeated
layouts, reversed rule ordering and continuations.

| Observation | [Both turn](both.tsv) | [Only A turns](one.tsv) |
| --- | ---: | ---: |
| A–A rotating steps | 3,180 | 3,180 |
| A–R rotating steps | 3,749 | 0 |
| A–R translation with fixed direction | 0 | 3,749 |
| Wall reflections | 51 | 51 |
| Retained dimer owner changes | 775 | 785 |
| Cross-domain formation followed by transfer and release | 91 | 93 |
| Contact histories decoded | 113 | 113 |

The [independent reconstruction](../../pbs/domain_rotation.py) uses
scalar rotations about x, y and z and reflection of the mass center
between the two limiting endpoints. The largest distance error was
3.973e−15 nm or less on every moving endpoint. The raw [both](both-motion.tsv)
and [one](one-motion.tsv) summaries separate transfers of existing bonds
from the event log's migrations, which also count newly formed bonds
and exclude repartitioning. The uninterrupted four-rank x/y layout
alone includes 20 complete cycles per job. All releases preserve the
last endpoint positions. No rejected release occurred in this fixture.

PBS 317860 replayed the original outputs and checked all 396 segments
and their archived tables. See [the commands](../../TESTING.md#distributed-dimer-rotation).
