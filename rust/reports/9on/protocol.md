# Deterministic workers with mixed initial plane states

Use the eight 9om initial orders and all three observation choices.
Test seed 17 with stop and seed 123 with slow. Align each catalyst
with the first particle as in 9om. Use the 9lt plane schedule with
two rate edits at step one. Compare all output files across the
serial, four-thread Rayon, two-rank MPI, four-rank local contact,
two-by-two hybrid and one-by-four hybrid layouts. Include migration
between engines at edits and after step five, and a serial checkpoint
reimport. Retain all 48 starts and their 18 segments each. Verify
the final native checkpoint between direct and cut paths.
