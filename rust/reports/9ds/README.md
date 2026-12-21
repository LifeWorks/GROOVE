# Signed state changes on contact across domains

At `841f6ed`, two free points can vote to change a state. Each endpoint
moves to contact, conserving the mass center for masses two and one.
The target owner writes the edit. A rejected move restores both sites.
A surviving encounter with a new channel retains its old survival
probability. [#156](https://github.com/LifeWorks/GROOVE/issues/156)
adds signed table reads and joins in `5ced99c`.

PBS 317320 with driver `d639a8a` passed 216 segments but none of the
regular checkpoints contained a previous-channel record. 317321 with
`15cbbe2` reproduced all of them and added 54 early stops and continuations.
[Results](contact.tsv) include all repeated segments.

- Python independently computes the two radial densities with erfc,
  reconstructs keyed draws and competing votes, and checks every
  per-step proposal count. Of 486 proposals, 108 lose the vote, 168
  change L to H, 150 change H to L, 48 revert and 12 form a bond.
  The reader also verifies 12 releases. A total of 178 contact attempts
  after voting span two ranks.
- Across 270 segments and 4,590 frames, the same dense model gives
  identical trajectories, bonds and counts with a net observable, two
  independent directional labels or a common unsigned event total.
  The merged signed labels agree with the actual state history.
- The checker decodes 1,674 NRDS v3 shards and 2,020 encounter records,
  including seven switched channels and 43 negative contributions to
  observation totals. Repartitioning, a hybrid continuation on fewer
  ranks and a continuation with no new steps preserve the expected rows.

317314 passed 522 functional tests on the reader revision. 317315 passed
613 serial checks, 317316 passed 15 partition checks and 93 MPI rows,
317317 reproduced the [9dr](../9dr/README.md) table and 317318 passed
524 overlapping functional checks. 317325 at `5d387c4` verified the
original tables and output hashes. [Commands](../../TESTING.md#owner-contacts)
use a separate solver and driver hash. See the [predeclared statistical
comparison](../9dt/protocol.md) for the serial comparison.
