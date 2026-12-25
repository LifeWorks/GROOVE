# After conversion and capture, change only the appropriate reverse rate

Use the [9nr starts](../9nr/README.md) at seed 123 in all five near
directions, D = 1 or 25 nm²/µs and declaration orders UP and PU. Keep
all 20 cases. Stop at two after conversion and binding. Require the
step-two C++ cut of 316507 to remain readable. Set the reverse rate
of U to 1e9/s with its forward rate still zero. Resume one step.
Require P to remain bound. At step three stop both P rates, save,
then change its reverse rate to 1e9/s before moving. Require a free P
at four through ten. Check the cumulative P label remains one and
each attachment label follows the live bond. Test both cut formats
at two, three and four, including both saves at three, the import
of the original step-two save and the two returns at three and four.

Run site_switch.pbs with SUITE=anchor_release and PLANE_EDIT=stop.
Preserve counts, events, generator digests, coordinate digests and
individual return verdicts. Keep any original discrepancies visible.
The high reverse rate is for testing. No inference on physical
binding constants is intended.
