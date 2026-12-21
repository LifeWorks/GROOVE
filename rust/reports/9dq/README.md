# Pair selection by type and site state

PBS 317305 on capybara used solver `21b8e04` and driver `1e30ffd`.
Its control 317302 used the same solver. In each of the 132 [paired
runs](pairs.tsv), change the two templates of [9dj](../9dj/README.md)
to one template A with four points in state L and four in H. Preserve
the initial positions, parameters, seed and ID order. The H–L reactant
order is opposite to the IDs. Also exercise reversed declaration order
and an input omitting the H–H rule.

- The two representations give the same per-rank event counts, particle
  owners, coordinates and reciprocal bonds over 3,396 frames. The reader
  matches 4,090 changes against the bond history.
- Counts keep the three product columns separate. The histogram combines
  dimers with the same composition. Shared labels aggregate matching
  entries. The 2,113 JSON groups use local indices in reactant order.
- Decoding 1,140 v2 shards yields the same groups and weights as v1.
  Of 113 encounter records, 77 refer to a partner on another rank. The
  saved partner state determines the previous rule.

317300 passed 609 serial checks and 317303 passed 520 overlapping functional
checks. 317301 reproduced the independent [9dp](../9dp/README.md) table.
317302 reproduced 317262. 317309 at `204e7a6` verified the archived rows
and original jobs. [Commands](../../TESTING.md#owner-pairs-by-state)
pair two runs on a common revision. These inputs keep site states fixed.
