# Directional mixed planar controls

PBS 356976 on `d7c8d724` separates the two directions of the reversible
declaration in both engines, keeping the rates and particle ordering.
The [protocol](protocol.md) covers 24 completed mixed decks. All 240
frames agree on state, pose, labels, associations and the GSL stream.
The final counters record 30 forward and 16 reverse reactions.

See [9sw](../9sw/README.md) for the checker and the original single
declaration comparison. Preserve the #130 difference in the latter.
