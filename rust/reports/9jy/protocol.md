# Independent removal rules for several soluble rigid templates

Allow multiple distinct removal templates in a bulk simulation. Retain
the existing single source limit and one sink per template. Keep the
declaration order of draws, a separate state mask and label per sink
and the relative order of its free monomers. A free state change or
newly released bond can affect a removal only at the next step.

Cover source-free removal, a source shared with one sink, a distinct
source, zero rates, a shared observable, independent states and
permuted rules in a box and sphere. Include sparse IDs and an empty
population. Reject a second sink on the same type. Check native and
RX1 round trips, rate edits, the earlier single-sink result and both
directions of the original C++ control. Preserve #105 and #106 and
record separate diagnostic results. Keep #232 for sphere removal.

For MPI compare the local loss decisions and labels with an independent
per-template count, ensure IDs for fixed types persist across changes of
rank layout and verify the event and trajectory merge at sparse samples.
Retain the previous schemas for one sink. Include controls that reject
a lost fixed type or changed site width. Replay saved distributed cuts
on different layouts. Keep #101 and all common-revision controls.
