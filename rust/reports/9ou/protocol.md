# Restart clock in the original MPI entry point

Build unmodified 8159fc9 with Open MPI. Use the 108-particle
unimolecular_reverse example at its stock and accelerated rates.
Run twelve steps with seed 123 on one rank. Retain both stock runs
and a PBS-only observer calling the original write_restart and GSL
writer after each step. Check the observed counts against stock.
The observer is needed because periodic output is disabled.

Use the original records at steps 2, 5 and 9. Copy them as
restart.dat0 and rng_state_0 in separate fresh directories. Run the
unmodified executable, the observer, and the observer with one change
in the MPI caller to adopt params.itrRestartFrom. Keep all returns.
Record the iteration in the startup checkpoint, the first and last
time, sample count, equality to the direct suffix, and the first new
generator state where available. For a valid cut k expect a startup at
k, then exactly the remaining 12-k advances. Use a separate Rust import
on the same input and RNG state and retain its outcome independently.
Rust's serial endpoint is 11. The MPI endpoint on this example is 12.

Keep the complete first-rank original observations for potential
subsequent conversion tests. This single-owner control cannot establish
the ownership of overlapping records in multiple process files.
