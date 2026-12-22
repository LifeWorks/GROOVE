# Whole-body site order and inventory revision selection

At `42fe1229f48ac6ee087cdf1681eae1e8cd7168a0` a source or sink can list
every site once in any order. Both `0` and case-insensitive `NULL` are
accepted. The resulting site records follow template order as in
`CreateDestructRxn`. The two source declarations retain their relative
order. PBS 318553 and 318554 passed 725 serial and 626 functional
checks with overlap between the suites.

| Pattern and cut | Bulk | Dual sources | Surface anchors |
|---|---:|---:|---:|
| Reverse sites, `0`, distinct labels, step 3 | 318555 | 318556 | 318557 |
| Rotate sites left one place, `NuLl` and `NULL`, shared label, step 1 | 318558 | 318559 | 318560 |

PBS 318563 checked [256 histories](counts.tsv) against [9fz](../9fz/README.md).
The six summaries, the full physical output and the serial cut files
matched the corresponding original site order. Each native checkpoint
retained its own input identity. Counts, labels, RNG, native splits,
serial reimports and returns to C++ all passed. Of the independent C++
imports, 200 matched and 56 require RX1. Final coordinates matched
254/256, retaining the two `both/replace/123` cases under #164.

[Issue #235](https://github.com/LifeWorks/GROOVE/issues/235) concerned
the checkout used for queued inventory jobs. PBS 318561 and 318562
ran the new scripts from `93eb05d` with the preceding revision above.
All [177 and 377 manifest entries](inventory.tsv) matched the requested
commit. The 23 validation inputs, 66 supported secondary inputs and
two established blocked cases matched the previous inventory.
See the [commands](../../TESTING.md#whole-body-site-order).
