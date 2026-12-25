# Original comparisons for U, P and Q starts

[348355](348355.log.txt) and [348357](348357.log.txt) used solver
`f82fa876`, driver `aee8ac5f` and original 316507. The same 72 starts
ran under both [edit schedules](protocol.md). Each schedule produced
18 U to P, 36 P to Q and 18 unchanged Q cases at step one. No later
change occurred. Both schedules have identical final output digests.
The [summary](summary.tsv) counts the two uses of each start separately.

Initial and first-step copy numbers, first observations and generator
state matched stock for each start. The four native cuts, four serial
reimports, import from stock and two continuations in stock all passed
for each edit. See [stop](stop.tsv), [slow](slow.tsv) and the two
ten-step histories [stop](stop_steps.tsv) and [slow](slow_steps.tsv).
[check.py](check.py) verifies identities at one, four and ten, all 1,440
observation rows, cut counts and original verdicts. The directed
placements test labels and continuations only.
