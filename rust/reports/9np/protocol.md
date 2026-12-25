# State-dependent attachment after a free point conversion

Use the explicit four-template model, one copy of each, in serial
neighbor order. Set the AP2 diffusion to 0.001 nm²/µs and angular
diffusion to 0.0001 rad²/µs on all axes so a supplied near contact
can survive the first step. Set the P attachment rate to 1e7 and
the off-rate to 1 per second. Leave the conversion at 1e7. Compare
P alone with U followed by P and P followed by U, with the U on-rate
zero in the two-product inputs. Use separate attachment labels.
Repeat seeds 123, 17 and 832 and six placement targets. Keep all
outcomes and record the achieved step-one distances.

For each seed use the original switch coordinates or the earlier
rotation alignment. Measure the free AP2 pose after one step in
a distant trial. At that step target a gap of 1.005 nm vertically
or tilted 0.3 nm in either direction along x or y. The sixth target
is 20 nm above the point. Translate the original AP2 center and round
it to 0.001 nm, lifting only to accommodate the initial AP2 shape.
Do not assume the actual gap agrees with the target.

Compare ten steps with original C++ 316507 for all 54 starts. Check
each frame for exactly one free or bound point and a cumulative
conversion count, including the bound P product. Require at least one
P attachment in each declaration order. Check native and serial splits
at step two and imports of the stock cut. Return each export at step
two and check all remaining generator states. Retain the original
records if any method reports differences. Run site_switch.pbs
with SUITE=state_anchors and PLANE_EDIT=stop. No rate edit is applied.
