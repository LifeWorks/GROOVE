# All six plane declarations compared to stock

Solver `b67fa0f2`, driver `0f6f3475`, original 316507. [348419](348419.log.txt)
and [348421](348421.log.txt) used [27 placements](protocol.md) per
edit. All six orders of U, P and Q in the template matched the
corresponding original records for all placements and both edits.
The resulting 324 inputs include the same 27 placements under each
declaration and edit. See [summary](summary.tsv).

For each placement only the species table digest changes with
declaration order. [check.py](check.py) verifies 3,240 named count
and label rows against the corresponding [9om](../9om/README.md)
history. It also verifies exact trajectory, generator, observation
and final-coordinate digests and all original verdicts. See the
[stop table](stop.tsv), [slow table](slow.tsv), [stop history](stop_steps.tsv)
and [slow history](slow_steps.tsv). The original executable returned
successfully at both cuts in all cases, including a first-declared
product. A template change during continuation is outside this test.
