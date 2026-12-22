# Axial point additions

At `f4b0f2e629ab3d63f92724bd2ee4f485a1b0cd28` the native and
distributed paths place appended axial points on the central line.
An independent-line parent retains its original y and z and its
mode across each eligible prefix. 318032 and 318033 passed 703
and 608 checks. 318034 reproduced all 352 [9fg](../9fg/tracks.tsv)
segments, including the 32 track changes.

## Distributed edits

At e5cecf6 both sets use two old points, batches of 11 and 6 and
three changes of rate. The near-y and near-z variants offset the
parent line by 0.125 nm. Distinct axial lines do not bind. Each
path compares counts, changes, observations, coordinates and
surviving encounter histories across one to four ranks.

| Job | Segments | Proposed additions accepted | Collision retries | Pairs skipped on separate tracks | Mixed bonds over all frames |
| --- | ---: | ---: | ---: | ---: | ---: |
| [318035](axial.tsv) | 288 | 1,360 | 545 | 152 | 0 |
| [318036](axial_bulk.tsv) | 288 | 1,360 | 188 | 28 | 1,128 |

The two sets include 6,368 rank shards. At seven fixed-step edits per
variant and seed they retain 101 and 155 encounter histories, respectively.

## Serial exchange

In 318037–318039 at 3311489 the original C++ executable reported
`Cannot fit complex 1 into simulation volume` for the contact at
±1 nm in a 128 × 8 × 8 nm box ([#214](https://github.com/LifeWorks/GROOVE/issues/214)).
These cases remain unresolved. At 8d803b7 the driver increased
only the y dimension to 16 nm. Both mixed directions passed in
318041 and 318042. The [initial axial control](first.tsv) in 318040
matched all native splits and parent imports. Eight of 16 returns
matched C++.

[#215](https://github.com/LifeWorks/GROOVE/issues/215) distinguishes
the serial grid width of 10.485281 nm from the physical search range
of 13.313708 nm. With seed 7 in the history case, points 10 and 21
start step 4 separated by 12.015305 nm. There are 12 serial cells
along x. The old 9 cells gave an extra candidate. Serial ordering
now uses the three-axis mean mobility, including fixed axes. The
default search continues to include the full physical range.

The [grid comparison](grid.tsv) records two times. First change is
between the two Rust versions starting from the same added positions.
First return compares the old solver with C++ using that solver's
own step 3 checkpoint. Zero means agreement through step 10. For
history seeds 1, 2 and 7 the old return differs at steps 8, 5 and 4.
The release case differs at step 7 for seed 123. Both orders agree
on these times. [#216](https://github.com/LifeWorks/GROOVE/issues/216)
records the original mismatched-parent assertion in 318070 at 1e9ae88.
318071 at 3f26796 rebuilds the comparisons with matched parents.

At `33f5fd7a1970a67bd4453d11c530144909cb109c`, [318044](fixed.tsv),
[318045](axial_first.tsv) and [318046](bulk_first.tsv) passed all 48.
318047 reproduced the [9fn mixed table](../9fn/fixed.tsv). Across
64 cases there are [256 edit checkpoints](prefixes.tsv) and 1,024
random state comparisons. 318048 and 318049 passed 705 and 608
checks with some overlap. [318050](many.tsv), [318051](transfer.tsv)
and [318052](results.tsv) preserved 48 independent-line traces, 168
transfer traces, 336 exchanges and 32 deterministic worker splits.

318072 at `376802dbb3e136463f82f15576b84271422a8e96` rechecked
the raw files. See the [commands](../../TESTING.md#axial-point-additions).
