# Rigid-body scaling across two PBS nodes

Use the fixed bulk homoTrimer template with the reaction from
`rust/tests/fixtures/sites/homoTrimer-cycle.inp`, seed 123, original
diffusion, rotation, association and dissociation rates and time
step. Use a separate directory per launch, 20 solver steps,
trajectory frames at 0, 10 and 20, and one checkpoint at the end.
The solver uses sparse Cartesian exchanges. Do not rebalance this
timing series. Test concentrated initial conditions separately.

The box has 8 by 8 rows in y and z. Use N/128 columns and 96 nm
per cell along each coordinate. Place two centers in every cell
at offsets -2.5 and +2.5 nm in x. The y and z coordinates are cell
centers. Align columns after the first with the left cell edge
so some pairs straddle the initial process cuts. Use the center
of the first column to keep both molecules in the box. At 5 nm
separation the starting gap exceeds sigma for all orientations.
The independent regions are small, so per-region overhead and
worker dispatch can affect scaling.

| Series | One rank | Two ranks | Four ranks |
| --- | ---: | ---: | ---: |
| Strong | 1024 | 1024 | 1024 |
| Weak | 512 | 1024 | 2048 |

Use one or two CPU cores per rank via MPI and MPI + Rayon. Run
three repetitions of each cell. Rotate the three rank counts in
successive repeats. Place the one- and two-rank runs on the first
host and four ranks equally on both hosts with core binding.
Collect the allocated hosts, processor models and bindings, plus
event, traffic, exchange and collective profiles. Retain every
duration. The time for each repetition is the largest sum of the
20 step durations among the participating ranks. The central value
is the median of three. For the same thread count use the one-rank
median divided by the current median as speedup (strong) or
efficiency (weak). Divide strong speedup by the rank count for
strong efficiency. Report bytes exchanged, communication and
wait fractions, and peak owned particles relative to N/ranks.
Record all regressions in efficiency. There is no minimum speedup
for this measurement.

Before comparing times, require equality of merged pose and site
digests at each N across all layouts and repetitions. Require exact
per-step counts of bonds, associations, releases, complex population
and committed regions. The replay count is a phase count repeated
on every rank. Check particle and bond conservation every step,
reciprocal site links in all written frames, and at least one
association, release, cross-owner join and migration of a bonded
component in the study. The two algorithm versions must agree on
these controls. In ordinary steps allow only neighbor traffic and
convergence flags for this model. Account separately for setup
and the final checkpoint. This is a performance study with a fixed
seed. Keep the 8,192 paired seeds and the acceptance intervals
in [9il](../9il/README.md) separate.
