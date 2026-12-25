# Alternating between Rust and original translation functions

[348290](348290.log.txt) used solver `d5d933da`, driver `8e2191b8`
and the original `8159fc9` GaussV, Complex::translate and class
methods. The [protocol](protocol.md) uses the same grids and seeded
streams for the [seven launches](../../pbs/legacy_diffusion.py)
within each layout. Across all 21 launches, C++ wrote 351 rank steps
and Rust wrote 369. Saved and restored boundaries give a further
63 records. The [783 rows](motion.tsv) include primary, halo and
generator digests after projecting the checked writer rank onto
its slab. The [1,890 comparisons](summary.tsv) all match the
corresponding fixed-layout Rust frames.

On the Rust paths there were 161, 146 and 161 changes of owner with
2, 3 and 4 slabs respectively. The dimer moved 3, 3 and 1 times.
Each layout retained exactly 63 molecules and 62 groups. All 21 paths
had a primary on every slab. [9ok](../9ok/README.md) isolates idle
slabs. [check.py](check.py) counts arrivals on one trajectory per
layout so that alternating writers and resumed sections do not
repeat the counts. The original [9lm controls](paired.tsv) also pass.

These are free translations only. Rotations, reaction selection and
the original MPI process checkpoint format remain separate.
