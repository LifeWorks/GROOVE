# Numbered output on the retirement step

[337502](337502.log.txt), [337510](337510.log.txt) and
[337521](337521.log.txt) rebuilt both serial controls on `b0c5033`.
All 12 result and cut tables matched [9jt](../9jt/README.md),
[9jm](../9jm/README.md) and [9iz](../9iz/README.md) byte for byte.
The [protocol](protocol.md) changes the output time within the step
only for tagged rigid histories that have just lost a member.

[337765](337765.log.txt) used driver `9e635f1` on 337502. All
[2,112 numbered structures](structures.tsv) match the corresponding
RX1 members and XYZ order, including 184,750 centers and sites within
the rounding of each writer. The [summary](summary.tsv) gives 164
corrected XYZ lengths and 70 corrected permutations. Those totals can
overlap. The [4,032 frame decisions](frames.tsv) retain each earlier
count, coordinate multiset, ID and generator decision. Fresh and plain
runs preserve their original output, including #7.

For the [step-zero tagged cases](order.tsv), 15/48 standard and 29/48
diagnostic runs match counts, generator and final XYZ, compared with
5/48 and 11/48 when starting without a tag. [9ju](../9ju/README.md)
and this comparison leave #164 open after #303. The tagged step-zero
diagnostic still has 19 cases with motion differences.

Use `python3 -B rust/reports/9jv/check.py | diff -u rust/reports/9jv/summary.tsv -`
to reproduce the summary from Git. The [PBS arguments](queue.tsv)
specify the source for the structure comparison.
