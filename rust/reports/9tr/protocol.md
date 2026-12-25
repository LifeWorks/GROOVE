# Replay current step-three exports with the measured C++ radii

Keep the 708-row [9sh control](../9sh/README.md) unchanged in common
regressions. Recheck its actual grid size in the separate grid job
(#432). In the full-return job enable FULL_RETURNS=1. Use the same
isolated C++ reader and add exactly the 286 direct C++ values measured
in [9jq](../9jq/README.md), at their original grid indices. No
substitution of refined or Rust values. Leave the other 62 indices at
250,000 absent and fail on any reference miss. Never extrapolate.

Require all 32 parent rows to agree with 9sh except for the 16 returns
previously stopped at the first unavailable interpolation. Require the
same parent and matched-rate queries, and the same original-rate
prefixes including the first unavailable pair. The C++ program must
read the new Rust restart unchanged. Compare all 16 original-rate
returns against the 9jq terminal archive for the entire lookup trace,
species counts, trajectory, final XYZ and seven MT states. Compare
counts, final XYZ and MT states in both groups to the Rust trajectory
as in 9jo and additionally record the exact per-step XYZ decisions for
steps four through ten, including the native cut. Preserve all
differences. These comparisons cannot replace the unmodified
reference timeouts in #222.
