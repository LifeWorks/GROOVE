# Ordered point additions on spatial owners

Solver `a255e9a` restores the model present when the distributed checkpoint
was written. It replays the requested suffix, preserves rate provenance
and places added points against the current domain. NRDM6 records the ID
at the start of each batch. Population events may occupy IDs between
batches. Repartitioning and later appends preserve those gaps. For
[#159](https://github.com/LifeWorks/GROOVE/issues/159) the reader retires
inactive reverse encounters before sending the restored groups to their
owners. The regression includes an immediate save.

PBS 317399 used driver `510b9a0` and four seeds, four models and 18
continuations per combination. The [288 segments](additions.tsv) include
batches of 19 and 12, both with and without intervening motion. Python
reconstructs the placement draws, conflict decisions and ID ranges.
Counts include repeated prefixes, layouts and zero-step checkpoints.

| Measurement | Count |
|---|---:|
| Time points | 1,392 |
| Added points | 2,480 |
| Placement retries | 345 |
| Conflicts with earlier free points, earlier bound points, simultaneous candidates | 169, 68, 142 |
| Births and deaths across the dynamic segments | 268, 256 |
| State changes, associations and dissociations | 62, 485, 227 |
| Shards and stored encounters | 3,184, 81,545 |
| Encounters with a source rule | 80 |
| Checkpoints carrying previous rates | 112 |

Conflict categories overlap. Of the stored encounters, 80,986 have an
endpoint in or beyond the first new block, including subsequent births.
Trajectories, counts, observables and changes agree for equivalent layouts
and split saves. This covers supported single-site bulk point additions.

317385 passed 625 serial checks, 317386 passed 26 spatial checks and
93 MPI rows, and 317387 passed 536 overlapping functional checks.
317388 and 317389 reproduced 198 birth and 360 rate segments from
[9dw](../9dw/README.md) and [9dz](../9dz/README.md). 317408 at
`2c679d0` checked the source files. See [commands](../../TESTING.md#ordered-additions-and-contact-retirement).
