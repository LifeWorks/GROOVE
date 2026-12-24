# Deterministic handoffs during two additions

[330349](box.tsv) and [330350](sphere.tsv) used solver
`b983f40e8fab3870d9665649329e49206c06df9e`. Each geometry tests
change and removal, both edit orders, four rate histories and seeds
1 and 832. Each of the 32 histories uses 26 execution segments across
serial, Rayon, MPI and hybrid workers. See [the driver](../../pbs/added_workers.py)
for the exact engine changes. Each run records an output inventory,
complete-directory digest and native checkpoint digest.

All 1,664 segments passed. There are 896 full-directory comparisons
and 30,592 files in the inventories. All direct and split final native
checkpoints match. Four serial-format checkpoints per history are
also read on serial and hybrid workers. Their trajectories, counts,
observables, final coordinates and random state agree with the
native continuation. The 64 traces reproduce the corresponding
[small-domain serial cases](../9hy/README.md). The missing C++ returns
there remain separate.

Use the [commands](../../TESTING.md#adding-point-partners) and [queue log](queue.tsv)
to repeat the tests. The [checker](check.py) joins the three archived
suites by case and compares its results with [summary.tsv](summary.tsv).
See also the [scheduler decisions](scheduling/decisions.tsv) and
[PBS receipts](receipts.tsv).
