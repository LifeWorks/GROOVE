# P11 competition between a direct and a two-contact route

Use the 9qf syn-first substrate with distinct labels and the direct
rule declared before the second leg. Set the three intrinsic rates
to 800 for syn acting on U, 400 for alt acting on U and 1200 for alt
acting on P in nm³/µs. Both routes are active on step one. There
are no edits. Keep the fixed 9nj plane site at (0, 0, −247) and the
two distant controls ap2 and clat. Put syn and alt at (−0.4, 0,
−245.45) and (0.4, 0, −245.45) nm. Either soluble tip starts at
least 1.10 nm from the target for any initial orientation. The two
catalysts have no mutual reaction. Use the 700 by 700 by 494 nm
box, ten 0.1 µs steps and one copy of each of the five templates.

Compare Rust serial in compatibility mode with independent regional
streams using every seed from 75001 through 91384 inclusive.
Run one rank, two ranks with two Rayon workers each and four ranks
with one worker each. At four ranks save after step five and resume
from the manifest on a 1 by 2 by 2 grid after starting on 2 by 2 by 1.
Require equality of all per-seed outputs across layouts. Require
exactly one owner of each member per step, one substrate state per
step, no persistent or transient bonds, and a plane height within
1e−8 nm of the specified value. Allow only U to P, P to Q and U
to Q. Retain every failure. Independently check the first 128
serial histories against stock C++ at the same seeds.

Predeclare 17 paired intervals. Compare the probability of leaving
U by steps 1, 5 and 10, of visiting P by 1, 5 and 10, of reaching
Q directly by 1, 5 and 10, and of reaching Q through P by steps
2, 5 and 10. Reconstruct each route from consecutive occupancies.
Use absolute margin 0.05 for each probability. Require observations
of both complete routes and the intermediate in each method.
For each of the five members compare squared displacement after
step ten divided by 4, 150, 78, 150 and 150 nm² respectively for
pip2, ap2, clat, syn and alt. Use absolute margin 0.08 for each
normalized mean. Use all 16,384 paired seeds once, regardless of
the number of layouts. Require the entire interval around the mean
of regional minus serial differences, plus or minus 3.1 sample
standard errors, strictly within each margin. This two-sided
normal approximation with Bonferroni correction gives family
error below 0.05. Retain the results regardless of the verdict.
Keep #208 and the 9nj / 9nl sensitivity comparison independent.
