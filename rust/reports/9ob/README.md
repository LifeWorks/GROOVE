# Starting both third-channel particles on the outside

[348117](348117.log.txt) repeats [9ny](../9ny/README.md) with the
same solver `06c6a677` and [protocol](protocol.md) at driver
`c660fe6b`. The initial E pair and zero copies of F produce three
E to F changes and no F to E change. Across the 48 starts the
original routes show 75 A to B, 82 B to A, 42 C to D and 43 D to C
changes after step one. None of the E or F IDs changes after the
third route closes.

All 384 native, 384 serial, 24 fresh stock imports and 96 stock
returns pass under the same conventions. The counts in
[summary.tsv](summary.tsv) retain each population order and the 24
original bonds across all starts. [check.py](check.py) joins all
480 label frames in [history.tsv](history.tsv) to the original
[batches](batches.tsv). Repeated frames and paired seeds are
dependent observations.
