# Check the actual MPI gap after placement

Retain the 9mu starts as originally run. For #361, use the same two
orders, three label modes, two edits, nine layouts and seed 123. Give
only the second catalyst D = [0.1, 0.1, 0.1] and Dr = [0.001, 0.001,
0.001]. This reduces the first move near the plane. Use nominal
head-to-tip gaps of 1.005 and 9 nm to separate the near and remote
controls. Keep the plane and primary catalyst unmodified. Record the
actual separation from the one-rank step-1 sites for each of the 24
starts. Check the nearest distance against the nominal value within
0.001 nm, including the coordinate file's 0.001 nm resolution.

Run domain_assemblies.pbs with REGION_PLANE=1, PLANE_CASCADE=1,
CASCADE_MEASURED=1 and PLANE_EDIT=slow or stop. Compare all 216 segments
and 912 records as in [9mu](../9mu/protocol.md). Require at least one
completed and one incomplete second transition for both orders and
both schedules. Check cumulative conversion counters even if the
first or second event is unlabeled. Keep all outcomes.
