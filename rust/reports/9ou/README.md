# Original single-owner MPI outputs and unavailable returns

[348523](receipts.tsv) ran the original `8159fc9` MPI entry point
on one rank at seed 123. The two inputs differ in state transition
rates. The stock rates are retained in one run. The other uses
3,000,000 and 5,000,000 per second. Both inputs start with 108
independent particles and use a 0.1 microsecond step.

The stock MPI program did not emit periodic checkpoints. The
[PBS observer](../../pbs/rank_clock.py) called the original writers
after each iteration in a separate build in the job directory.
It reproduced all stock counts through step 12. [The archive](rank_inputs.zip)
contains both models and templates, stock counts and the 24 pairs
of rank records and GSL files identified in [direct.tsv](direct.tsv).

**The original restart comparison remains unavailable.** At cuts
2, 5 and 9 the [stock, observed and clock-adjusted runs](clock.tsv)
each produced zero return samples under both rates
([#388](https://github.com/LifeWorks/GROOVE/issues/388)). The original
parser's by-value iteration argument in
[#386](https://github.com/LifeWorks/GROOVE/issues/386) is a separate
source finding. The experiment cannot validate a corrected clock.
The six Rust commands also failed with [a pair-only option](rust-option.log.txt)
under [#387](https://github.com/LifeWorks/GROOVE/issues/387).

Use [9ov](../9ov/README.md) for the corrected importer and archive
verification. [9ox](../9ox/README.md) compares state trials on fresh
runs. Retain the original missing returns. Neither test requires
launching the original restart path again.
