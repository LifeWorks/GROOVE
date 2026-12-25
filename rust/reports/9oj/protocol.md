# Stochastic translations with live slab handoff

Use the original step-20 fixture pair and the 9lm slab geometry.
Relocate each complete group so its lowest-ID member starts 0.125 nm
from an internal slab plane, alternating the two sides. Assign planes
cyclically by sorted complex ID. Keep the original group diffusion
coefficients, except hold the y axis fixed for every third group.
Set the step duration to 0.125 microseconds. Use one MT19937 generator
per slab, with seed 123 plus rank. Sort groups by global ID before
drawing the nonzero axes, independently of their order of arrival.

Launch two, three and four slab owners with one paired motion process
per owner. Compare an all-Rust path, an all-C++ path and a path that
alternates C++ at odd steps and Rust at even steps. Compute all
16 steps. Repeat in separate processes with C++ through six then
Rust, and Rust through seven then C++. Each new process reads the
previous primary records and generator. Rebuild the halo on input.

At every step compare all primary coordinates, sites, class fields,
ghost groups, and generator states to Rust on the same layout. Check
the physical writer before projecting its rank to a slab for the
comparison. Count actual changes of primary owner, including the
dimer. Preserve empty owners. Compare restarted paths at the cut and
all subsequent steps. Keep the original 9lm translation, split and
rejoin controls in this job.

This isolates the translation substep in free space using
Complex::translate and GaussV from 8159fc9. It does not cover rotation,
reaction selection or an original MPI process restart. Different slab
counts use different streams. There is no expectation of a trajectory
match between layouts.
