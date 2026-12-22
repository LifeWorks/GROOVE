# P11 rotational diffusion of a reversible dimer

Commit the protocol before sampling. Preserve the earlier
[two-point](../9cl/protocol.md) and [competition](../9dk/protocol.md)
gates. The four seeds used in the unequal-mass trajectory checks in
9fa are software controls and contribute no rows to this experiment.

## Configuration

Use the [pair fixture](../../tests/fixtures/pair/short.inp) and its
contact coordinates, A at (−1, 0, 0) and R at (1, 0, 0) nm. Change
the intrinsic on rate to 1,000,000 nm³/µs, the off rate to 100,000
per second, and each isotropic rotational diffusion coefficient to
1.6 rad²/µs. Both masses stay equal. Retain the 939.993 nm cube,
2 nm radius, 20 nm²/µs translation and ten updates of 0.1 µs.

Use seeds 10001 through 18192 inclusive, one paired observation per
seed. Use ordinary serial Rust and distributed runs with one rank,
two ranks with two Rayon workers each, and four ranks with one worker
each. Resume the four-rank run at step five on a 2×2×1 grid after
starting on 4×1×1. All 8,192 rows including failed evaluations must
be accounted for. A missing or failed seed blocks acceptance. Retain
complete per-seed data. Require identical distributed observations
for all three layouts and use one copy for statistical comparisons.

## Measurements

Record occupancy at every step, total associations and, on ending
bound, the final unit vector from A to R and the squared displacement
of the center divided by 54 nm². Use zeros for these last four fields
when free. Check every final bond length to within 1e−9 nm.

Let I equal one when the pair is bound on all ten steps and zero
otherwise. At least 7,000 trajectories per method must have I = 1.
A single continuous dimer has nine motion updates. Its translational
coefficient is 10 nm²/µs. Its rotational coefficient is 0.2 rad²/µs
by addition of inverse cube roots. Three independent Gaussian Euler
angles of variance 0.04 each give a mean rotation matrix of
exp(−0.04) times the identity. The x projection after nine updates
therefore has expectation exp(−0.36). The walls are more than 100
standard deviations away over this time span.

Compare distributed minus serial for five kinetics and size outcomes.
Use margin 0.06 for first-step occupancy, mean occupancy over the ten
steps, final occupancy and I, and 0.12 for the total association
count. The final occupancy fixes both complex-size probabilities.

Form four residuals for **every** seed by multiplying I by each of
the following differences. Uninterrupted survival is independent of
the motion draws for this isolated pair. No rows are removed.

| Residual | Expected value before subtraction | Absolute margin |
| --- | ---: | ---: |
| Final x projection | exp(−0.36) | 0.04 |
| Final y projection | 0 | 0.04 |
| Final z projection | 0 | 0.04 |
| Normalized squared displacement | 1 | 0.08 |

For each residual compare both methods separately with zero and the
paired difference with zero. This gives 17 intervals in total. Use
the mean plus or minus 3.05 times the sample standard deviation of
the paired differences or individual residuals divided by √8192.
This uses a conservative normal approximation for 5% family error.
Require each interval strictly inside its specified margin. Report
failures and keep all seeds, durations, margins and decisions fixed.
