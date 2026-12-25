# Restoring observations shared across terminal states

[347449](347449.log.txt) stopped at the five-letter catalyst name
in the fixed-width coordinates (#355). After the fixture changed to
a four-letter name on `4906e785`, [347450](347450.log.txt) reached
the intended assertion for [#354](https://github.com/LifeWorks/GROOVE/issues/354).
Two points occupy P and Q. The edited serial record gives two separate
labels for P one conversion each. The total remains two and each label
could explain a single P in isolation.

Solver `53168a9d` tests whether the entire count vector can be assigned
to the observed populations. Each terminal state has capacity equal
to its copy count. Unobserved conversions get the residual demand.
Residual paths allow an earlier shared label to move to another state.
The graph size depends on the labels, states and permitted transitions.

The [corrected jobs](ci/receipts.tsv) include 20 directed tests and
855 serial tests. The 743 release checks also passed. For each of 49 pairs of nonempty subsets of A, B,
and no label, an independent enumeration assigns two P and one Q
points. All 1,764 pairs of supplied counts, including negative counts
and totals exceeding three, agree with that enumeration.
