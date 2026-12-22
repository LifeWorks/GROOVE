# 9fh · P11 axial and axial–bulk pair comparison

Fix the following procedure before sampling. The 9fg layout checks
contribute no samples here. Preserve failures and rerun the same seeds
after any correction. Keep #208 and all previous studies separate.

Use each integer from 30001 through 62768 inclusive in two models.
Each model has one A and one R, a centered site per point, zero rotation
and a reflecting 200 nm cube. All mobile diffusion coefficients are
20 nm²/µs. For the axial case both particles diffuse along x on the same
line at y = z = 0. For the mixed case A stays on that line and R is
soluble. Use radius 2 nm, intrinsic rate 988.19 nm³/µs and release rate
2,000,000 per second. Keep the default conversion area 16π nm² for
the axial rule and full-space intrinsic rate for the mixed rule.

For every seed use a free control with A and R starting at x = −50
and 50 nm with y = z = 0. Also run a contact trajectory. The axial
contact starts at x = −1 and 1 nm. In the mixed case start at
(−0.6, 0, 0) and (0.6, 0, 1.6) nm. Run ten steps of 0.1 µs in serial
and on 1×1, 2×2 and 4×1 MPI rank × worker layouts. Save both 4×1
trajectories at step five on 4×1×1, then restore on 2×1×2 and finish.
Fail if any sample is missing, a free control binds, a point leaves its
track, or distributed layouts disagree. Count the three distributed
copies once.

## Decisions

Normalize each final free displacement squared by 2nDt with n = 1 or 3
mobile dimensions and t = 1 µs. For the contact trajectory retain
occupancy on each step, total captures and final squared displacement in
x of the midpoint when bound (zero when free). Let I indicate binding
at every observed step. Require at least 1,000 uninterrupted dimers for
each method and model. Such pairs translate for nine steps with
D = 10 nm²/µs. Their expected squared midpoint displacement is 18 nm².
Define the motion residual as I times (squared displacement / 18 − 1).

Compare distributed minus serial by seed. Apply these absolute margins
to the same eight outcomes in each model.

| Outcome | Margin |
| --- | ---: |
| Free A, free R normalized squared displacements individually | 0.08 |
| First, mean and last occupancy, and I individually | 0.06 |
| Total captures | 0.12 |
| Motion residual | 0.04 |

Additionally check both free means against one and the motion residual
against zero for each method with the same respective margins. All 28
intervals must fit strictly inside their margins. Form each interval as
the mean difference or residual ± 3.15 times the sample standard
deviation of those values divided by √32768. This uses a conservative
normal approximation to 5% family error. With independent Gaussian
axial displacements the approximate half-width for the free paired
comparison is 0.035. Preserve all results, including any non-pass.
