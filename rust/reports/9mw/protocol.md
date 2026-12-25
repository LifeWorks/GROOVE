# Calibrate in the same region as the second site

Keep 9mv and all its criteria, including the 0.001 nm placement limit.
For #361 add one initial one-rank step at the approximate location
given by the 9mv probe. Adjust only the supplied center once, moving
the measured tip on step one to the requested displacement above the
plane site. The far and close placements both need this correction.
Use the same starting rotations and seed for every run. Never select
or change an input based on whether the second reaction occurred.

Set CASCADE_CALIBRATED=1 in addition to the 9mv variables. Retain the
placement table, every segment and all events. Verify both orders
under both edits and the original criteria of 9mu and 9mv.
