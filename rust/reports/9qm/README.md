# Repartitioning seven serial body models

[349239](receipts.tsv) at `5ab12e5b` with `87407c83` used each
serial model at two cuts in two formats. All 28 starts passed the
serial end count and initial pose comparisons. The [84 segments](rigid_origins.tsv)
span 644 [frames](origin_steps.tsv). The one-rank and four-rank
outputs match independently per input format. Every four-rank run
continued from step five on two ranks with two workers per rank.
Each tail agrees with its unbroken history.

Among 14 distinct cuts, eight held an initial bond. Counting the
single-rank native references once gives 31 formations and 37
releases through step ten. The [cross-format comparison](summary.tsv)
identifies pose text differences in all 14 pairs and complex JSON
differences in ten. Counts, label counters, changes, histograms,
CIF and transitions agree wherever present. Preserve the digest
differences when measuring their numerical size.

```bash
python3 -B rust/reports/9qm/check.py | diff -u rust/reports/9qm/summary.tsv -
```
