# Independent point returns with spatial repartitioning

PBS [335415](box.tsv) and [335416](sphere.tsv) on `7eaf0ec` exercise
the [9im](../9im/README.md) models with independent streams on spatial
owners. Vary the two release couplings together, the labels, the order
of four reactions, and the initial U or P state. Both E and F start
close enough to compete. Pause the free changes after step 1, force
both directions at step 4 and restore the original rates at step 7.
The [driver](../../pbs/domain_returns.py) checks the state and release
draws, reciprocal bonds, named species in declaration order, counters
and ordered events at each step. The counter for a return to default
starts at one. Each rate file changes the model identity. Every
checkpoint stores the two cumulative counters across its shards.

All 792 segments and 9,000 shard observations passed, including
immediate resaves, changes of grid, hybrid runs and 1–4 ranks.
The [summary](summary.tsv) counts events on 12 one-rank histories
per mode and shape. The 72 controls include 58 returns to U, of
which 24 bind immediately. Independent changes with and without
explicit reaction labels give identical outputs. The two geometries
have identical event traces in this short experiment. These histories
use different random streams from the original serial runs.

See [queue](queue.tsv), [receipts](receipts.tsv) and
[scheduling](scheduling/decisions.tsv). Check the retained per-segment
traces and digests at the repository root with
`python3 -B rust/reports/9io/check.py | diff -u rust/reports/9io/summary.tsv -`.
