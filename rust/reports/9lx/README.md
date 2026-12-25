# New catalysts on a stateful membrane

The original parent has one converting species, so its terminal sites
identify all previous conversions. On the first addition, initialize
the original label from those sites on each owner. Later additions
preserve the counters already in the checkpoint. A new catalyst's
conversion and adapter bond must both be declared, using separate
sites. Continue to require the same parent and every addition in
declaration order.

[347361](receipts.tsv) at `43ea6344` passed 13 of 14 tests. Preserve
the incorrect layout assertion under [#346](https://github.com/LifeWorks/GROOVE/issues/346).
The [corrected test](../../tests/coupled/plane_rates.rs) checks v44
around v19 for the anchored start, and v44 around v49 for a surviving
contact. Both keep the previous layout when the extra label is added.

[347362, 347363, 347364 and 347365](review/receipts.tsv) at `109232ac`
passed 14 plane, 837 serial, 726 functional and 15 spatial rigid
tests. These suites overlap. See the [serial returns](../9ly/README.md)
and the separate [spatial schedule failure](../9lz/README.md).
