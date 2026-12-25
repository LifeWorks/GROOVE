# Explicit plane return with two catalysts

Start one U point. Place either catalyst first. The first catalyst
converts U to P or Q. The other one converts that intermediate back
to U. Reuse the two distances (1.005 and 1.5 nm), three seed values
(123, 17, 832), three label assignments and two edit schedules from
[9mo](../9mo/protocol.md). Stop or slow the rules at step one and
then reactivate them at the same step. Each label is independent,
shared or omitted on the second declared catalyst according to
the input. Check the count of **all** transitions in each direction
from successive occupancy rows. A return to U does not reset counts.

Check four native and four serial restarts against direct execution
plus a native restart at step two. Compare against recorded stock
executable 316507 via the same first and second imports and the
two original return runs. Report all 72 results with the strict
file comparisons. Keep the original cascade inputs unchanged when
PLANE_CYCLE is unset. Verify the longer gap even where no return
occurs. These prescribed positions do not estimate a kinetic rate.
