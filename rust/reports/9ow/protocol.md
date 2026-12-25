# Locate the first changed plane worker outputs in round eight

Use the 24 starts and 18 segments per start of the 9lt plane worker
test. Rerun both changes to serial encounter geometry under #359,
each at its original commit, with the round-eight driver. Keep
the preceding version, the first projection correction and the
last sampling correction. All three jobs run in PBS.

Check all segments against the original round-seven and round-eight
records. Require complete output signatures and checkpoint digests to
match their own job records. Compare per-file signatures and retain
each changed file, deduplicated by content. Distinguish native poses,
serial files, coordinates, counters, generator state and labels.
Preserve the original strict decision and use the corrected table
only for a future candidate.
