# Independent source, sink and parent decisions on spatial owners

Solver `b2824c0` and driver `9ff80ec` ran seven models, three seeds and
ten layouts. PBS 317333 compared every selected coordinate and observation
to a separate Python calculation. [Results](population.tsv) include
replicated segments, changes from 4 ranks to 2 and 1 to 3, rebalancing
and the zero-update resume. The 3,906 frames include unsampled steps
with full counts.

- 24,252 source births, 6,264 parent births, 29,320 removals, 2,796
  switches and 2,942 retries at the walls. The maximum observed error
  across 61,683 sampled points is below 7.11 × 10⁻¹⁵ nm.
- The first trial during development of [#158](https://github.com/LifeWorks/GROOVE/issues/158)
  rejected a two-counter gather. The final code sends consecutive ID
  ranges to their assigned ranks and exchanges only two counts per
  direction in a doubling scan. 52,350 ordinary neighbor rounds across
  ranks, 42,125 outbound messages and zero all-gather calls. Checkpoint
  publication and optional load balancing have separate communication.
- The reader tracks created and removed IDs between samples. It handles
  empty frames and checks the trajectories and CIFs, including the sparse
  case and a source with mean above 32. The v4 decoder compares IDs,
  positions, allocation counts and signed observation sums across 1,407
  shards, including 387 empty ones and 748 negative counter entries.

317328 passed 616 serial checks, 317329 passed 17 partition checks with
93 MPI rows, 317330 passed 527 overlapping functional checks. 317331
repeated 16 capture runs and 317332 recovered the 105 collective rows.
317338 on `dc5ac7a` verified the original evidence. See the
[commands](../../TESTING.md#owner-population-edits) and
[ID allocation rules](../../mpi/README.md#distributed-population).
