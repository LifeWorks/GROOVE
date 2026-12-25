# Exact point centers and interleaved binding products

[349898](349898.log.txt) ran the [9rk protocol](../9rk/protocol.md)
on `13c615e0fef8ec823041b3e134b0d48c033e1572`. All [320 cuts and tails](ordering.tsv)
match byte for byte. See the [paired check](../9rk/check.py).
349908 passed 920 serial tests. 349916 passed 800 release tests.
These runs overlap.

Where two binding pools are interleaved, the trailing `PB1 n p0 ...`
record gives the product of each bond in insertion order. The reader
takes the next entry from the corresponding original pool. A product
sequence already in order needs no marker. All 18 reordered cuts
use the extra record. As before, stock files carry only the
within-product order. [#405](https://github.com/LifeWorks/GROOVE/issues/405)
covers the seven original tail mismatches in the box.

Point centers and their coincident sites reuse the same decimal
coordinates. Only a component that changes on reading twenty fixed
decimal places switches to scientific notation.
[#408](https://github.com/LifeWorks/GROOVE/issues/408) covers the
remaining spherical tail. The two [tests](../../tests/gui_pairs.rs)
exercise a wrong product, missing bond and altered reverse number.
