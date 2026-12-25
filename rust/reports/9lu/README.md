# Spatial contact regions on an explicit plane

Solver `263b691b` includes individual plane points in the same component
exchange as their attached soluble partners. Each moving point must
stay on the lower box face. With a single catalyst, terminal site
states determine the local count. With multiple catalysts, add the
committed changes to the counters of the region that decided them.
Both layouts count current bonds separately, including shared labels.

[347263](receipts.tsv) passed 10 integration and five library tests.
The new test covers six mixed-dimensional configurations, one, two
and four owners, and all 11 frames at each layout. Include unbound
survival, an anchored dimer, a three-template coat and a four-template
network. 347271 and 347274 passed 834 serial and 723 functional checks.
These suites overlap.

[347269](347269.log.txt) passed 51 of 52 spatial tests before
[#345](https://github.com/LifeWorks/GROOVE/issues/345) stopped
the isolated job. The input archive omitted the upstream model files
outside VALIDATE_SUITE. The [driver correction](review/queue.tsv)
at `b916e313` leaves the solver unchanged. [347283](review/receipts.tsv)
passed 52 tests, then ran all 93 geometry samples. The [raw file](review/space.tsv)
has the same digest as 346934 from 9lj. The [15 totals](summary.tsv)
include every owner, even when some have no particles.

[Reproduction](../../TESTING.md#spatial-plane-owners). The
[real MPI plane trajectories](../9lv/protocol.md) are separate from the
geometry samples.
