# Extending an occupied plane conversion graph

[347770 and 347772](receipts.tsv) used solver `25196f3f` and driver
`186495d5`. All 48 starts keep the first conversion and its counters
through both styles of addition. All reach the second product on step
two. The extra R and S branches stay unused. These runs test extending
a visited path and preserving its original reactions. They do not
measure a new catalyst's encounter probability.

[check.py](check.py) verifies 480 step records, 264 native cuts, 264
original-format cuts, 48 original imports and 96 returns. See the
[totals](summary.tsv) and [protocol](protocol.md). The 120 earlier
9ly histories from [347773 and 347775](control/receipts.tsv) match
both original tables byte for byte.
