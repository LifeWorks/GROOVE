# Live particle sets through distributed binding additions

Use `REGION_CONDITIONS=1,EXISTING_PRODUCTS=1,RESIDENT_TURNOVER=1` in
each shape in [the serial protocol](../9vb/protocol.md). Use seed
123 on one through four ranks including hybrid layouts, a hierarchical
rebalance and a cut inside the final interval. At step zero compare
to a separate complete input. Repeat with `DELAY_AB=1`.

Reconstruct the live IDs from per-rank creation and retirement events
at each step. All ranks must agree on the next issued ID. Require
consecutive births, removal of live C only, agreement across layouts
and no change on a zero-step resume. Compare to the independent
merged poses, cumulative observables, counts, reciprocal bonds,
association and release events, components, histograms, CIF and
transition times. Include the parent frame of every repartition.
Keep the total count of bonds and the number of cross-owner joins
separate from the number of distinct particle histories.
