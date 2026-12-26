# Reproduction of the published decisions

[374486](374486.log.txt) used commit
`a438df52076adeb0eae3971d7173446e7c5bde77` and the
[Git-only reviewer](../../pbs/review_candidate_tables.pbs).
[374477](../9abz/README.md) first computed the decisions. This run
independently regenerated the published [43-row explanation](../9va/differences.tsv)
from the archived tables and required an exact byte comparison.
It also checked all 594 scheduler and shell outcomes, including 26
nonzero statuses and nine earlier attempts recorded separately.
The [receipt](receipts.tsv) is zero. Neither review changes the strict
exit codes recorded by [374460 and 374461](../9va/reviews/receipts.tsv).
No producer was run again.
