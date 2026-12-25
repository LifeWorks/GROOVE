# Slabs with only a ghost or no records

[348307](348307.log.txt) uses the [9oj](../9oj/README.md) solver and
driver `5984721d`. The [input](protocol.md) retains only the dimer.
The [783 frames](motion.tsv) match all 1,890 comparisons against the
Rust runs. Every step has one complete primary group and two primary
molecules. The owner changed twice on each of the three grids.
For the 16 steps per Rust path, the [idle rank counts](summary.tsv)
are 16, 32 and 48, with one ghost on 16 of those steps per layout.
No idle slab advanced its generator. [check.py](check.py) compares
the previous primary count to the current stream on each of the
seven paths per grid, including the first step after a new process
reads a saved state. The [9lm controls](paired.tsv) also pass.
