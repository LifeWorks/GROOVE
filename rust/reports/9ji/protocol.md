# One editable template with two fixed partners

Use the shared-cycle trimer. A(a1) can bind B(b2) or C(c1).
Remove transition recording from all three templates. Start with
one A, B and C. The target is A, B or C in declaration order
with three, four or five sites respectively. Keep two sites on
each other template. Use a 42 nm cube or 25 nm sphere. Run four
schedules per geometry and target.

* Source only. Mean 2.5 births per step.
* Loss only. Remove all eligible unbound members of the selected type.
* Both. Same source and a first-order removal rate of 1.5e6.
* Selective. Same rates, a U to P switch on the last auxiliary
  site at 2e6, P on newborns and removal of only free P bodies.

Follow [9iw](../9iw/protocol.md) for six spatial layouts. Require
144 segments and 744 component records. Check the random decisions
independently, preserve both fixed IDs, the width and type of each
new ID, legal binding endpoints and live counters. Require identical
physical results across sparse and dense output, migration, pauses
and changed rank and thread counts. Keep controls for previous
single-template, catalytic and rate-change cases.

Retain the rejected inputs from 336185 and the first implementation
from 336203, 336204 and 336207. Preserve the original 8-byte global
live count and validate fixed IDs on their assigned ranks. Check
actual newly issued IDs when simultaneous loss hides births.
