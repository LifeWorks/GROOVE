# Serial exchange after repeated catalyst additions

[347366 and 347367](receipts.tsv) used solver `109232ac`,
driver `3a90210c` and reference 316507. Both completed the
[protocol](protocol.md). The [slow](slow.tsv) and [stop](stop.tsv)
tables keep each original verdict and each prefix layout.

[All 120 starts](summary.tsv) agree on 660 native and 660 serial
continuations, 120 original imports and 240 returns. Each single
batch covers five native and five serial cuts. Each split batch
adds a sixth. For the 12 surviving-contact cases on the slow schedule
the observed layout remains v44 around v49. A stopped rate clears
the history, leaving v44 around v19 after the first batch.

The six digests in each table row cover copy numbers, observables,
trajectory, final coordinates, generator state and supplied centers.
They agree for each of the 60 paired batch configurations. Native
files retain the identity of the complete declaration sequence.
[Offline review](check.py) checks the layouts, outcomes and sample
coverage. The [PBS driver](../../pbs/plane_add.py) compares individual
files at the original cut points. [Replay](../../TESTING.md#adding-explicit-plane-catalysts).
