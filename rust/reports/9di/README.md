# Legacy XYZ after a last-step removal

The serial executable can emit two different orders for the same final
configuration. The scheduled sample precedes compaction of empty slots.
The shutdown sample follows it. In the mixed case `both-events-3` at
step 10, 15 live particles occupy 30 rows. The first header declares 34.
The two complete sets of center and site records agree.

[Issue #148](https://github.com/LifeWorks/GROOVE/issues/148) adds a
specific rule to [legacy-xyz](../../DOWNSTREAM.md#legacy-xyz). When an
earlier frame has a provably stale length from removals, a repeated
terminal step may permute whole particles, retaining the exact rows
of each center and its ordered sites. Each occurrence counts. The first
order is preserved. Reassigned sites, changed coordinates, a different
multiplicity or further samples still cause an error. Strict XYZ input
keeps its previous rules.

## Evidence on 3f3ebad

PBS 317253 passed 601 serial workflow tests and 317255 passed 512
release functional tests. These suites overlap. Job 317256 produced
the [full table](xyz.tsv) with the [replay commands](../../TESTING.md#terminal-xyz-compaction).
The first 358 rows match the [9cz archive](../9cz/README.md) byte for
byte. The rest use the [9dh serial exchange](../9dh/README.md), including
the 344 readable original C++ imports. The other 40 were rejected by
the importer before producing a trajectory.

| Source | Inputs | Retained frames | Coordinate rows | Corrected lengths | Removed repeats |
| --- | ---: | ---: | ---: | ---: | ---: |
| Previous controls | 358 | 3,734 | 41,081 | 73 | 191 |
| Original and diagnostic C++ fresh | 256 | 2,816 | 96,960 | 612 | 256 |
| Rust fresh | 128 | 1,408 | 49,576 | 0 | 0 |
| C++ reads C++ and Rust | 768 | 4,096 | 146,032 | 816 | 768 |
| Rust reads diagnostic C++ and itself | 768 | 4,864 | 173,088 | 0 | 0 |
| Rust reads original C++ | 344 | 2,208 | 74,120 | 0 | 0 |
| Total | 2,622 | 19,126 | 580,857 | 1,501 | 1,215 |

All inputs produced the expected bytes, strict CSV row count and PDB
atom count. At `ff42e34`, job 317258 verified the table against the raw
files. Among the mixed inputs, 32 repeated terminal frames differed in
order. Four came from each fresh C++ producer and 12 from each direction
of C++ continuation. The [checker](check.py) verifies the first order,
site pairing and multiplicity against the raw samples.
