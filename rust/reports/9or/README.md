# Rigid Brownian proposals in the legacy slab exchange

At `2f4567e4`, SlabDiffusion can take a free rigid step with
translation followed by the nonzero angular increments. Use the
original Euler and quaternion operation order about the pre-step
complex center. Accumulate the new mass center in member order.
The owner retains the original model coefficients and the tentative
reaction coordinates. This pose-only step leaves boundaries,
interactions and the final disposition to the calling solver.

[348464](ci/348464.log.txt) passed 881 tests. The overlapping
[348466](ci/348466.log.txt) passed 769. The new test moves a dimer
with masses 1 and 3 about its stationary center and checks the member
centers, sites, topology and random stream. [9os](../9os/README.md)
and [9ot](../9ot/README.md) compare the poses and streams with
8159fc9 on real MPI ranks.
