# P11 residence and exchange through a spherical boundary

Freeze before drawing samples. Take all 8,192 paired integer seeds from
31001 through 39192 inclusive. Use the unmodified
[partners model](../../tests/fixtures/compartment/partners/model.inp)
and [cross positions](../../tests/fixtures/compartment/partners/cross.txt).
Simulate ten steps of 0.1 microseconds. Six particles start at radii
23.5 or 24.5 nm around the compartment of radius 24 nm. Use serial Rust
as the control with identical starting coordinates and seed. The 9li
serial continuations include the two residents. The C++ start for these
six templates remains separate under #335.

Distributed runs use one MPI rank, two MPI ranks with two Rayon workers
each and four MPI ranks. In the last run save at step five with a
2 by 2 by 1 grid and resume on a 1 by 2 by 2 grid. Compare every
sample across layouts exactly before using the one-rank file for
inference. Each seed counts once. Any missing sample, misplaced type,
unintended bond, unreported transfer, duplicated owner or failed
restart prevents acceptance. Keep all seeds and any failed results.
Do not add seeds or widen a margin in response to the outcome.

For each of B, C, D and A in stable slot order (1, 2, 4, 5), measure
whether the type differs from the initial type after step one and
after step ten, the fraction of the ten steps spent on the other side,
and total successful transfers. Each binary or fractional outcome
has a 0.05 absolute margin. Total transfers have a 0.15 margin in
events per particle. For each of the six slots separately, compare
mean squared displacement at step ten divided by 6 D t with a margin
of 0.08, using t = 1 microsecond and D = 4, 13, 7, 4, 7, 13 in slot
order. This normalization is a common scale. We impose no free-space
diffusion law on particles that reflect or transmit at a wall.

For each of the 22 comparisons use the paired mean (distributed minus
serial) plus or minus 3.10 times the sample standard deviation of
the paired differences divided by sqrt(8192). The multiplier uses a
two-sided normal approximation with conservative Bonferroni correction
at family level 0.05. All 22 intervals must lie strictly inside their
prespecified margins. Report means, bounds and decisions per endpoint.
This separate protocol leaves all preceding decisions including #208
in place. Binding at the seam remains a deterministic control in 9lk.
