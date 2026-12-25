# Repartition real serial rigid checkpoints

Use the seven rigid inputs from domain_assemblies.py, including
a slower release case, the shared and state-changing trimer and
a sphere. Generate an ordinary serial run with seed 123 to steps
one and four. Keep both the native state and the serial text
export at each cut. Set all output periods for the comparison
to one and the distributed restart period to five. Advance from
each cut to step ten with independent regional seed 5489.

Compare the serial end counts and available label counters with
the first distributed frame. Verify reciprocal links, the initial
step, unique ownership, bond balance, changes, complex membership,
histograms, structure and transitions. Compare the complete set
of merged outputs across one rank and four ranks with hierarchical
repartitioning, separately for each source. Reload the four-rank
manifest at five on two ranks with two workers each. Compare
the suffix with the original path. Record any difference between
the two source formats separately from layout agreement.
