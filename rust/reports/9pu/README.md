# Repeat all 19 stock point imports after #396

[348849](receipts.tsv) used solver `ed665a8f` with `adaca60a`,
the [same driver and cases as 348652](../9pn/README.md).
Both seeds completed all 266 segments, including the 76 returns
from manifests. The trajectory, count, contact and bond information
across the three tables is identical, including the two encounter
weights in the `history-3` import.

```bash
for table in origins bonds contacts; do
    cmp "rust/reports/9pn/$table.tsv" "rust/reports/9pu/$table.tsv" || exit 1
done
python3 -B rust/reports/9pn/check.py | diff -u rust/reports/9pn/summary.tsv -
```
