# P11 successive encounter probabilities at one membrane site

Before sampling fix one forward three-step model from 9ni with distinct
labels and no edits. Use the 9mz setup with the switch coordinates of
seed 123, then move only the soluble catalyst to (0, 0, −245.45) nm.
This leaves at least 1.0499 nm between the reactive sites for any
initial rotation. Use intrinsic rates 800, 400 and 1200 nm³/µs in U, P
and Q respectively. This compares unequal consecutive conversions using
the same site and preceding encounter probability. Use the four
original templates, one of each, in the original 700 by 700 by 494 nm
box. Run ten steps of 0.1 µs. Retain the full 9ni edited and the #369
unedited fast cases as separate checks.

Use all 16,384 seeds 58001 through 74384 inclusive, once per method.
Compare serial Rust with independent regional streams in three layouts.
Use one rank, two ranks with two Rayon workers per rank, and four
single-worker ranks. On four ranks save the actual distributed state
after step five, then change the grid from 2 by 2 by 1 to 1 by 2 by 2.
Require identical per-seed samples across all three layouts, including
the serial control. Require each of the four IDs to have exactly one
owner per step. Reject persistent bonds, a displaced membrane center
in z beyond 1e−8 nm, a missing site state, a reversal or more than one
conversion in a step. Report all exceptions. Require the sample to
exercise all three conversions in each method.

Use 14 paired intervals. Require the absolute probability difference
to be below 0.05 for each of the following nine comparisons. Measure
having reached P by steps 1, 5 and 10, Q by steps 2, 5 and 10, and
R by steps 3, 5 and 10. Also compare the average fraction of the three
conversions completed across all ten steps, with the same margin.
For each of the four members compare mean squared displacement
from its supplied center after ten steps. Normalize by free diffusion
over 1 µs, respectively 4, 150, 78 and 150 nm² for pip2, ap2, clat and
syn. Use absolute margin 0.08 for each normalized value. The reference
is the serial measurement, including any effect of a reaction on motion.

Use the paired difference distributed minus serial. The two endpoints
are the mean plus or minus 3.0 sample standard errors over independent
seed pairs, giving a two-sided normal Bonferroni family error below
0.05 for 14 comparisons. Require the entire interval strictly inside its
margin for every endpoint. Keep the original sample and decision if a
check fails. Do not pool layouts or reuse the result to change #208.
Run domain_transfer.pbs with REGION_SERIES=1 on PBS.
