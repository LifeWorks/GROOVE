# Point transitions across changing owners

The solver at `5e3b5e99` carries the clock of every tracked type with
each monomer and dimer. A vote from the larger endpoint sends its
clocks to the potential owner. Only committed joins and splits change
lifetimes. The first event for each type includes an extra singleton
stay if it is a merge, matching the serial replaced-slot scan. The
scheduled report and matrix shard encoding are shared with rigid
assemblies. The point manifest advances to NRDM7 only for tracked pairs.

[354401](354401.log.txt) passed all 68 spatial tests and the MPI
example at 1, 2, 4, 8 and 16 ranks. Its new test imports a bound serial
pair, changes the rate and compares both frames of the serial transition
report across a 2 to 4 or 1 rank restart, including empty owners.
354409 passed 926 serial tests and 354420 passed 806 release tests.
The selections overlap.

The [independent trajectory probe](protocol.md) at `10fa7bb9` found a
difference between the in-process simulation tests and the measured
MPI loop. Both [354558](box.fresh.log.txt) and [354560](sphere.fresh.log.txt)
stopped on the first agreement. The ordinary meter accepts one byte
per round. Keep both empty result tables and the original exits under
[#416](https://github.com/LifeWorks/GROOVE/issues/416). Use the same
input archives for the [follow-up](../9si/queue.tsv).
