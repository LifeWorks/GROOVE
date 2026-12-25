# Serial exchange across different source and sink templates

Run the [protocol](protocol.md) on `db82893` with driver `a9f0fce`.
[337105](337105.log.txt) and [337114](337114.log.txt) cover 48
[box](box.tsv) and 48 [sphere](sphere.tsv) starts. All 192 native
continuations and the corresponding RX1 imports back into Rust
reproduced the uninterrupted histories. The [diagnostic box](diagnostic.tsv)
reuses the same Rust starts. Sphere removal in C++ remains open (#232).

[337211](bridge/337211.log.txt) used driver `a109658` to rebuild
the serial program and the separate diagnostic for #105 and #106.
Both emitted 576 expected tags on Rust to C++ continuations. The
[summary](summary.tsv) uses 48 fresh histories and two cuts per
history at steps 2 and 6 for each box comparison.

| Control | Fresh matches | C++ to Rust | Missing RX1 | Refused | Rust to earlier C++ | Rust to rebuilt C++ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Standard](bridge/standard_cuts.tsv) | 5 | 21 | 54 | 21 | 33 | 40 |
| [Diagnostic](bridge/diagnostic_cuts.tsv) | 11 | 55 | 41 | 0 | 59 | 76 |

Rebuilding with ID tracking recovered 7 and 17 continuations
respectively, with no previously matching case lost. Fresh runs
still exhibit #164. The [order comparison](../9ju/protocol.md)
distinguishes a permutation from changes in coordinates and draws.

Use `python3 -B rust/reports/9jt/check.py | diff -u rust/reports/9jt/summary.tsv -`.
The recorded [serial](queue.tsv) and [bridge](bridge/queue.tsv)
arguments identify the separate standard and diagnostic controls.
