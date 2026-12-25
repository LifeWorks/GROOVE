# Two additions and three routes through distributed restart

[348103](348103.log.txt) used solver `06c6a677` with driver
`9092a921`. It ran the [six starts](protocol.md) through 72 segments
and 216 frames including shared endpoints. All 162 corresponding
digests agree across process counts. Each of the 18 comparisons
checks the poses, association changes, counts, histogram, observables,
CIF, transitions, complexes and the ordered list of transfers. The
tail at six checks the relevant part of the continuation directly.

On the distributed path, simultaneous edits preserve eight bonds
across the starts, four formed across ranks. All eight release after
turning on dissociation at three. The [event table](transfers.tsv)
contains repeated controls and tails. [check.py](check.py) uses
[one copy](passage_batches.tsv) of the four-rank paths to reconstruct
[22 changes](summary.tsv) in directions A to B, B to A, C to D and
D to C (4, 6, 6 and 6). The two new F particles did not cross on
any path. [9oc](../9oc/README.md) exercises both directions of that
route in the same solver.
