# Original point bonds and survival histories across spatial restarts

Use all eight stored network cuts, six sphere cuts, two plane and two
mixed cuts, and the labeled homodimer. Import each stock file at its
absolute step with the paired serial generator to prepare the independent
native baseline. Use seeds 19 and 53 for the distributed trajectories.

At the exact origin, merge four distributed shards and compare the
complete bond set and every encounter distance and weight with the
native baseline. Compare all IDs, states, types, coordinates and counts.
Check the full trajectory through step ten from stock on one rank and
two hybrid ranks, and from native on four rebalancing ranks. Pause a
separate four-rank run from stock at the midpoint. Compare both four
and two-rank manifest continuations to the same suffix. Compare every
saved endpoint including the free histories, count all bond creations
and releases from changes in the ID pairs, check the merged histograms
for each common range and report movements between owners.

Keep cases independent of the serial random stream after import.
Count transitions in the direct trajectory only, separating repeated
evaluations from distinct serial origins. Record earlier failures.
