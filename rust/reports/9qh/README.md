# Deterministic workers for both routes

[349138](receipts.tsv) tested `7f318bd4` with driver `03556dd5`.
All 72 starts and 1,296 [segments](multi_workers.tsv) ran. The
[checks](summary.tsv) include 792 equal pairs of complete output
directories and 72 identical final native saves after a staged
return through a hybrid cut. The direct and serial-imported runs
matched all 360 files compared against the separate
[9qf jobs](../9qf/README.md). These are deterministic workers.
[9qg](../9qg/README.md) covers changed spatial partitions.

```bash
python3 -B rust/reports/9qh/check.py | diff -u rust/reports/9qh/summary.tsv -
```
