# Multiple soluble losses on different owners

On the #307 solver use the twelve [9jz](../9jz/protocol.md) model
variants in a box and sphere with seed 123. Run all 18 [9jr](../9jr/protocol.md)
segments per case. Include one and four ranks, two workers on two
ranks, migration, immediate edits, sparse even-step samples and
overlapping continuations from different rank grids.

All initial edit rates are zero. The four rate files first hold the
population fixed, enable changes and creation, disable creation with
rapid free loss, then re-enable any source with loss off. The second
sink rate is half the first. One case per target has no source. Check
each owner's decision against the prior free IDs and state of the
appropriate type, using independent draws by ID. Verify every type's
site count, the ordered sink declarations, allocated ID, exact birth
and retirement sets, state, label totals and component digest. The
two unconditional sinks share a counter initialized once.

Retain 432 segment records and 960 checkpoint comparisons, plus the
three cuts per case used in 9jr. Check frames, changes, counts,
histograms, observations, structural files and transition output.
Re-run these cuts with different layouts and compare against the
recorded component and output digests. Keep the independent earlier
9jr controls. Treat interrupted launches and completed physical
disagreements separately.
