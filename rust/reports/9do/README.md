# Merging owner logs with sparse trajectories

PBS 317288 at `1941a88` ran each of the 96 [9dn segments](../9dn/README.md)
twice, changing only trajWrite from one to seven. The full run produced
2,328 trajectory frames across the segments. With 456 sampled frames the
same 2,599 changes were reconstructed. 2,203 occurred between saved
frames. [Checksums](sparse.tsv) include the merged sparse frames and
change logs for each pair of runs.

The checker compares the public reader to changes reconstructed from
every step of the full trajectory. Both runs have identical rank logs
and per-step event counts. Each sparse frame equals the matching full
frame. The reader replays bonds from the segment's initial state and
checks totals even on steps without particle output. The previous owner
is checked where that frame was saved. Owner assignment for intermediate
steps is tested separately by the full trajectories.

PBS 317289 passed 607 serial tests, 317290 passed 518 overlapping functional
tests and 317291 repeated the original shard and exchange comparison.
317292 verified the per-rank pairs, four 9dn result tables and archived
digests at `1b50d5e`. See [commands](../../TESTING.md#sparse-owner-changes)
and [usage](../../DOWNSTREAM.md#merging-bond-changes).
