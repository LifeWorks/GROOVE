# Two contact changes with neighboring free sites

Reproduce #395 with [the eight sites](../../tests/fixtures/point_types/crowded)
of PBS 348697. At step three of seed 1 the first selected A0–B5
conversion moves close to A1. The A1–B6 motion would violate the
A1–B5 separation. Preserve the first change, decline the second,
retain the two encounter histories and update only the first label.
A site with its visit already consumed remains free after either a
successful or a canceled conversion. Keep the existing visit order.

Check all 24 consecutive serial saves and restores for seeds 1, 17
and 123. Repeat the full serial and release tests and the three
[9po](../9po/protocol.md) controls with the unchanged driver. Compare
the two completed table sets and the available contact prefix.
