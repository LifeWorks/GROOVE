# P11 extension for competing point rules

Freeze this protocol before running the competing-rule ensemble. Retain
the [original two-point gates](../9cl/protocol.md) independently. The
high-rate eight-point software tests in 9dj check bookkeeping only and
supply no samples to this experiment.

## Input and runs

Use the pair fixture A and R points, two of each. Both diffuse at 20
nm²/µs with no rotation. Use a reflecting cube of side 200 nm. At step
zero all y and z coordinates are zero. In ID order x is −1.25, −0.25,
1.75 and 5.25 nm. The three neighboring pairs start at contact. Use
the following intrinsic rates in input order with the usual symmetric
rate conversion inside the solver.

| Rule | Radius in nm | Association rate in nm³/µs | Release rate in s⁻¹ |
| --- | ---: | ---: | ---: |
| A + A | 1 | 75 | 1,000,000 |
| R + A | 2 | 250 | 2,000,000 |
| R + R | 3.5 | 250 | 3,000,000 |

Use 10 updates of 0.1 µs. Take all 8,192 integer seeds from 1 through
8,192 for each configuration. Use ordinary serial Rust with its
original random stream as the control. Use one MPI rank, two ranks
with two workers each and four ranks with one worker each for the
distributed runs. The four-rank run saves at step five and resumes
on a different grid. Require exactly equal distributed per-seed
measurements across all three configurations. Keep one copy of those
measurements for comparison with the corresponding serial results.
Any failed, missing or replaced seed blocks acceptance. Archive raw
per-seed measurements, including any failed evaluation.

## Decision rule

Each sample is one paired seed. Count each dimer once. A species can
appear twice, so use expected dimer counts per run for the three pair
types. In order, compare the following 13 outcomes.

| Outcome | Number of comparisons | Absolute margin |
| --- | ---: | ---: |
| Step-one dimer count by type | 3 | 0.06 |
| Mean dimer count over steps 1–10 by type | 3 | 0.06 |
| Step-ten dimer count by type | 3 | 0.06 |
| Probability of 0, 1 or 2 dimers at step ten | 3 | 0.06 |
| Cumulative associations by step ten, all types | 1 | 0.12 |

The final distribution determines the number of monomers and dimers
because population is fixed and higher aggregates cannot form. The
margins are those of the original gate, expressed per run. Report the
distributed mean minus the serial mean and its interval with half-width
three times the sample standard deviation of the paired differences
divided by the square root of 8,192. This is a conservative normal
approximation for a 5% family error across 13 two-sided tests.
Every interval must lie strictly inside its own margin. Record each
failure and its input revision. Do not change the margins, counts,
seeds or durations in response to observed results.
