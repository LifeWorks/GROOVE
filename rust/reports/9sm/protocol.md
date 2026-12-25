# Preserve single-label switch counts after the initial header

[9sk](../9sk/protocol.md) wrote both serial origins with the correct
model identity. Its six separate-label paths agreed before the shared
case exposed [#418](https://github.com/LifeWorks/GROOVE/issues/418).
Use the original [9sg inputs and comparisons](../9sg/protocol.md).
Check no sample at time zero for a multi-label header and a literal
zero at time zero for the single shared label. Retain the full internal
baseline at every subsequent sample, including first samples of a
continuation. Check the serial writer's time series as well.
