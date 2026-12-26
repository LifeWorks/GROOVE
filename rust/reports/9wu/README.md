# Existing cuts after parked surface and conditional fixes

[366133](366133.log.txt) at `edc078a3` read 123/127 archived C++ cuts
at the stored step and produced a native cut for each success. The
[four remaining records](archives.tsv) are inside, outside, pair1_held
and pair2_cycle. They have no TX1 marker and require their original
compartment input under [#25](https://github.com/LifeWorks/GROOVE/issues/25).
Their [explicit-model test](../../tests/coupled.rs) compares the
saved next GSL state, a native cut and a re-export. See [raw inventory](archives.tsv.gz)
for empty diagnostics shown as a dash in the display table.
The archived first deletion uses the serial visitation mode as in
[9wp](../9wp/README.md). The inventory is not a full trajectory comparison.

All six [standalone tests](../../tests/standalone.rs) passed, including
the next C++ generators on the network, bridge and transfer fixtures
and next positions on the two conditional fixtures. The job exited
101 on two clippy diagnostics for TX1 group iteration. See
[receipt](receipts.tsv), [launch](queue.tsv) and [9wv](../9wv/README.md).
