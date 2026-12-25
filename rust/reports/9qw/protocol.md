# Recover point contact state changes at every serial step

Recreate both producers from the 80 nominal and adjusted pairs in
9db. Use the same executables and input files as 317163, changing
only RNG and checkpoint output periods. Check all trajectories,
observables, species count files and final coordinates against
their own earlier results. Preserve the original box executable,
the soluble sphere control and the counter or geometry variants as
separate references for #126, #130 and #131.

Archive each step one through ten with the corresponding GSL
state and input. Retain the reaction counts and raw labels.
For subsequent exchange tests compare the original molecule
state at the cut separately from species columns and the
interpretation of the reverse label. A subsequent stochastic
step requires the matching GSL state.
