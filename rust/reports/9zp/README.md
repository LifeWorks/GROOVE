# Axial owners and continuation with an offset

[369386](369386.log.txt) at [c528b2fc](queue.tsv) used the three [original inputs](../9zj/reference.zip) and seed 17 in [this comparison](../../pbs/axial_owners.py). The four-rank deterministic contact writer produced the serial trajectory, final coordinates, counts and native checkpoint byte for byte for all three models. All twelve comparisons passed.

Spatial runs start from the already bound native cut at step one. The [nine segments](owners.tsv) include a single-rank control to step five, a four-rank run to step three, and a restart on two ranks with two workers per rank. Merged records and count rows match at each cut and subsequent step. All 66 particle records, including repeated cuts, have reciprocal partners. Center separation remains 2 nm in the forward and state cases and 2.25 nm for the displaced site at a 2 nm binding distance. This verifies transfer of an existing bond and does not estimate an association rate. [369390](369390.log.txt) passed all 74 spatial tests.

Particle ownership still uses the center. [Contacts](../../src/distributed/space/dynamics.rs) use the template offset. Center-based neighbor exchange includes the maximum displacement of both endpoints. The shard layout stays unchanged. See [9zn](../9zn/README.md) for the original and paired paths and [9zo](../9zo/README.md) for the serial checks.
