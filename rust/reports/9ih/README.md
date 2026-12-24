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

The initial tests use a separate distributed sequence. They check
partition invariance, unique IDs and bond accounting. They do not
establish full serial trajectory identity or real MPI performance.

## Changing the grid

Job 333119 on `5f48a0f` passed four space tests and one serial kernel
test. In the latter, each imported state is cloned before a step with
the same region seed. Compare every byte of the resulting components
for two templates, two input times and eight seeds. The other controls
redistribute a linked state and a state with an unconsumed encounter
weight. They change the grid from four owners to two, one and four,
rebalancing the partitions before and after steps. Each old shard has
one reader. Check the member IDs and types independently of the new
spatial routing.

The CLI revision `a17acae` passed 757 serial tests in 333686. See the
[MPI runs](../9ii/README.md) for per-rank output and comparisons.
Job 334776 on `a08cb30` passed the initial four checks and stopped at
the third ATOM row of a new isolated-owner test
([#270](https://github.com/LifeWorks/GROOVE/issues/270)). Keep the
[diagnostic](334776.log.txt) alongside the corrected input.

Job [334852](334852.log.txt) on `d50e955` passed five space tests
and the serial comparison, now including all three hetTrimer template
tables. In the extra monomer case, two monomers merge on step one.
The counts for size 1 to 2 and size 1 to 1 are both two. The latter
counts the replaced slot in the serial scan and the remote spectator.
The run rebalances, saves and resumes across four, two, one and eight
owners. All four reports match an uninterrupted trajectory.

Job 335331 on `7f63454` includes immediate resume with a transposed
layout. All workers wait for the manifest publication result (#272).
The [two-region test](../9il/README.md) compares 8,192 independent
serial and spatial samples and exercises this restart on four ranks.
