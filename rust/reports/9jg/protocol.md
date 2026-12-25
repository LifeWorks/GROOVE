# Reversible recapture at two and three tracks

Use solver `42c7d46` against 316507. Extend [9bz](../9bz/README.md)
to 32 steps. Compare A and R tracks at a 4 nm gap in y, z, or the
direction (0.6, 0.8) in the transverse plane. Add S at 3.5 nm from
the midpoint on the perpendicular. All tracks are distinct and each
promoter can bind only B. Initially place B at the midpoint.
Test both orders of A and R. In the three-track input put B first,
reorder the three channels and keep the same positions. Use rates
1e7 and 1e9 and seeds 1, 2, 7, 17, 123, 832, 29 and 83. This gives
192 starts. Use a split after step 3 or 8.

Require one partner at a time, fixed transverse coordinates on each
track, 2 nm distance for B while bound and an intervening free step
before recapture on another track. Check bond geometry to 2e-6 nm
at printed precision. Record transfers in each direction, including
R to A, and any involving the third track. Preserve all mismatches
in fresh counts, printed coordinates, RNG state, native and both
serial continuations. Keep the mixed-release controls separate.
