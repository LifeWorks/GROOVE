# Reversible attachment to a moving membrane point

[347328](347328.log.txt) used `9c0b188b` after the
[protocol](protocol.md) was fixed in `07c3f5ae`. All ten
[paired intervals](intervals.tsv) lie within their prespecified limits.
The largest relative use of a limit was for the number of joins.
Serial averaged 1.03113 and spatial 1.04993. The paired interval
[−0.01365, 0.05125] remained inside ±0.08 events per trajectory.

Each [sample file](metrics.tsv.gz) was compared uncompressed on PBS.
All three SHA-256 values were
`434497d2b7e33a9918adeefb2300dcc816bac8cfdcb08e80263ea0211e975fcf`.
The two-rank run used two Rayon workers per rank. Four ranks saved
and restored each of the 16,384 starts after five steps on a different
grid. The three layouts represent the same set of paired trials.

Each row starts with the seed. For each of serial and spatial Rust the
next four numbers are the ten-bit occupancy record (bit zero marks the
first step) and the f64 bit patterns of final squared displacement
for A, B and M. The [comparison](compare.py) recovers launches and
releases from the occupancy changes. The [experiment](../../hybrid/examples/domain_localization.rs)
checks those changes against each distributed event at its original
step. Only nine final statistics per rank are combined for the study.

See [commands](../../TESTING.md#paired-membrane-ensemble), [inputs](inputs.sha256),
[submission](queue.tsv) and [receipt](receipts.tsv). This experiment
covers a single reversible attachment geometry with a distant third
particle. Keep the 9lv multi-template checks and #208 separate.
