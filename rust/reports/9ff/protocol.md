# P11 diagnostic for the free R observation in #208

This separate study follows the [9fd comparison](../9fd/intervals.tsv).
The original sample, margins and decision stay fixed at 27 of 28
intervals passing. Never pool the data. Report the earlier failure
alongside this diagnostic even if every diagnostic interval passes.

## Question and design

Does R show a systematic in-plane drift, anisotropy, correlation
between consecutive displacements, or a discrepancy in its normalized
displacement squared at one microsecond? Keep the combined model and
free initial arrangement exactly as defined in [9fd](../9fd/protocol.md).
Record the x and y coordinates of particle R at steps 5 and 10.
Require both particles to remain free and R to remain on the lower face
at every update. Use ordinary serial Rust and one MPI rank, two ranks
with two Rayon workers each and four ranks with one worker each. The
four-rank case restarts at step 5 from 4×1×1 on 2×1×2. Require exact
agreement of every distributed observation between layouts.

Use 65,536 new seeds from 100001 through 165536 inclusive. Retain all
observations with no replacements or exclusions. The sample size
targets an interval half-width below 0.02 for a difference between
two independent normalized squared displacements, each of variance
one. The expected half-width is 3.1 × √2 / 256 ≈ 0.0171.

## Decision

Let X and Y be the step 5 coordinates after subtracting the initial
(50, 0) nm. Let U and V be the step 10 coordinates minus the step 5
coordinates. Divide each of X, Y, U and V by √(2 × 0.778 × 0.5) nm.
Both increments then have unit variance per axis under free diffusion.
For each seed compute these seven statistics.

| Statistic | Target | Absolute margin |
| --- | ---: | ---: |
| (X + U) / √2 and (Y + V) / √2 | 0 | 0.04 |
| (X² + U²) / 2 and (Y² + V²) / 2 | 1 | 0.06 |
| (XU + YV) / 2 | 0 | 0.04 |
| (XY + UV) / 2 | 0 | 0.04 |
| ((X + U)² + (Y + V)²) / 4 | 1 | 0.08 |

For each statistic compare each method to its target and distributed
minus serial by seed. Use the mean residual plus or minus 3.1 times
the sample standard deviation of the corresponding residuals divided
by 256. This gives a conservative normal approximation to 5% family
error over 21 intervals. Each interval must lie strictly within its
margin. A failed seed or missing observation blocks acceptance.
Keep the decision and margins unchanged. This diagnostic can identify
a repeated discrepancy or provide independent evidence against one.
The interpretation of #208 remains explicit in the release review.
