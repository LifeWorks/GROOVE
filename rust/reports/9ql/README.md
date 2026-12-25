# Serial rigid checkpoints as distributed origins

[349232](349232.log.txt) at `5ab12e5b` passed 64 space tests
and the [MPI grid checks](space.tsv). [349233](349233.log.txt)
passed 912 serial tests. [349234](349234.log.txt) passed 793
release tests. The sets overlap.

[Two new tests](../../tests/common/assembly_origins.rs) exercise
a failed rank-zero load and a bound trimer crossing from serial
to spatial execution. Both native and text imports recover the
step-one bond. Each run releases it and matches the one-rank
component records at steps five and ten. The cut at five was
written on four ranks and read on two. Missing coordinate, native
and text files preserve the root cause and inform every peer.

The command uses a new seed and the absolute iteration of the
imported snapshot. Existing source and rate-prefix requirements
of the serial readers still apply. [9qm](../9qm/protocol.md)
specifies the separate real MPI comparisons.
