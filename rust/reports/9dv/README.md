# Removals on free sites and during release

PBS 317339 used solver `a8ec3a8` and driver `13b26fe`. The [231
segments](death.tsv) exercise removal of the lower or higher endpoint,
stateful competition, signed shared labels and a high-radius neighbor
that cancels a pending release after changing state. The counts include
repeated runs and overlapping continuations.

- Over 4,095 step records, the verifier regenerated free and coupled
  draws using channels 5 and 4. It checked 114 free removals and 276
  coupled removals, including 150 lower and 126 higher IDs.
- 531 release attempts reverted. The original dimer, both IDs and
  the cumulative observable survived every canceled attempt.
- 558 associations include 273 across ranks. The 537 breaks include
  events whose endpoint disappears in that same step. The dense and
  sparse versions agree despite 281 changes between saved poses.
- The verifier decoded 1,596 v4 shards and 439 negative contributions.
  The one-step checkpoint includes bound pairs on three ranks before
  continuing on four. These inputs did not retain pending encounter
  histories in the selected shards.

317335 passed 618 serial checks, 317336 passed 19 partition checks
and 93 MPI rows, 317337 passed 529 overlapping functional checks.
317341 on `741f3dd` verified the archive against the original files.
See [commands](../../TESTING.md#owner-removal-during-release).
