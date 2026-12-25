# Longer lower-face references

[Four PBS jobs](receipts.tsv) at solver tag `9c8159cb` and driver
`d2ea7264` used the same original executable as 356333. All 16 runs
completed with ten C++ restart and GSL pairs. The elapsed times below
include all four seeds per job.

| Order | PBS | Time | Text and RNG archive |
|---|---|---|---|
| [One-way](forward/archive.tsv) | 356360 | 00:11:15 | [forward](forward/surface.tar.gz) |
| [Reversible](reverse/archive.tsv) | 356367 | 00:11:20 | [reverse](reverse/surface.tar.gz) |
| [Free before](before/archive.tsv) | 356523 | 00:11:14 | [before](before/surface.tar.gz) |
| [Free after](after/archive.tsv) | 356531 | 00:05:18 | [after](after/surface.tar.gz) |

[9sy](../9sy/protocol.md) verifies that every input is byte-identical
to [9st](../9st/README.md) before comparison. We omitted a longer
substrate-first run following #422 and #424. Preserve the four
ten-second limits, with Rust-only MPI controls in [9sx](../9sx/protocol.md).
