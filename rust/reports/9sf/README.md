# Equal-step controls around both rate edits

[353431 and 353421](receipts.tsv) used the same revised driver
`89452105` for `fb8cc61c` and `a434f77b`. All 16 prior fields agree
on each of 1,024 rows per version. The old solver still fails on 570
of the 918 accepted paths. Each failure has different template bytes
at the first edit and different reaction bytes on restoration. Both
versions match all template bytes immediately around the second edit.

On the fixed solver, 918 of 918 passed all three section checks, both
serial readers, both edits and the final native/text/GSL comparison.
Job 353421 exited zero. The same 106 original refusals remain.
[9se](../9se/README.md) accounts for all delayed template differences.
Keep the initial [nonzero comparisons](../9sc/README.md) for #412 and #414.

```bash
python3 -B rust/reports/9sf/check.py | diff -u rust/reports/9sf/summary.tsv -
```
