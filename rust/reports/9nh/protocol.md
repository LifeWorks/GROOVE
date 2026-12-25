# Transfer a single catalytic site's successive encounter weights

Use d2ab6ba9 with the three-reaction input from 9mz, seed 123, both
orders, distinct, shared and silent second and third observations and
the two initial second rates of 9nc (10 and 10000). Use both edit
schedules. The second rate changes only in the original input. The
active file restores all three on-rates to 1e7 as in 9mz.

Use all nine 9mw layouts. In addition compare a fresh run to step ten
with unedited continuations from both step-one parents and verify the
suffix beginning at step one. Save step two after the two edits. At
that cut disable and re-enable just the Q-to-R reaction. Compare a
direct application of the two extra edits and a repartition through
the disabled stage. Require equality of all eight streams on equivalent
layouts and validate the state and cumulative labels at each step.
Include both lengths of the observed path in the results. Require at
least one third transition under each reaction order and never more
than one conversion per step. Retain any missing outcomes.

Run domain_assemblies.pbs with REGION_PLANE=1, PLANE_SERIES=1
and PLANE_EDIT=slow or stop. Each schedule has twelve starts,
192 segments and 1,080 recorded frames. Keep the full trajectories
independent of the serial 9ne cases because the random streams differ.
