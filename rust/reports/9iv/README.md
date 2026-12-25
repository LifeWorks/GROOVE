# Spatial rigid additions between rate edits

[The protocol](protocol.md) uses three parent species and two new
templates. `fdca4d1` first passed ten focused cases in 335808.
`e04894b` adds a conflict where two old c sites touch the same new q
site. 335809 verified both saved poses and a single redraw of the later
ID. The 11 focused, 771 serial, 662 functional and 49 spatial tests
overlap. 335813 also has 93 MPI frames. The 90 rate, 35 ordinary and
five replay segments from 335814–335816 match [9iq](../9iq/README.md)
byte for byte.

[335819](335819.log.txt) used the same solver and driver `aecfc2f`.
It compared [64 segments](rigid_additions.tsv) and [224 checkpoints](rigid_components.tsv)
on one to four ranks, including two Rayon threads on two ranks. The
[summary](summary.tsv) covers 20 full interval pairs and four tails.
The two-site parents retain two encounter records each at the first
rate change. Both wider parents start the edits with A0 bound to B1.

| Geometry | D / E sites | Bonds involving D or E after immediate addition | After adding E at step 4 |
|---|---|---:|---:|
| Box | 2 / 2 | 39 | 27 |
| Sphere | 2 / 2 | 36 | 14 |
| Box | 4 / 7 | 27 | 20 |
| Sphere | 4 / 7 | 24 | 19 |

The immediate case covers steps 2–10 and the delayed case covers
5–10. These are different physical schedules. Compare layouts within
a schedule. The digest for each component includes the ordered members,
orientations, state and site visit order, transition clocks, edges and
encounter data. Particle counts grow from 3 to 19 to 31. Both additions
use distributed trial placement and keep previously accepted poses.
Ordinary physical steps use separate random streams from placement.

## Replaying the archived cuts

* [335818](335818.log.txt) stopped at step 5 on a clock assertion
  [#283](https://github.com/LifeWorks/GROOVE/issues/283). A0 retained its
  older component clocks when D7 joined. Verify the insertion time when
  a member first appears and each template's own lower time limit after
  merging. The stored [checkpoint](335818/restart-5/manifest) and
  particle frames match 335819 exactly.
* [335821](review/335821.log.txt) inferred the input type from the PBS
  directory name when reading a differently named Git directory
  [#284](https://github.com/LifeWorks/GROOVE/issues/284). The checker
  now takes an explicit layout argument. [335822](review/335822.log.txt)
  reconstructed all four inputs from the recorded hashes and reran the
  three-rank step-4 cuts on one, two and four ranks. All twelve tails,
  seven merged outputs per tail and 72 component digests agree.

See [the PBS commands](../../TESTING.md#spatial-rigid-template-additions)
and [the CLI](../../mpi/README.md#adding-soluble-rigid-templates).
Keep these spatial results separate from serial MT19937 equivalence.
