# Paired distributed rigid-body experiment

Register this protocol before sampling. Retain the point comparisons
including #208 independently. This is a separate control of fixed bulk
rigid assemblies with competing reactions and simultaneous regions.

Use the original hetTrimer template files (including transition tables)
and `trimers/shared-cycle.inp`. Give each type two copies. Translate the
three centers in `trimers/shared-both.txt` by (−75, −1, −75) and
(75, −1, 75) nm, in this order per type. Thus each A begins below the
y boundary with B and C above it. Keep ten 0.3 µs steps, the reflecting
321.47 nm cube, A(a1) competition with C(c1) and B(b2), and both
association rates of 10⁷ nm³/µs. Set both release rates to 2,000,000
per second to allow both persistence and release.

Use exactly 8,192 paired seeds 20001 through 28192. Compare ordinary
serial Rust to one MPI rank, two MPI ranks with two Rayon workers each
and four MPI ranks. The grids are 1×1×1, 2×1×1 and 2×2×1. On four
ranks save immediately after step five and resume on 1×2×2. The
distributed counterparts must have byte-identical per-seed tables,
including region counts. Require two regions and two different
evaluating owners at the first step on both multi-rank grids. Require
cross-owner binding, migration of a linked component and release in
the four-rank run. Report the number of replays. They need not occur
for the separated initial groups. Store observations after the ten
ordinary steps. Do not collect poses or distribute decisions via a
central coordinator during these steps.

Each paired difference is distributed minus serial. Use one copy of
the identical distributed measurements. Keep the [competition](../9dk/protocol.md)
and [diffusion](../9cl/protocol.md) margins, with occupancy and event
counts expressed per A. Freeze 13 comparisons before submission.

| Quantity | Comparisons | Absolute margin |
| --- | ---: | ---: |
| Step-one, ten-step mean and final AB and AC occupancies per A | 6 | 0.06 |
| Probabilities of zero, one or two final dimers | 3 | 0.06 |
| Cumulative associations per A through step ten | 1 | 0.12 |
| Final mean squared displacement for each of A, B and C divided by 6Dt | 3 | 0.08 |

Use free D = 22 nm²/µs and t = 3 µs as a common scale for the
displacements. Compare the methods to each other since association
changes mobility. At each step the total number of dimers determines
the number of singletons, as the rules share one A site. Report the
mean paired difference plus or minus three sample standard deviations
of the paired differences divided by √8192, a conservative normal
approximation for 5% family error across 13 comparisons. Require every
interval strictly inside its margin. Report failures unchanged. A
missing or replaced seed, computation error or mismatch across MPI
configurations prevents acceptance.
