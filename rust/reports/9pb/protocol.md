# Independent regional continuations from original rank origins

Use the archived 9ou input, model and GSL file for each of the 22
serial origins in 9ov. Produce an exact native snapshot at each cut.
Enter the independent distributed solver at the original absolute
step using either the original text record or that native file and
explicit seed 19. Keep the serial GSL sequence confined to producing
the native snapshot. At each cut require exact agreement of all
IDs, particle types, state indices and positions before advancing.

Compare one rank, two hybrid ranks and four rebalanced ranks. Save a
four-rank manifest at floor((k+11)/2) and compare all remaining rows
on four, two and one rank. Check every owner record, conservation,
merged counts and trajectories, histograms on common segments and
rank-local exchange coverage. Require a different independent seed
53 to keep the same initial state but change the next frame whenever
a step remains. Include zero advances. Compare the two MPI schedules
only at the input. The 9ox trial counts remain a separate experiment.
