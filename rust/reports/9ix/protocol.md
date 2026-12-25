# I05 and P9 combined rate and population changes

Test one template in a 24 nm box and a sphere of radius 15 nm. Use
the 9iw coordinates, seed 123, 0.3 microsecond steps, dense trajectories
and a shard at every step. The five-site control removes both starting
members with the source off. Six-site templates have a state-selective
sink and separate labels. Seven-site templates use a shared label and
a weak initial encounter. Hold both stateful sinks and switches off
for the first update. The six-site model starts with a strong encounter.

At step 1 hold the pair with on-rate 100 and zero release, source, sink
and state-switch rates. Also test a second edit at the same step before
moving again. In the main continuation, advance to step 4, enable the
fast pair, switch unconditionally, and resume generation with a mean
of 4.25 and a sink rate of 3e6. At step 7 disable the pair and source,
remove eligible monomers and immediately save. Test both advancing
under the disabled rates and reopening at that step with source mean
1.25 and no sink. Retain a later cut under the fourth rate file.

For every schedule compare direct and staged edits across one, two,
three and four ranks including two-thread workers. Independently
derive each Poisson count and free-body retirement from the prior
state and the updated rates. Require matching poses, bonds, changes,
counts, size histograms, labels, transitions, final CIF and component
records. Immediate saves preserve physical poses, bonds, states,
allocation and counters. Rate history may refer to an older writer
until the next update. Disabling a channel must discard the old
survival data even when reopened without advancing time.
