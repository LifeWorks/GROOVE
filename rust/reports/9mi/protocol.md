# Explicit plane conversions to two different terminal states

Use the [9lr](../9lr/protocol.md) collision arrangements with the same
syn and alt catalyst sites. Extend the plane template to U, P, Q. Only
syn produces P and only alt produces Q, in both the initial reactions
and the two edits. Keep the existing label otherP on alt to make the
test independent of state spelling. Include distinct, shared,
shared-with-bonds and unobserved-alt layouts. Use both molecule
orders and all three geometries.

With PLANE_TARGETS=1, run slow and stopped intermediate rates before
reactivation. On each of seeds 123, 17 and 832 compare native and
serial continuations at all four cuts, import step 1 from the original
316507 C++ program, and return steps 1 and 4 to it. Preserve differences
per history. Check P and Q separately at every step, including the
population in bound U and any contribution of adapter bonds to the
observable. Retain the full 144 histories and 1,440 step records.

With REGION_PLANE=1 and PLANE_TARGETS=1 repeat seed 123 under the nine
[9lv](../9lv/protocol.md) partitions and restart schedules. Require
the same per-state counts, projected sites, active labels and
conserved plane populations. Compare all eight output streams on
matched intervals and the saved step 5 suffix after redistribution.
Run the original single-target drivers separately as controls.
