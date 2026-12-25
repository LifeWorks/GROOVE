# Several substrates on one catalytic site

Solver `e8587376` accepts distinct source states on one catalyst,
including reversed endpoint order. It rejects two actions with the
same pair and source state. The original one-conversion case still
uses the copy count. With multiple conversions the native file stores
per-label counters in v44. [347791](receipts.tsv) passed 29 directed
tests. [347797 and 347798](ci/receipts.tsv) passed 864 serial and 752
functional checks. The [stock comparisons](../9mz/README.md) exposed
a missing contact correction in this version.
