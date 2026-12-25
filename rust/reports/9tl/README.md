# First stateful point append validation

Jobs 358348, 358352 and 358354 exited 1 after serial continuation
and the first one-rank segment. The initial comparison requested a
new shard manifest at the first frame of a continuation. That
manifest is due only after advancing or on the terminal step.
The [repeat](../9tm/protocol.md) observes the clock at the addition
via a zero-duration segment. Retain the failed headers under #431.
