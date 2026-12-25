# P9 rigid population changes

Use seed 123, dt 0.3 microseconds and ten updates in a box of side
24 nm and a sphere of radius 15 nm. Start with the two trimer centers.
Test loss to zero, birth only, complete replacement, and state-selective
turnover with distinct and shared labels. Include three through seven
sites, a switch on the last site and bonds through the first two sites.
Use a source mean of 2.5, certain removal for the two extinction controls
and rate 1.5e6 per second for eligible free members in the stateful cases.

Compare one and four ranks through step 10. Also run four ranks to step 3,
restart on two ranks with two workers and immediately save at the same
step, run on three ranks through step 7 and finish on two hybrid ranks.
Use both marginal and hierarchical repartition. Keep all one-rank poses and sample other runs every
two steps plus cut endpoints. Save every update. Apply the same acceptance
checks to the intermediate steps with no trajectory rows.

Derive Poisson draws and removal decisions independently from the keyed
streams. Check the issued interval, live membership, exclusion of bonded
members from removal, newborn states, binding and release counts, switch
and label arithmetic, per-rank receipts and communication counts.
Read all component bytes in stable order, including proposal histories.
Check every pose, reciprocal endpoint, event, count, size histogram,
observable, transition sample and final CIF against the same interval
of a one-rank reference. Compare the restart data without relying on
which rank owns a component or stores a local share of a counter.
Do not use elapsed time as a physical output.
