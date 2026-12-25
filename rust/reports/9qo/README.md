# Original explicit plane origins

[349245](receipts.tsv) at `ec865b88` recovered stock
316507 files from [349186](../9qj/README.md). All 256 original
cuts from 128 seeds have a matching GSL file. Printed coordinates,
counts and labels match their serial controls after removing the
repeated terminal output. [The archive](stock.zip) includes the
shared inputs. The capture and its replay agree.

At step four, 39 seeds retain U, 53 are at P, 30 took the
shortcut and six reached Q by way of P. The [selection](seeds.tsv)
contains the first six of each kind, with the same seed at both
cuts. Use the complete 9qi sample for probabilities. The balanced
selection tests restoration of each history.

```bash
python3 -B rust/reports/9qo/check.py rust/reports/9qo/stock.zip | diff -u rust/reports/9qo/seeds.tsv -
```
