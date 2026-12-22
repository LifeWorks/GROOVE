# Stateless rigid bodies, two sources and anchors

The [case table](counts.tsv) covers 128 histories under three label
schemes. The solver is `f59d9176cf3306bdfcc856eca7d590251320b304`.
Use the [test commands](../../TESTING.md#rigid-source-and-removal-observations)
and [checker](check.py) to repeat them.

| Histories per scheme | Distinct, cut 3 | Shared, cut 1 | No labels, cut 3 |
|---|---:|---:|---:|
| One source with or without removals, 48 | 318392 | 318423 | 318425 |
| Two sources, 32 | 318427 | 318430 | 318433 |
| Small and clustered anchors, 48 | 318435 | 318437 | 318439 |

The table counts exclude the CSV header. Runs 318239–318241 exposed
the earlier counting error in [#223](https://github.com/LifeWorks/GROOVE/issues/223).
The initial coordinates for held, near-wall and other fixed arrangements
come from the matching seed. The original fixtures used the same frame for
different seeds. In the first common regression six drivers stopped there.
The corrected driver then exposed [#225](https://github.com/LifeWorks/GROOVE/issues/225).
When a creation precedes a reversible reaction, numbering by reaction class
can change the serial product ID. Preserving declaration order fixed the
20 failing creation imports. [#226](https://github.com/LifeWorks/GROOVE/issues/226)
also preserves the original product order during subsequent rate edits.
On `4308a356040b7f5eec19f77193cd54226d947069`, 318481 reproduced the
48 distinct-label bulk rows and all six Rust output files per row.

All schemes recorded 170 creations and five losses each. Copy numbers,
trajectory, final coordinates and RNG state were identical **between label
schemes** for every history. The checker reconstructs the population from
unbound sites and native IDs at the cut and end. It checks the recorded
observables in both serial snapshots, compares the native continuation with
the direct run and checks the reimport of the Rust export.

* All 384 native continuations, serial returns and exported readbacks passed.
* 300 independent serial imports passed. Every one of the 84 models with
  removal required RX1 on import. The reference snapshots lack this record.
* Against the original C++ run, all 384 copy-number and RNG comparisons
  matched. The coordinate comparison matched 381. The three differences
  are one replacement history, seed 123, in all three schemes. Keep this
  case separate when evaluating [#164](https://github.com/LifeWorks/GROOVE/issues/164).

318484 collected the evidence. 318486 rebuilt the table from the raw files
and verified [its digest](tables.sha256).
