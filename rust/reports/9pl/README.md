# Distinguish reaction products from numbers of bonds

Commit `8fed8b69` added the serial point conversion, group transport
and tests. [348645, 348646 and 348647](receipts.tsv) each failed
the same new assertion in [point_origins.rs](../../tests/common/point_origins.rs).
All other spatial tests passed. The imported endpoints already
matched the four bonds in the original before the additional count
assertion failed. The [stock trace](../../tests/fixtures/network/partial.trace)
has the step-five row `0,0,0,2,2` for free and bound species.
Two A–R and two A–B dimers account for all eight points.
[#393](https://github.com/LifeWorks/GROOVE/issues/393) records the
mistaken expectation of two dimers. See [9pm](../9pm/README.md)
for the corrected count on the same solver.
