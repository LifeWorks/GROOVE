# P11 distributed point validation protocol

Freeze this protocol before drawing the first ensemble. Use the same source
revision for all final runs. Run the deterministic regressions separately.
Each experimental condition has 4,096 equally weighted seeds, integers
1 through 4096 inclusive. Do not discard or replace any run. A missing
sample or error prevents acceptance. Archive per-seed results and the
comparison code.

## Physics controls

Use the established serial Rust point solver with its original MT19937
stream as the control for each seed. Use the pair fixture templates, 20
nm²/µs per particle, 939.993 nm reflecting box, step 0.1 µs, ten steps.
The diffusion control starts A and R at x = −100 and 100 nm, y = z = 0.
The reaction control starts at contact using pair/contact.txt and
pair/short.inp with only the dissociation rate changed to 2,000,000 per
second to observe release. The association rate stays 988.19 nm³/µs
and the radius stays 2 nm. No forced events.

Evaluate these five outcomes per seed. The bound is an absolute difference
between ensemble means in the listed units.

| Outcome | Equivalence bound |
| --- | ---: |
| Mean squared displacement of both free points at step 10 divided by 6Dt | 0.08 |
| Probability bound at step 1 | 0.06 |
| Mean bound fraction over steps 1 through 10 | 0.06 |
| Cumulative associations through step 10 | 0.12 |
| Final dimer probability | 0.06 |

With two points the last statistic determines the full distribution of
complex sizes. Each snapshot is either two monomers or one dimer. Also
test each normalized diffusion mean against 1 with the same 0.08 margin.
Report control and experimental means, paired difference, and the interval
mean difference ± 2.70 times the sample standard deviation of differences
divided by 64. Use the analogous one-sample interval for theoretical
diffusion. The multiplier gives a conservative normal approximation to a
two-sided family error of 5% across seven checks. Every interval must lie
strictly within its prespecified margin. Report any failure without tuning
bounds or adding seeds.

Repeat with one MPI rank, two ranks with two Rayon threads each, and four
ranks with one worker each. In the four-rank run save both cases at step 5
and continue from shards with a different Cartesian grid. Require exact
per-seed equality across all three distributed configurations before using
the shared statistical decision. No pooling of repeated configurations.

## Scaling

Use serially initialized, freely diffusing point inputs, 20 measured
steps and three independent timings per configuration. Strong scaling
holds 8192 points fixed. Weak scaling uses 4096 points per rank and
proportional box volume. Use one, two and four ranks with one and two
workers per rank. Split the four-rank case across two hosts. Record node
models, binding, compiler, backend, step time, blocking exchange time,
bytes, message count and maximum versus mean particle load. Use the
median over three repetitions of the slowest rank's sum of step times,
excluding initialization, output and checkpointing. Within each worker
count report strong speedup relative to one rank and efficiency divided
by ranks. Weak efficiency is one-rank time divided by elapsed time.
Report measured performance even when scaling is unfavorable.
