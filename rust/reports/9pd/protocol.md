# Explicit plane paths with disjoint initial states

Let two substrates converge on the same planar state if the stable
per-particle starting state determines every preceding edge. Count
actual traversals of each source and target pair. Multiple catalysts
with the same endpoints can still share a label or be silent. A point
starting at the sink earns no events. Keep the existing file format,
including the probability used for repeated encounters.

Use both catalyst orders, independent, shared and silent labels, one
repeated catalyst and an off/on edit of the following common step.
Keep rejecting a reachable diamond with two paths from the same
origin and any cycle. Use a serial file with the same total label
count assigned to the wrong starting state as a negative control.
Run plane tests and both full suites on PBS before original controls.
