# Point contact decisions, counters and history

[370799](370799.log.txt) replayed the four fixed [370724](../9aas/README.md)
inputs on `c37cbbea` without regenerating the reference. [limits.tsv](limits.tsv)
has identical counters at steps 1 and 10 and identical SHA-256 digests of the
terminal coordinates and GSL streams in all four cases. [replay.zip](replay.zip)
contains the original Rust output of this replay, including the native
checkpoint, serial first cut and transition matrices.

The checks run after trial translation, before bond commitment. The
non-reacting neighbor guard uses the proposed centers of the partners.
A canceled visit consumes the selected draw, keeps the pair eligible for
the other endpoint, and preserves the history. The point-owner path applies
the guard before offering the vote. Only point saves with nonzero cancellation
counts use native layout 55. Serial counters retain their original order.
See [9aau](../9aau/README.md) for C++ imports and [9aav](../9aav/README.md)
for native and partition tests.
