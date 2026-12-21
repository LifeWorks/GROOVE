# P11 extension for single-site state changes on contact

Freeze this comparison before collecting ensemble results. Retain the
[two-point protocol](../9cl/protocol.md) and the [three competing rules
protocol](../9dk/protocol.md). The deterministic checks in 9ds exercise
individual decisions and are excluded from the samples.

## Runs

Use two single-site points A and B from the point_types fixtures, with
isotropic diffusivity 5 nm²/µs each, zero rotation and equal mass. Start
at (−0.5,0,0) and (0.5,0,0) nm in a reflecting cube of side 200 nm.
Use 10 steps of 0.1 µs, radius 1 nm and the following cases.

- **L** starts A in state L. A reversible contact changes A from L to H
  at intrinsic rate 250 nm³/µs and from H to L at 190 nm³/µs.
- **H** uses the same contact rule, starting A in H.
- **Bond** starts A in L and has only the forward change. A in H binds
  B at 190 nm³/µs. The dimer dissociates at 2,000,000 per second.

For each case, use every seed from 10,001 to 18,192 inclusive in the
standard serial engine and the distributed engine. The range excludes
the engineering checks. Use 1 rank, 2 ranks with two workers each and
4 ranks with one worker each. The four-rank run writes a checkpoint at
step five and resumes on a 2×2×1 grid after starting on 4×1×1. Retain
all per-seed state and bond sequences and final displacement data. Require
identical tables across layouts and a complete set of seeds. Any missing
seed or failed simulation blocks acceptance. Retain failed measurements
without substituting other seeds.

## Measurements and decision

For each case consider a state changed if it differs from the initial
state. Compare the following paired measurements using one row per seed.

| Measurement | Cases | Absolute margin |
|---|---|---:|
| Fraction changed at step 1 | All | 0.06 |
| Mean fraction changed over steps 1 to 10 | All | 0.06 |
| Fraction changed at step 10 | All | 0.06 |
| Number of changes through step 10 | All | 0.12 |
| Probability of at least one return to the starting state | L and H | 0.06 |
| Mean of both final squared displacements divided by 30 nm² | All | 0.10 |
| Mean dimer occupancy over steps 1 to 10 | Bond | 0.06 |
| Final dimer probability | Bond | 0.06 |
| Number of associations through step 10 | Bond | 0.12 |

The normalization uses the free diffusion expectation 6Dt at one
microsecond. Count a transition only on the step where its state or bond
changes. With two points the final dimer probability fixes both possible
complex-size distributions. The reversible cases must form no dimers.
For all 20 comparisons use the mean distributed minus serial difference,
plus and minus 3.2 times the sample standard deviation of the paired
differences divided by the square root of 8,192. This normal approximation
is conservative at a 5% family level. Require every interval to lie
strictly inside its stated margin. Retain all observed biases and failures.
The margins, input models, seeds and durations remain fixed.
