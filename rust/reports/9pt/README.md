# Free encounter sets after the vote

[348846–348848](receipts.tsv) used `ed665a8f` with the same
`9a634163` driver as [9pr](../9pr/README.md). All 918 segments and
1,173 frame rows within 153 cuts match the old table bytes, including
trajectories, counts, states, event changes, labels and live IDs.
The [comparison](differences.tsv) removes precisely the 218 entries in
[the predeclared list](../9pr/bound.tsv). Of 561 distinct saved rows
within the cuts, 28 release and 36 turnover rows changed. All other
fields agree. This includes 1,318 contact-state records, 128 release
records and 2,181 turnover records. All 44 source tags survive.
The strict independent [recount](summary.tsv) now finds zero histories
for bound peers. [9pu](../9pu/README.md) checks the stock imports.

```bash
python3 -B rust/reports/9pt/check.py | diff -u rust/reports/9pt/differences.tsv -
python3 -B rust/reports/9pr/check.py rust/reports/9pt | diff -u rust/reports/9pt/summary.tsv -
```
