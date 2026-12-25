# Original lower-face conversions under a ten-second limit

[356333](356333.log.txt) at `9c8159cb` returned 1. The [status table](status.tsv)
covers all 60 processes. Each supplied the four input files. The
[archive](surface.tar.gz) has 400 [indexed](archive.tsv) text and RNG
pairs from the 40 mixed processes. Of these, 32 finished successfully.
The eight substrate-first runs printed all ten records and returned
nonzero ([#422](https://github.com/LifeWorks/GROOVE/issues/422)).
Separate those records in every comparison.

None of the 20 fully planar trials produced a cut within ten seconds.
See [9su](../9su/protocol.md) for the longer controls.
Run `python3 -B rust/reports/9st/check.py` to reconcile the status table.
The PBS verifier adds `--archive` to compare all entries and digests.
