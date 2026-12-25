# Mixed free changes and contact conversions

Repeat [9ri](../9ri/protocol.md) on the [9rq inputs](../9rq/README.md).
Verify the 183 occupied cuts first, then all remaining original saves.
Require every cut to preserve states and link IDs, labels, coordinates,
association counts and GSL streams, and both native and serial tails
to agree. Independently require every Rust cut to reproduce its
native final state. Report failures separately even when the writer's
original coordinates overlap. Retain both rankings of a reversible
reaction in the input and product templates under #409.

Also run MIXED_CHANGES=0 on the earlier 9rg archive. Compare every
row with 9rm including the six original overlap refusals. Preserve
the strict result in addition to the matched rows.
