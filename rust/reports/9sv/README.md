# Initial lower-face conversion run

At `2b4dc25e`, PBS 356690 stopped during model selection. Both output
tables have only headers. The GUI deck supplied `overlapSepLimit` and
the loader chose the rigid compiler for a centered planar point. Serial
356636 and functional 356641 reproduce the same failure in the new
test (exit 101). The 69 distributed tests in 356630 passed.

Keep these receipts for #423. The [repeat](../9sw/README.md) uses
the same [protocol](protocol.md) and input archive after the loader fix.
