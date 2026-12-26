# Resident conversion labels across ownership changes

[367760](367760.log.txt) ran [47ee5e46](queue.tsv) with
[domain_plane_condition](../../pbs/domain_plane_condition.py).
All [seven segments](plane.tsv) passed, covering 52 particle records.
The original label stays one. Adding the second channel alone or
pausing it changes neither the saved positions nor the first label.
The paused continuation keeps the new count at zero. Re-enabling it
changes the site from P to Q and increments the added label once.
Direct and staged output matches exactly through step three on one
and four ranks. Restoring the last cut on two ranks with two workers
reproduces the final frame, population counts and observables. See
[the ownership update](../../src/distributed/space/assemblies/additions.rs)
and [serial controls](../9xv/README.md). The signatures in the table
cover the recorded rows. The driver also compares the rows themselves.
