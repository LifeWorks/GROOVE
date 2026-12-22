# 9fk · P11 diffusion and reversible capture near a spherical wall

Freeze these conditions before collecting any measurements. Keep all
earlier decisions, including #208, separate. The four 9fj directed seeds
make no contribution.

## Model and runs

Use the centered A and R sites from the pair fixture in a reflecting
sphere of radius 40 nm. Masses are equal. Use isotropic D of 20 nm²/µs,
isotropic Dr of 1.6 rad²/µs, contact radius 2 nm, intrinsic on rate
2,000 nm³/µs and release rate 1,000,000 per second. Take ten steps of
0.1 µs. Each seed starts two trajectories.

| Case | Initial A in nm | Initial R in nm |
| --- | --- | --- |
| Free | (−39, 0, 0) | (39, 0, 0) |
| Contact | (−1, 39.75, 0) | (1, 39.75, 0) |

Run every seed from 70001 through 86384 inclusive with serial Rust and
distributed 1×1, 2×2 and 4×1 rank × worker layouts. In the four-rank
case save both runs after step five on 4×1×1, resume on 2×1×2 and
finish. Count matching distributed observations once. Missing rows,
disagreement across layouts, a free capture, a wall escape exceeding
1e−10 nm or a final bond length error exceeding 1e−9 nm fail the test.
Keep the per-seed observations and require at least 2,000 uninterrupted
dimers in each method.

## Outcomes

Let I be one for a contact trajectory bound at all ten observations,
zero otherwise. The first and last occupancies are binary, and mean
occupancy uses all ten steps. Final occupancy fixes the complex-size
distribution. Gap means 40 nm minus distance from the origin. For free
points, normalize displacement squared by 120 nm² and gap by √40 nm.
For a final dimer take the midpoint, relative to its contact start for
the displacement, and its unit bond direction from A to R. Normalize
midpoint displacement squared by 54 nm² and gap by √18 nm. All final
dimer fields are zero when unbound. These scales use the unconstrained
diffusion lengths. The spherical wall changes the displacement and gap
distributions. Compare those observables directly between the methods.

| Paired outcome, distributed minus serial | Absolute margin |
| --- | ---: |
| Free normalized squared displacement for A and R individually | 0.08 |
| Free normalized gap for A and R individually | 0.06 |
| First, mean and last occupancy and I individually | 0.06 |
| Total captures | 0.12 |
| I times normalized midpoint squared displacement and gap individually | 0.06 |
| Three orientation residuals individually | 0.04 |

The common translation used in reflection preserves the bond direction.
An uninterrupted dimer has nine motion steps, Dr = 0.2 rad²/µs and
three independent Euler angles of variance 0.04 per step. Its mean
unit direction is (exp(−0.36), 0, 0). Define the three residuals as
I times the difference from this expectation. Also compare each
residual against zero in each method with absolute margin 0.04.

Require all 20 intervals strictly inside their margins. Use mean ± 3.05
times the sample standard deviation of paired differences or one-sample
residuals divided by √16384. This uses a conservative normal approximation
for 5% family error. Never drop an interrupted case from the denominator.
Retain the full seed list, observations, margins and rule after sampling.
