# Reading the free lipid trajectory

At `b836984f`, [370328](370328.log.txt) exercises the state sequence and unoccupied surface from [370289](../9aak/README.md). The reader maps two lipid state columns and one soluble site. At each step one A contributes two XYZ records. The test invokes `nerdss-data legacy-xyz` with the emitted count table and checks the full trajectory byte for byte. A serial archive with an inconsistent state total is rejected separately.

The [first strict serial check](370334.log.txt) stopped during Clippy in the site label reader. This is #516. See the [corrected check](../9aam/README.md).
