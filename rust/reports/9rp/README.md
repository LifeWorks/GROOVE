# Which trajectory fields changed in the eleventh partial review

[350895](350895.log.txt) used `f84dd3f9bcb5c7699e7e7d40f34b0445293ee856` to
reconcile 9qa review 350614 with the [ninth round](../9pa/README.md).
Of 394 tables, 362 matched after the existing exclusions. Five of
the 32 changed tables are the [communication profiles](../9rd/README.md).
The other 27 have [4,332 rows](tables.tsv) and 1,328 changed rows.
No new columns were excluded.

* Of [2,043 changed cells](values.tsv), 1,901 are encounter counts.
  Every count fell. The two main history columns fell by 13,428
  and 152 across all rows. The later, remote and new partner counts
  are overlapping subsets. Repeated restarts also share observations.
* [142 digest cells](fields.tsv) changed, 100 for snapshot files
  and 42 for history lists. Compare the actual files and encounter
  records separately. A digest alone cannot identify the cause.
* [9rc](../9rc/README.md) traced 5,571 of the changes to encounters
  with an occupied peer. All measured fields outside the [seven
  columns](summary.tsv) in this comparison were unchanged.

I submitted [350839](350839.log.txt) with an unresolved driver
revision. It failed before the comparison. The replacement used the
full ledger revision. Both submissions are in [the queue](queue.tsv).

```bash
python3 -B rust/reports/9rp/check.py | diff -u rust/reports/9rp/summary.tsv -
```

The check also compares the final 9qa hashes once they are archived.
