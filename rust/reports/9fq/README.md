# Deterministic point edits across workers

At `f10c0272eb38c99e760ae2bb759486a76328a064` the serial exchanges
and worker runs use the same input generator. The [matrix](workers.tsv)
covers two parents, seeds 1, 2, 7 and 123, and two orders of rate
replacement and addition. Each sequence has four edits, introducing
12 C and 12 D in separate batches. Earlier [sphere](../9fm/prefixes.tsv)
and [mixed and axial](../9fo/prefixes.tsv) controls match all four
prefixes and the final state for the 96 shared scenarios.

| Job | Models | Scenarios | Compared files | Contests | Population updates in the log |
| --- | --- | ---: | ---: | ---: | ---: |
| 318074 | Plane and soluble to plane | 32 | 7,008 | 4,098 | 0 |
| 318075 | Axial and both mixed orders | 48 | 10,512 | 4,546 | 0 |
| 318076 | Sphere with fixed and changing populations | 32 | 7,168 | 4,452 | 416 |
| 318077 | Independent lines offset in y or z | 32 | 7,008 | 1,608 | 0 |

Each scenario runs 22 segments. Thirteen compare every output file
against the corresponding serial run. The four edit checkpoints pass
from Rayon to a four-rank search, a two-rank hybrid and replicated
MPI. A split also transfers from four ranks to serial, two ranks
with two threads each and one rank with four threads. The last two
segments import identical serial text and random state in Rust.

All 1,872 paired segments matched across 31,696 file comparisons.
The extra comparison of native and text continuations matched all
files in 138 cases. In the other six, the last native snapshot lists
the A–R edge after some C–D edges. The text reader restores one pool
per reaction. For the history parent with seed 1, both orders on
the central, y-offset and z-offset lines show this regrouping.
[The recheck](measure.py) compares stable order within each release
pool and every other snapshot row. All six retain the same coordinates,
counts and random states. No claim is made about byte identity of those
six native snapshots across formats.

318078–318080 repeat both spherical tables and the axial table.
318108 at 58861ba collected the evidence. 318110 at
`d73d4d6a4160393da7dcbaf9680bf76c9008dbb5` checked the original
files. See the [commands](../../TESTING.md#point-edit-worker-replay).
