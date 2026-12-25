# Worker files at the first changed comparisons

Job 358044 checked all four old and new inventories and all 136
changed directories. The first check accounted only for the primary
text copy. The scheduled copy at step 3 changes as well. Sorting
native edges without recomputing the body-dependent header also
leaves a difference. Keep the strict exit of 1 for #429.

The [archive](proof.zip) contains all eight worker tables, changed
directories and the six native reference tails. Use the [independent
replay](../9tj/protocol.md) to verify both copies and all header fields.
