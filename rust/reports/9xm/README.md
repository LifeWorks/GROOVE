# Same-template counter initialization across owners

[PBS 367368](367368.log.txt) repeated [367367](../9xl/README.md)
with the same [driver](../../pbs/domain_grouped.py) and byte-identical
[inputs](case/). The [queue](queue.tsv) pins the two revisions.
[install_child](../../src/distributed/space/assemblies/additions.rs)
retains older contributions and initializes new labels on all shards,
with only rank zero posting the global baseline. [apply_edits](../../src/distributed/space/assemblies/shards.rs)
uses the same operation even when the number of templates is unchanged.

All six [segments](resident.tsv) passed with 24 particle records.
The one-rank parent prints zero before the live count of two. The
immediate four-rank cut reports `0,2,2` and preserves both poses.
The inactive hybrid continuation retains those totals. Direct activation
on one rank and the two-rank, two-thread continuation from the cut
produce exactly the same complete poses and observations, with both
x sites in P from step two. The final four-rank restart retains
`2,2,2` on a different grid. See [9xi](../9xi/README.md) for serial
and native origins and [9xk](../9xk/README.md) for the earlier driver
failure. These results cover #466, #469 and #470.
