# Reaching the third substrate with two separate interruptions

Use the 9ne solver d2ab6ba9, the original 316507 reference, the
9mz stop schedule, length three, both declaration orders, all three
observation schemes and seeds 123, 17 and 832. At step one apply
middle and active as in 9mz. Advance to step two and apply offR
and onR to the Q to R rule alone. These are two separate edits
at each of two different steps. Use the explicit stage of each
serial writer and the unmodified reference parent at step one.

At each step keep the parent, paused and reactivated files. Compare
three native and three serial continuations to the next cut at each
step. Compare a native and serial split at four. Compare the original
step-one import through step two and the final state after the next
two edits. Return step two after reopening and step four to C++.
Record failures independently. Check the duplicate final write,
time series, coordinates and every subsequent generator state.
Require identical continuation outputs, native final state and
a single copy with cumulative labels, at most one change per step.
Require a third transition under both declaration orders.

Run site_switch.pbs with SUITE=series_reopen, PLANE_EDIT=stop
and REFERENCE_JOB=316507.bcm11. Keep the 18 rows and 180 frames.
