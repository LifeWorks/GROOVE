# Mixed soluble turnover in the serial solver

[9ji](../9ji/README.md) selects one template for creation or removal.
The [serial protocol](protocol.md) covers 48 starts per geometry
with four seeds and two cuts per start. All 192 distinct native
continuations and Rust reimports of their RX1 exports pass. The
box diagnostic repeats the same 48 inputs.

| Control | PBS | Fresh | C++ to Rust | Rust to C++ |
|---|---:|---:|---:|---:|
| [Box 316507](box.tsv) | 336296 | 20/48 | 24/96 | 49/96 |
| [Box 317429, #105 and #106](diagnostic.tsv) | 336298 | 20/48 | 24/96 | 49/96 |
| [Sphere 311745, creation only](sphere.tsv) | 336297 | 10/12 | 23/24 | 21/24 |

Fresh agreement requires matching headers, count histories, random
states and final coordinates. Each box reference matches 12/12
creation-only starts and 8/12 removal-only starts. Neither matches
the 24 starts combining creation and removal. The first different
step can change between builds. Keep the original rows and #164.
All 72 cuts per box build with a removal rule require RX1 on import.
See [#295 and revised returns](../9jk/README.md).

The remaining 36 sphere starts have only native and Rust reimport
checks (#232). On seed 17 with creation alone, the first different
generator state is at step 5 for A and step 7 for B (#296).
[Summary](summary.tsv), [receipts](receipts.tsv) and
[reproduction](../../TESTING.md#mixed-soluble-turnover).
