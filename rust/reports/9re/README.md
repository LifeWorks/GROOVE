# Cross-language replay with contact source channels

[349460 and 349461](receipts.tsv) ran both original protocols on
[the PC1 writer](../9rb/README.md). All [1,600 import rows](exchange.tsv)
and [2,880 return rows](return.tsv) are byte-identical to their respective
earlier tables. This includes the label, RNG and state differences from
the unmodified controls. The C++ readers accept the added tail.

349460 exits 1. The three original box pairs from #402 remain rejected.
349461 exits 0. This does not establish a match with the unmodified
C++ integrator for every frame. See the [import verdicts](../9qy/README.md)
and [return verdicts](../9qz/README.md).

```bash
cmp rust/reports/9re/exchange.tsv rust/reports/9qy/exchange.tsv
cmp rust/reports/9re/return.tsv rust/reports/9qz/return.tsv
```
