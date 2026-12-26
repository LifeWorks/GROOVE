# Original compartment and MPI ownership observations

These extracts use existing raw records. Run `python3 -B rust/reports/9abs/collect.py` on the PBS archive. The CSV copies use LF line endings. Every original file is retained at its original job location.

## Exterior compartment at zero entry rate

[#13](https://github.com/LifeWorks/GROOVE/issues/13) is corrected in the C++ monomer propagation path at `8c8a86aa`. [The four starts](walls.tsv) come from 312172 with initial centers at 450, 430, 405 and 402 nm. The corrected 315649 reader continues from step 1. For the last start the original centers entered the sphere at steps 2, 7, 8 and 10 without transmission. The step-2 x coordinate changed from 399.909408 to 400.090542 nm. The corrected C++ centers remain outside 400 nm on all 36 post-cut frames, every emitted site count agrees with one exterior molecule, and the corresponding random states are unchanged. The full [wall test](../a8ac1ce55014/wall.tsv) checks another four sequences of 501 frames. [Forced crossings](../482cb62c75ac/transmit.tsv) and [multiple transfers](../16a045d51067/multi.tsv) have separate paired controls.

## C++ MPI fixed-population conservation

[#14](https://github.com/LifeWorks/GROOVE/issues/14) remains open. [312261](ensemble.csv) reports population errors on 15 of 16 four-rank histories and none at one or two ranks. The per-step CIF study at 312279 contains all 108 distinct identifiers in all 41 frames on [one](rank1.csv), [two](rank2.csv) and [four](rank4.csv) ranks. In the four-rank output IDs 65 and 77 are already duplicated at step one. The 124 centers at step 40 include 16 repeated IDs with different positions. This confirms the problem before merging the outputs. Identifying the first incorrect ownership or counting operation inside C++ remains open. See the [independent Rust comparisons](../../TESTING.md) and the [serial versus MPI evidence](../9ou/README.md).
