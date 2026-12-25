# One catalytic site with two or three source states

Run solver e8587376 with site_switch.pbs, SUITE=plane_series and
PLANE_EDIT=slow or stop. Use the 9mo switch input and seeds 123, 17,
832 with the original contact realignment. Keep one catalyst and its
one adapter reaction. Supply either U to P to Q, or U to P to Q to R.
Declare the conversions in path order and reverse path order with the
catalyst first on both sides. Retain the label pip2P on the first
conversion. Give further encounters distinct labels, the first label,
or no label. Keep all 72 starts, including every original failure.

Use two edits at step one. Set the intermediate rates to one or zero
then restore the active rates. Compare each native and serial prefix
and a later cut at four, the original C++ 316507 import at step one
and the two returns at one and four. Check positive-time state copies
and cumulative labels independently of the serial reference. Require
each labeled event to survive any later conversion. Require at least
one path of each length to reach its last state in each schedule.
Record the sequence of states and labels even where C++ differs.
