# Isolate the motion retry in the discrepant serial controls

Keep the 65 histories identified in 9nl, with all seed IDs, inputs and
the original ten steps from 9nj. Compare the ordinary and serial-neighbor
CLI paths with the two original serial columns. In a PBS copy alone,
switch only the call to sweep_plane before resolve_overlaps. Run again
with that check enabled in ordinary mode and disabled in compatibility
mode. Keep the final overlap resolution in every case. Record all four
state paths, equal generator records by step, XYZ matches and the first
retry of each enabled sweep. Do not turn a directed diagnostic into
an estimate of rate or change the solver defaults. Keep any residual
differences. Use SUITE=series_motion with the 9nl solver.
