# Soluble recapture on two and three tracks

[335998](335998.log.txt) passed the [192 registered comparisons](protocol.md)
at `42c7d46` against C++ 316507. The [table](tracks.tsv) includes
6,336 observations including time zero. The bound track, printed XYZ
and generator agree throughout. All 192 native splits and 384 serial
exchange directions agree. The largest error in bound separation at
printed precision is 9.620e−7 nm.

The [occupancy histories](summary.tsv) contain 60 starts with a
change of track, 18 with more than one change. A free interval
separates each pair of successive binding partners. The 86 transfers
include 31 A to R, 23 R to A, 7 A to S, 9 S to A, 12 R to S and 4
S to R. The last four counts include only the three-track inputs.
Keep [rapid release with competing contacts](../9jf/README.md) separate.

The [initial run](335979.log.txt) stopped after [128 complete rows](335979-prefix.tsv).
For a diagonal S coordinate the comparison used the unrounded product
of −3.5 and 0.8. [#288](https://github.com/LifeWorks/GROOVE/issues/288)
was corrected by reading the coordinates actually written to the input.
The first 128 rows are byte-identical. See [receipts](receipts.tsv),
[checks](check.py) and [reproduction](../../TESTING.md#recapture-on-three-tracks).
