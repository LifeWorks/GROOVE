# Distributed fixed-to-changing rigid populations

Start from two soluble types on one and four ranks. Run to step 1 with
and without an A–B bond in a box and a sphere. Preserve the original
A and B positions and site states through a rate edit followed by a C
addition. Introduce two or three whole-body sources and zero to three
losses alongside the A–C contact. Use [9kd](../9kd/README.md)'s
six rule combinations with B as the first source template and C as
the switch template. Retain declaration order, selective losses and
shared observations.

Compare a direct application to an immediate intermediate resave. Include
NRAM1, NRAM3 and NRAM4. Drive the same hold, fast, stop and restore
sequence on changing rank grids with MPI and hybrid runs. Independently
recompute all created and removed IDs and their type assignments, check
bonds and counters against the shard records, compare per-component
digests and merge all seven output families. Require equality between
equivalent branches irrespective of rank count, rebalancing and file
prefixes. An immediate save must leave the physical step unchanged.
Archive input files, early and late cuts, rank records and event tables.
Repeat continuations on independent grids from Git without the producing
directory. Preserve any initial failure and its issue separately.
