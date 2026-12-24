# P11 reactive strong and weak scaling

Register this timing experiment before submission. Keep the earlier
[free-motion comparison](../9gc/README.md), the nine statistical
protocols and the original #208 result separate. This experiment
tests one fixed trajectory across layouts. It estimates no population
mean or statistical equivalence interval.

Use the reversible A + R model from `rust/tests/fixtures/pair/distributed.inp`
with the existing rates, radii, diffusion coefficients and time step.
Keep equal copy numbers and seed 123 for all launches. Set N to the
total number of particles in a reflecting box of dimensions
(N/16, 128, 128) nm. All runs take 20 steps. Retain frame data at 0,
10 and 20, event counts and traffic on every step. Do not repartition
during the timing interval.

| Series | N for 1, 2 and 4 ranks | Threads per rank | Repeats |
|---|---|---|---:|
| Strong | 2048, 2048, 2048 | 1 and 2 | 3 |
| Weak | 1024, 2048, 4096 | 1 and 2 | 3 |

Request two separate four-core nodes. Place one or two ranks on the
first node and four ranks as two per node. Bind each process to its
thread count. Rotate the rank order across repeats, keeping the MPI
and hybrid runs adjacent and the two series adjacent. Use the existing
Open MPI TCP and shared-node transports. Record the exact solver and
driver, both hosts, CPU models, binding and placement.

Require all 36 runs, with identical merged coordinate and partner
digests and global dimer, binding and release time series at equal N.
Check that particle count stays at N, each accepted bond increases
the dimer count by one, and each release reduces it by one. Require
both types of event for every run. Check reciprocal A–R bonds at
2 nm to 1e-8 nm on retained frames. Require cross-rank associations
and migration of bound pairs across the multi-rank series. Require
the exchange profile to account for two all-to-all calls per route
and two all-gather calls per scalar convergence round, with no MPI
gather or broadcast. Preserve any failure as a separate result.

For each repeat sum the 20 measured step times on each rank, then take
the slowest rank. Report the median across all three repeats and
the range. No warm-up or outlier exclusions. For fixed thread count,
strong speedup is T1/Tp, strong efficiency T1/(p Tp) and weak efficiency
T1/Tp. Report communication and exchange wait as fractions of summed
rank step time, total message bytes per repeat, and the maximum over
steps of the busiest rank's particle count divided by N/p. Preserve the
per-rank data for all repeats including the independent runs at N=2048.
Do not assume a minimum efficiency or predict scaling beyond two nodes.
