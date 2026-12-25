# Plane count assignment with two possible paths

Before enabling reconvergence in the input grammar, check the integer
label assignment on its own. Compare against direct enumeration of
two particles going directly or through another state, and of two
paths of equal length. A separate particle has already recorded B.
For each of three edges use all seven nonempty subsets of A, B and
a silent channel. Check every nonnegative pair of A and B counts
through a combined six, including totals that cannot occur.
That gives 343 sets of labels, 28 count pairs and two graph shapes,
or 19,208 comparisons. Keep the existing no-choice and cycle tests,
including the trillion-turn case. Repeat the full serial and release
suites and the explicit plane tests on PBS.
