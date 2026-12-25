# Original serial checks on the P11 prefix

[349186](receipts.tsv) at `1c8e468d` with driver `b8fb453b`
checked seeds 75001 through 75128 using original 316507.
[All 128 histories](control.tsv) match the [9qi](../9qi/README.md)
serial column, stock counts, distinct labels, printed trajectory
and 1,280 generator comparisons. Each stock file has the repeated
terminal record. All native and serial-format splits, original
imports and returns at step five match.

The [prefix](summary.tsv) includes 30 direct arrivals, nine
two-contact arrivals, 51 intermediate products and 38 unconverted
substrates. This subset checks the serial controls on the same
seeds and contributes no additional ensemble samples.

```bash
python3 -B rust/reports/9qj/check.py | diff -u rust/reports/9qj/summary.tsv -
```
