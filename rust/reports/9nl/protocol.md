# Compatibility-mode serial control for the 9nj regional histories

For #373 retain all 16,384 pairs in [9nj](../9nj/protocol.md), the
input generator, endpoints, margins, multiplier, saved iteration, grid
change and decision rule. Change only the serial model by calling
with_serial_neighbors() before initialization. Preserve the default
regional model and its workers. Use a single new comparison on all
seeds. No resampling or pooling with 9nj. The two experiments share
their regional measurements. Keep both decisions.

Require the entire regional column to equal the archived data for
each seed. Report the number and step of every difference between
the two serial conversion histories. Count changes in squared
displacements separately. Require all 128 compatibility paths in
9nk to agree with the new serial column, including seed 58082.
For all seeds reaching R in any of the three sets of histories,
compare the compatibility trajectory with stock C++ and the two
Rust CLI modes with their respective ensemble columns in a separate
directed check. Use domain_transfer.pbs with REGION_SERIES=1
and SERIES_REFERENCE=1. A failed interval exits 1 as in 9nj.
