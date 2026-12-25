# Multiple soluble rigid sources

Allow one free-body source per template in a reflecting box and
sphere. Keep an independent site-state vector for each source.
Draw in declaration order. Allocate consecutive IDs by source
within a step. Preserve the initial template ranges, surviving
member types and fixed partners in native and RX1 continuations.
Retain previous rate stages when a source has since been turned off.

Include unequal site counts, two and three sources, reversed rules,
an inactive source, shared labels, losses overlapping some or all
source types and a separate loss. Keep two sources of the same
type invalid. Preserve all earlier one-source and implicit tests,
including the original source input order.

Assign an independent distributed stream to each declaration using
its position, keeping the old first stream. Every rank knows each
draw count. Place a new ID on its assigned process, retry conflicts
without redrawing the count, and count only local births in label
reductions. Include the ordered source and sink widths and per-source
birth counts in multi-source events. Verify sparse output when a
new member disappears between trajectory samples. A disagreement
between ranks about declaration order or counts must fail.

Compare both serial exchange directions and independent MPI decisions
on edited models. Use the earlier one-source controls and register
the new comparisons in a later common-revision regression.
