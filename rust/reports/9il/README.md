# Competing rigid reactions in separate regions

[9ik](../9ik/README.md) remains a failed experiment. The
[original starts](original-starts.tsv) contain 55 invalid initial
orientations among 8192 seeds. The new [protocol](protocol.md)
retains the seeds, rates and decision rule, and gives the six
[centers](coords) enough separation for any orientation.

Job [335318](335318.log.txt) completed all one-rank and two-rank
samples with identical measurements. The four-rank run could try
to open the common manifest before rank zero published it
([#272](https://github.com/LifeWorks/GROOVE/issues/272)). The
`7f63454` correction broadcasts the publication result before any
worker returns. Job 335331 rechecked six in-process controls including
immediate resume on a transposed grid.

Job [335329](335329.log.txt) repeated both completed configurations
byte for byte. The four-rank change from 2×2×1 to 1×2×2 after step five
gave the same [measurements](metrics.tsv.gz), with two distinct
first-step region owners per seed. It recorded 2,001 cross-owner
associations, 1,405 migrations with a bond and 4,217 releases. None
of these well-separated regions required a replay.

All [13 intervals](intervals.tsv) lie inside their registered margins,
including final size distribution, partner occupancies, association
count and normalized squared displacements. The experiment uses
8,192 pairs, with no pooling of repeated layouts. Keep #208 separate.
The compressed table has one row per seed. Fields are the seed,
27 serial measurements and 27 distributed measurements followed by
ten region counts. Each block stores AB and AC counts at each of ten
steps, total associations and six final squared displacements as
binary64 bit patterns in ID order.

See [queue](queue.tsv), [receipts](receipts.tsv) and
[decisions](scheduling/decisions.tsv). The PBS
[review](../9ij/335389.log.txt) replays `python3 -B rust/reports/9il/check.py`
and compares the saved samples and both interrupted logs.
