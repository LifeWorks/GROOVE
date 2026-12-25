# Competing and simultaneous explicit plane events

Extend the two-catalyst 9lo model beyond one directed contact.
Use an unmodified 316507 C++ reference and the same initial seed in
each pair. For each arrangement record the following variants.

* Two planar points separated by 80 nm. Each has a different catalyst
  1.005 nm above its active site.
* One point between two catalysts approaching from opposite lateral
  offsets of 0.40 nm and a vertical separation of 1.005 nm.
* One point facing the first catalyst. Align the other catalyst to the
  adapter's side site at 1.005 nm. In the shared-label case check both
  the conversion and the current bond under one name.

Use catalyst order syn then alt, and alt then syn. Keep reaction
order fixed. Use distinct conversion labels, a shared conversion
label and a shared conversion plus bond label. Sample seeds 123,
17 and 832, for 54 starts per schedule. Construct each starting pose
from the supplied rotation at that seed. All inputs use the original
box, molecule shapes and rates except the directed contacts. Compare
a slow or stopped intermediate rate followed by a fast schedule.

Record early and late conversion counts, active bonds and both labels
at steps 1 through 10. Keep the same native and serial cuts as 9lo.
Test every C++ import and both returns. Do not erase a trajectory or
change the comparison in response to a difference.
