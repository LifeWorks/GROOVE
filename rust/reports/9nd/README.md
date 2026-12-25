# First probability-preserving restart

Solver `49da201c` records the writer probability in v50 and checks
it against the present and immediately preceding substrate reactions.
[347900](rates/receipts.tsv) recovers all 24 rate-10 original imports
and all 24 exported serial cuts. [347902](rates/10000.full.log.txt)
stops in the first case at 10000. [347898](receipts.tsv) stops on
two of the 30 directed tests. A rotated site can have a slightly
different floating-point lever arm. See [#368](https://github.com/LifeWorks/GROOVE/issues/368),
the [partial results](summary.tsv) and [9ne](../9ne/README.md).
