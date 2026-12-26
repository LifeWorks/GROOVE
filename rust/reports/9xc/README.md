# Native versus reconstructed site offsets

[366801](receipts.tsv) retains the full [29/30 module result](module.txt)
at [88a8e5c7](queue.tsv). This diagnostic preserves the exact assertion
from [366786](../9xb/README.md). The digest and seven relative coordinate
tokens differ. The [serial writer](../../src/export_assembly.rs#L244)
computes absolute positions, and the [reader](../../src/legacy_assembly.rs#L707)
subtracts the center to recover offsets. The largest observed component
difference is less than 2e−16 nm. The digest covers the whole native body.
See [#463](https://github.com/LifeWorks/GROOVE/issues/463) and the separate
[verification](../9xd/README.md).
