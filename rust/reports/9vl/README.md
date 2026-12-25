# Mixed and axial returns after adding CD

The [launches](queue.tsv) use solver `4f27666d`, driver `49a07438`,
reference job 316507 and the [original protocol](protocol.md). Keep
the two nonzero exits in [receipts.tsv](receipts.tsv).

| C and D | PBS | Pre-existing conflict | Continued | CD seen | Exact native and serial import | Exact stock return |
|---|---|---:|---:|---:|---:|---:|
| [Both axial](axial.tsv) | [363148](363148.log.txt) | 18 | 14 | 12 | 14 | 14 |
| [C axial](axial_bulk.tsv) | [363150](363150.log.txt) | 8 | 24 | 22 | 24 | 20 |
| [D axial](bulk_axial.tsv) | [363151](363151.log.txt) | 14 | 18 | 18 | 18 | 16 |

All 40 starts below 2 nm before activation reject the new rule at
all three entries. The 56 continued paths keep the same native end
state after a split. Their C++ parents give identical count series,
final XYZ and MT streams after import. The stock return from step 3
differs on seed 11 for C axial (#442) and seed 19 for D axial (#443).
[One-step replays](../9vn/README.md) locate all six first differences
including both edit orders. Retain 50/56 as the strict return result.
