# A second plane encounter after a state change

Use the stateful plane switch fixture with an added alt catalyst.
The first molecule in the catalyst list reacts with U. Syn produces P,
alt produces Q. Require the second catalyst to consume the first
product, yielding U to P to Q in one order and U to Q to P in the
other. Both catalysts appear before the point in their own expressions.

Run a one-step probe with the second catalyst far away. Translate it
by the difference between its final site and the point's final site,
plus a vertical separation of 1.005 or 1.5 nm. Preserve the pose for
the given seed. If the translated starting site or center would fall
below the plane, lift the second body only by the minimum whole multiple
of 0.001 nm needed for clearance. Keep the actual lift. The first
step must produce an intermediate state. Count the second conversion
at each step. Keep the distant placements as ordered controls even
when they do not convert.

For syn and alt first, distinct and shared labels and unobserved alt,
seeds 123, 17 and 832 and two separations, run 36 preparations per
edit schedule. Use the 9mi slow and stopped edits and immediately
restore the fast second step. Check every step and both cumulative
labels for all 72 starts. Check both checkpoint formats before and
between edits and on step four. Also import the original step-one
history and return the two edited Rust histories to program 316507.
Compare an unedited original step-two restart to Rust after applying
both edits, keeping that result separate. Compare both returns and
preserve any failures at their actual stage.
