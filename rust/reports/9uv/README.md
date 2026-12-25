# Conditional trimers with two new binding products

PBS 361887 and 361892 passed the [protocol](protocol.md) on `366f9aad`.
[Box](box.tsv) and [sphere](sphere.tsv) each have 54 paths with
three width and state combinations. AB is present from the beginning.
Adding AC and CB together or in separate files kept nine existing
bonds per shape. At step three each shape had 18 bonds across all
paths. All had released by step six.

All 54 fresh comparisons, 756 native paths, 756 Rust reads of serial
files and 324 C++ returns agree. The references are 317103 for the
box and 311745 for the sphere. See [launches](queue.tsv),
[receipts](receipts.tsv) and the [delayed AB case](../9ux/README.md).
