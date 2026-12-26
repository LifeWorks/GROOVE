# Import a serial archive without the original model

[366119](366119.log.txt) on `9bc35703` passed all three
[controls](../../tests/standalone.rs). They cover a scheduled state model
with a paired generator and a native split, a bound pair with and without
a rate edit, and saved point encounters plus a rigid pose. The comparison
uses the conventional model and the same coordinates, counters and GSL
source. The remaining unused test helper warning was addressed in
[9wm](../9wm/README.md). See [options](queue.tsv) and [receipt](receipts.tsv).
