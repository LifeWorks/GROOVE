# Serial reference for successive conversion probabilities

Compare the first 128 consecutive seeds of 9nj (58001 through 58128)
to the stock 316507 C++ executable. Reuse the exact input from 9nj.
Compare all ten updates of the copy and observable tables, trajectory
including time zero, and generator payloads at each step. Preserve
the stock duplicate final frame separately. Verify the native terminal
checkpoint after saving and restoring at step five. Import the original
and the Rust-written serial cut at five, then return the Rust export
to the original. Keep the exact difference from any discrepant series,
without substituting a patched reference. Check the ten states against
the serial column of 9nj after both sets finish.

Run site_switch.pbs with SUITE=series_control, PLANE_EDIT=stop
and REFERENCE_JOB=316507.bcm11. No edit file is applied.
