# Two-way plane conversions and original restarts

[348947 and 348948](receipts.tsv) completed 36 starts each under the
[declared edits](protocol.md). All 144 first and second imports from
stock and all 144 returns to stock agree on the compared output
files. The native and serial reads of the four cut points passed
288 comparisons each. The five main saves per start use layout 44.

Across the [720 frames](summary.tsv), the single U point converts
96 times to the intermediate state and 48 times back to U. In 24
runs a third change follows the return. It occurs at step 4 for
seed 832 and step 7 for seed 17, both at the 1.005 nm target. Only
24 runs finish at U. The two edit schedules agree in every field
except the edit name after reactivation at the same step.

```bash
python3 -B rust/reports/9px/check.py | diff -u rust/reports/9px/summary.tsv -
```

This uses solver `38b0d8aa`, driver `3d273c98` and original executable
316507. These results cover the new input graph. Keep the historical
one-way path comparison and [#359](../9mo/README.md) separate.
