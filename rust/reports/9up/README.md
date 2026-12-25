# New compartment bonds across changing grids

On `526c30a6` job 361426 passed all [260 segments](segments.tsv)
from [20 paths](protocol.md). Keep the [launch](queue.tsv) and
[receipt](receipts.tsv) alongside the [141 transfer events](transfers.tsv).
The independent one-rank intervals have 16 existing and 16 new
formations. All 32 released after the stop edit. Their matched
distributed sequence had 16 cross-owner formations, eight for
each contact group, and 24 linked migrations. No formation came
from the separated control. Zero-duration changes and the step-eight
continuation preserve the corresponding intervals.

The following checks the paired segments, rates, contact accounting,
nine merged tables per matching interval and the [serial cases](../9uo/README.md).

```sh
python3 -B rust/reports/9up/check.py | diff -u rust/reports/9up/summary.tsv -
```
