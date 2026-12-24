# Rigid contact regions

The first two checks use the in-process Exchange transport on PBS.
The source and actual queue are in [queue.tsv](queue.tsv). See
[receipts.tsv](receipts.tsv) and the [queue decisions](scheduling/decisions.tsv).

* `36a97c6` adds a cell sweep and transitive minimum propagation. The
  same touching chain crosses 1, 2, 8 and 16 cells. The test reverses
  presentation order, uses an empty exchange, includes a second bound
  on one owner and keeps a nearby off-axis sphere separate.
* `6e55aad` evaluates each region with the serial bulk site kernel.
  Job 332403 passed three focused tests, including the chain above.
  Two-site homoTrimer and hexamer poses use the recorded seed 123 for
  placement and four simulation seeds. Compare 1 and 4 owners at
  every step and import a bound serial step on 1 and 2 owners. A
  second case compares isolated components on 1 and 8 owners.

A region uses the lowest stable member ID. Its initial MT19937 seed is
the low 32 bits of the first word from the point SplitMix64 stream
indexed by seed, absolute starting step, region ID, zero and channel
`0x7269676964`. An exchange sends complete components in ID order with
rotated offsets, occupancy order, states, ordered bonds and encounter
weights. The owner reconstructs the previous channel. After proposing
rigid moves, check the old and proposed volumes for new edges. Merge
touching regions and replay from the original components until no
cross-region conflict remains. Return each linked component to the
cell containing its lowest member. Empty owners follow the same
communication rounds. A connected dense population can still place
most work on one owner.

The three tests use a separate distributed sequence. They check
partition invariance, unique IDs and bond accounting. They do not
establish full serial trajectory identity or real MPI performance.
Track MPI, shard restart across changes of rank count, observables
and competing multi-site geometries separately.
