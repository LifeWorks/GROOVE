# Explicit birth radius for the two-edit continuation

Keep the original refusal at 1 nm, PBS 355468 in
[9so](../9so/protocol.md). For the positive control, specify
`creationRadius = 3.5` nm in the generated child deck, beyond
the 2 nm binding radius. No other change to that probe or the
physical solver. Repeat the fixed deck and require byte-identical
results against 355459. Compare all three origins and clock vectors,
including the newly created IDs, before and after the second addition.
See [#420](https://github.com/LifeWorks/GROOVE/issues/420).
