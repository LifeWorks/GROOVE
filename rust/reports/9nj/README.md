# Unequal successive rates in the regional solver

[348012](348012.log.txt) used the [registered inputs](protocol.md)
on `04674a527133244cf4089058dba4ec461ad68323`. All three layouts gave
the same [16,384 rows](metrics.tsv.gz), including four ranks resuming
on a changed grid. Each line contains the seed and five integers per
mode. The first integer stores state plus one in four bits per step
from least to most significant, then four f64 bit patterns give squared
displacement for pip2, ap2, clat and syn respectively.

All [14 intervals](intervals.tsv) passed the absolute margins. By step
ten serial and regional fractions reaching P were 0.48425 and 0.49011,
and fractions reaching Q were 0.10870 and 0.10522. Only **4 serial and
13 regional** starts reached R. The absolute probability gate gives
little information about relative rates for this rare event. The
largest normalized displacement difference was 0.02533 for pip2,
with interval [−0.01199, 0.06265] inside ±0.08.

The control is the default Rust serial solver. The C++ comparison in
[9nk](../9nk/README.md) uses a different mode and has one discrepant
path under #373. Keep this qualification with the interval results.
[348013](348013.log.txt) independently reran the older [9lw](../9lw/README.md)
model with the shared measurement code. The compressed data and
[ten intervals](localization.tsv) match byte for byte. [348014 and
348015](ci/receipts.tsv) passed 865 serial and 753 functional checks.
