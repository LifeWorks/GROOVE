# Spatial bond change logs

[Issue 150](https://github.com/LifeWorks/GROOVE/issues/150) reproduced
with three associations at step 1 and four more changes by step 5.
With `assocDissocWrite = true` no change log existed. Solver `4822f4e`
keeps each accepted join and surviving split on its deciding rank until
the step commits, then uses the serial formatter. A checkpoint publishes
only after the rank tables and logs have been flushed.

PBS 317279 ran the [output driver](../../pbs/domain_output.py) at
`aff4e70` on capybara. [Logs](events.tsv) and [rank summaries](output.tsv)
cover 72 segments and 228 logs including 99 empty files. Each event must
match the change in reciprocal bonds between successive frames, on the
rank that held the smaller ID at the previous step. The product with
reactants R and A reports R first even though all its IDs are larger.
The four-rank runs include 237 joins and 212 releases. Repeats on other
layouts and restart segments bring the totals to 1,185 and 1,060.

For the cancellation control, point 5 starts at (-8, 15, 9). At seed 17
the R pair (6, 7) binds during step 1. Its release probability rounds to
one. The trial move of point 5 conflicts with the released pair. The bond
survives step 2. The initial dimer cannot bind again on that step. In all
five runs covering this transition there is no BREAK for that edge.

The original 60 rows of 9dl and 26 [joined tables](joined.tsv) retain
their hashes. Concatenating the merged changes from the four- and
two-rank segments reproduces the single-rank log. No shared-frame event
is repeated. PBS 317277 passed 604 serial tests and 317278 passed 515
overlapping functional tests. PBS 317280 verified the original files at
`0023125`. See the [reproduction commands](../../TESTING.md#spatial-bond-events).
