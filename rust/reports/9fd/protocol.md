# P11 · Planar diffusion and mixed-dimensional binding

Freeze this procedure before the two ensembles. Keep all prior protocols
and their decisions separate. The directional 9fc software tests use
different configurations and contribute no observations to these samples.

## Models

For each of two models load a reflecting 200 nm cube with one A and one R
from the pair fixtures, centered sites and zero rotation. Use ten steps of
0.1 µs. Give A a diffusion coefficient of 1.331 nm²/µs and R a coefficient
of 0.778 nm²/µs along their mobile axes. R stays at z = −100 nm.
In the flat model A stays on that plane. In the combined model A is
soluble. Set the single reversible A–R rule's intrinsic on rate to
400 nm³/µs, its off rate to 2,000,000 per second and its radius to 2 nm.
Retain the 4 nm default conversion length on the plane and the usual
half-space rate conversion for a mixed encounter.

Use two starting arrangements per model and seed. All y values are zero.

| Model | Arrangement | A x and z in nm | R x and z in nm |
| --- | --- | --- | --- |
| Flat | Free | −50, −100 | 50, −100 |
| Flat | Contact | −1, −100 | 1, −100 |
| Combined | Free | −50, 0 | 50, −100 |
| Combined | Contact | −0.6, −98.4 | 0.6, −100 |

Use every integer seed 20001 through 28192 inclusive in both models.
Compare ordinary serial Rust to the distributed implementation on one
rank, two ranks with two Rayon workers each and four ranks with a single
worker each. On four ranks save at step five and resume from 4×1×1
on 2×1×2 in both arrangements. Retain each seed's observations.
A missing or failed seed, any disagreement between layouts, a point
leaving its prescribed plane or a capture in a free control blocks
acceptance. Count the three matching layouts only once.

## Outcomes and decision

In each model record the displacement squared for each free particle
after ten steps divided by 2nDt where n is 2 or 3 and t is 1 µs.
Record contact occupancy at every step, association count and the
final squared displacement of the dimer midpoint in x and y from
the original midpoint. Use zero for this last field if unbound.
The binary final occupancy determines the full size distribution.
Define I as one if bound on every step and zero otherwise. Require at
least 500 uninterrupted dimers per method in each model.

For I = 1 the pair has nine translations with projected diffusion
coefficient 0.49 nm²/µs, the rounded harmonic combination used in
the serial solver. The contact starts with no contraction. Its
normalized displacement squared is the measured midpoint displacement
squared divided by 4 × 0.49 × 0.9 nm². Use I times this value minus I
as the dimer residual. Retain the zero contribution of interrupted
trajectories. The pair has no other binders and the release probability
is independent of its lateral position.

For each model compare distributed minus serial by seed for all eight
outcomes below. Check each of the two free means against one and the
dimer residual against zero for each method separately as well.

| Outcome | Absolute margin |
| --- | ---: |
| Normalized free A and R displacement squared, separately | 0.08 |
| First, mean and last occupancy and I, separately | 0.06 |
| Cumulative associations | 0.12 |
| Dimer displacement residual | 0.04 |

All 28 intervals must be strictly inside their own margins. Use mean
difference plus or minus 3.15 times the sample standard deviation
of paired differences or one-sample residuals divided by √8192.
This uses a conservative normal approximation to 5% family error.
Keep the margins, populations, durations, seeds and decision rule
fixed after seeing data. Report all failures.
