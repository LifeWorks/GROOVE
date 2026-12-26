# MPI agreement for a new conditional rate and template

[PBS 367691](367691.log.txt) used [d2b2f952 with cd75ee61](queue.tsv).
The [driver](../../pbs/domain_condition.py) applies the new rate to
a parent already carrying the A-B bond. It adds the three D copies
in the same file or in the next file. All eight [segments](branches.tsv)
passed with 96 particle records. At the immediate cut the prior poses
and reciprocal links are unchanged and the two edit orders agree.
The single-owner, hybrid and four-rank results agree through step three
on poses, site states, partner IDs, full counts and observables.
Disabling the added condition and moving to two ranks with two workers
also preserves the one-rank result at step four. The
[owner update](../../src/distributed/space/assemblies/additions.rs)
retains the previous encounter source when a new rate and copies arrive
together. See [9xs](../9xs/README.md) for the active contact control.
