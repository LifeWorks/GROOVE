# Two new lower-face types and independent rate edits

PBS 359991 ran `71b57887` with driver `f59763b5`. All eight seeds
passed. See [protocol](protocol.md) and [segments](segments.tsv).

At steps 1, 3, 4, 4 and 10, each serial stage agrees byte for byte
between native and serial text starts with the corresponding generator.
The immediate first addition and immediate rate change save a v52
checkpoint without advancing the clock. The last two edits applied
together give the same final native, text and generator files as
the two-stage edit.

The rank stream starts independently at step one from either writer.
All 96 segments, 312 frames and 2,800 particle rows pass the state,
count, coordinate, partner, class and label checks. This includes
repeated starting frames, changed grids and a final reload. Each C
particle changes state once and both new types stay on the lower
face. Taking one path per seed (`one`, `extra`, `tail`) gives five
3D, one mixed and two planar formations and ten 3D releases. This
fixture does not exercise mixed or planar releases after addition.
For those classes see the separate [9tx](../9tx/README.md) histories.
