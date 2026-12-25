# Independent point matrix replay on competing sites

Use the eight IDs, three channels, contact distances, diffusion and
first 24 steps of the distributed_many fixture. Keep the A-A and R-R
homodimers and the R-A order opposite to the particle ID order. Use
seeds 1, 17, 123 and 832. Compare complete and R-only tracking against
a run with disabled tables. Change only the observation settings and
metadata required for transition output.

From reciprocal bonds reconstruct joins and splits independently of
event output. Replay every change in the serial order, including the
first changed template's spectator scan, the extra replaced slot in a
merge, and any further departures from the same size. Check every
matrix cell and every sorted lifetime sample after each step, including
zero cells for absent sizes. Compare a single owner with four balanced
ranks and a two-worker two-rank hybrid followed by a four-rank restart.
Report all crossings, linked migrations, simultaneous transitions and
both reaction directions. Require physical frames to match across
layouts and both tracking selections. No fixed timing thresholds.
