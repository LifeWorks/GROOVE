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

## Correction after 348045 under #380

Keep all 20 original starts. For seed 123 the fast dual-state inputs
have free P at two and three as shown by 9nr. Require those ten to
remain free. Keep the ten D = 1 starts bound before the edit. Add
the eight D = 25 seed 832 cases with a first bond at step eight in
[the earlier data](../9nr/review/fast_events.tsv). Both orders use
up, east, north and south. Read the original at eight. Change U at
eight then both P rates at nine. Check release at ten and immediate
resaves at ten. Compare the C++ continuation from nine only in this
last group since there is no remaining integration step at ten.
Keep the first failed result apart from the corrected schedule.
