# Cross-domain child placement in binding models

Solver `a2cae9f` with driver `ad409f0` ran [198 segments](birth.tsv)
in PBS 317347. Each of six cases uses seeds 1, 17 and 832 on eleven
layouts, including 4 to 3 ranks after step four, sparse trajectories,
shared observation names and changed worker counts. Totals include
repeated layouts and shared portions of trajectories.

- Across 3,510 steps including boundaries, a separate Python calculation
  verified 4,335 births from free parents, 4,497 from dimers and 5,558
  removals. It regenerated the entire sequence of wall and partner
  exclusions and checked each accepted creation position to 1e-10 nm.
- 1,954 directions hit walls. Of 2,622 retries against free partners,
  129 involved a lower-ID child proposed in the same step. The reference
  implements the simultaneous priority rule used by the spatial owners.
- The reader reproduced 2,750 associations and 2,091 breaks, including
  388 changes between sampled frames. The 1,332 v4 shards include 12,457
  encounter entries, of which 11,968 name a later-born partner and 5,039
  name such a partner on a different owner. Resuming with different
  partitions retained all observed trajectories and output counts.

317345 repeated the [independent models](population.tsv). After removing
only the rounds and message columns the table is identical to
[9du](../9du/population.tsv). A separate placement feasibility scan raised
the number of rank rounds from 52,350 to 62,166 and messages from 42,125 to
53,501. These are communication counts, not elapsed times. Recheck the
two counts if feasibility is folded into allocation.

317342 passed 620 serial checks, 317343 passed 21 partition checks
with 93 MPI rows and 317344 passed 531 overlapping functional checks.
317350 at `afb1d28` verified 9du, 9dv and 9dw against the original jobs.
See [commands](../../TESTING.md#parent-placement-with-binding) and the
[separate statistical comparison](../9dx/protocol.md).
