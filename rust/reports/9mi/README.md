# Two terminal states with competing catalysts

[347441 and 347442](receipts.tsv) used `c42403da` with driver
`d75bbee3`. Across [slow](slow.tsv) and [stopped](stop.tsv) edits
144 trajectories matched four native and four serial continuations
each, 144 imports from the unmodified 316507 program and 288 returns.
At step one each schedule contains 48 P points and 48 Q points.
Each of 24 dual starts produces both. In the contest and adapter
starts the first catalyst determines which state appears. See
[slow steps](slow_steps.tsv) and [stopped steps](stop_steps.tsv).
Unobserved alt conversions increment Q without an observable. An
adapter bond on the shared label changes the observable independently.

[347444 and 347445](mpi/receipts.tsv) used `d23096c9` as the driver
for the same solver. On seed 123 there were 432 MPI segments and
1,824 records including checkpoint frames. Matching intervals gave 144
identical sets of eight merged streams. All 48 step-five suffixes
matched after repartition. The [summary](summary.tsv) keeps repeated
frames separate from the count of serial starts. Comparison of complete
output files takes place inside the [PBS driver](../../pbs/domain_plane.py).

The original single-target controls 347443 and 347446 reproduce all
four slow tables from [9ls](../9ls/ci) and [9lv](../9lv) byte for byte.
The [offline replay](check.py) checks the schedule, counts, observed
labels, point states, bond balance, matched digests and controls against
the [protocol](protocol.md). These tests use directed initial positions.
