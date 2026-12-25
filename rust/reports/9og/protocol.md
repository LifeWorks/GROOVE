# Live bonds involving both new residents

Use REGION_PASSAGES=1 and PASSAGE_CONTACTS=1. Keep the original
IBCODA. Test the addition of J and T immediately after stopping both
passages and after inserting two F particles with the third passage
paused. Use seeds 1, 7 and 123 for each. In a calibration run, record
the new positions at step zero. Supply C and D 1.008 nm from T and J
in fresh coordinates only. Pick a direction across a central grid
plane if feasible, otherwise the direction furthest from the wall.

Reproduce all six starts on one rank and on varying MPI and hybrid
grids. Keep the existing owner records and add J and T in a separate
cut on three ranks. Count the actual partners and per-rank decisions
at one. Hold the contacts through three and dissociate by four.
Reopen only the original two passages. Compare every per-ID transfer
and pose, counts, events, histogram, observables, CIF and transition
records through ten. Record observed cross-rank joins separately.
Check that the original and final owner paths are independent of
which ranks generated the new coordinates.
