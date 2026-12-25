# Rigid turnover handoff with gaps in live IDs

[349275](349275.log.txt) stopped while reading the
[first empty cut](empty.rsdat). The driver missed the last two
association counters in v44. [#400](https://github.com/LifeWorks/GROOVE/issues/400)
tracks that reader correction. [349278](receipts.tsv) on `bddea2cb`
with `9e8ae075` completed [160 segments](population_origins.tsv)
and [840 checkpoint comparisons](population_cuts.tsv). The 960
frames include 5,804 member appearances.

Across 20 original cuts, 12 contain a retired ID, including four
empty cuts. Native and text each recover the original state and
signed counts. For the 20 unbroken native continuations, the
independent stream checks cover 296 births and 174 removals.
No empty model reused a retired ID. Every four-owner run and
changed-rank continuation agrees with its one-owner reference.
Across formats the [16 nonempty cuts](summary.tsv) differ in pose
text only among the seven merged output channels.

```bash
python3 -B rust/reports/9qs/check.py | diff -u rust/reports/9qs/summary.tsv -
```
