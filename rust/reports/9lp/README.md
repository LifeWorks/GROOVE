# Restoring ordered C++ state-change indices

At `5604e8a1`, serial site metadata retains every matching state-change
index in declaration order. The plane point has both 10 and 12. Its
two partners each retain their own index. PBS [347135](347135.log.txt)
passed nine tests including the [original saved step](../../tests/fixtures/state_plane/catalysts-1.txt)
and [companion GSL state](../../tests/fixtures/state_plane/catalysts-1.bin)
from 347121, syn-distinct-switch-123. Dropping, swapping or duplicating
a listed index is rejected. [347142 and 347144](receipts.tsv) passed
831 serial and 720 functional tests, with overlap.

The [repeated comparison](review/receipts.tsv) retained the original
`cf8306c7` driver, 316507 binary and both [9lo](../9lo/README.md)
schedules. [347136](review/slow.tsv) and [347138](review/stop.tsv)
passed 120 original imports, 240 C++ returns and 480 native and 480
serial continuations. Slowing association retained layout 49
in 24 cases with pending contacts. Disabling before restoring retained none.
Only the 120 import verdicts changed in the two tables. These controls
exercise one nearby catalyst at a time.

```bash
python3 -B rust/reports/9lp/check.py | diff -u rust/reports/9lp/summary.tsv -
```

See [the rerun instructions](../../TESTING.md#several-catalysts-on-the-plane).
Keep the comparison with #341 alongside the corrected tables.
