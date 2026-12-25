# Multi-owner membrane steps

[347296 and 347297](receipts.tsv) at solver `263b691b` and
[driver](../../pbs/domain_plane.py) `800fc662` completed the
[protocol](protocol.md). Each of the [slow](slow.tsv) and [stop](stop.tsv)
schedules ran 20 starts on nine layouts, for 360 segments total.
The [step records](slow_steps.tsv) and [stop records](stop_steps.tsv)
include 1,520 observations including repeated checkpoint frames.

Each schedule has 60 complete merged comparisons. One and four ranks
agree at step one, through step three with intermediate rates, and
through step ten with both edits. The latter comparison includes a
save immediately after the first edit, a second edit on three ranks
and hierarchical repartitioning on four ranks. Each three-rank
suffix from step five agrees with the direct run on particle sites,
bonds, counts, available labels, changes, transition tables and final
CIF. Check all ranks' contributions, including owners with no molecules.

The [totals](summary.tsv) count replays of the same trajectories
separately. In each four-rank first interval, nine of ten associations
cross an owner boundary and seven migrations carry a bond. From
steps two to ten with both edits, 40 new associations and 50 releases
remove the ten initial links. All 12 seeded five-template cases per
schedule retain the expected plane conversions through edits and
resaves. [Offline checks](check.py) verify equality of the archived
digests, layouts and bond balance. Per-site checks and suffix
comparisons of full files run during [PBS replay](../../TESTING.md#distributed-membrane-trajectories).
This small deterministic comparison across spatial layouts is separate
from the [paired ensemble](../9lw/protocol.md).
