# Separate the reverse rates after a conversion

[348045](348045.log.txt) used `0805511e`. The first ten cases passed.
The next [step-two observation](held.tsv) shows a free P on the fast
UP path. Its native save is identical to the 348037 cut. The test
assumed that all these points had attached by step two under
[#380](https://github.com/LifeWorks/GROOVE/issues/380).

[348049](review/348049.log.txt) repeated the 20 starts and added
eight with later binding under [the correction](protocol.md#correction-after-348045-under-380).
The solver is unchanged. Driver `7f9ca6fa` checks 18 releases and
ten negative controls. All 204 [frames](review/release_events.tsv)
retain the converted state. The U edit leaves the P bond unchanged.
The P edit releases it on the next step. Free and bound P contribute
to one cumulative conversion, and each attachment label equals its
live bond count.

All [28 starts](review/release.tsv) pass six native and six serial
checks each, as well as the 28 incoming cuts and 48 original returns.
Eight final saves are at the last step, so there is no second return
for those starts. [check.py](check.py) links every input to its 9nr
placement and verifies [the grouped totals](summary.tsv).
