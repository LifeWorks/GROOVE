# Pending rigid batches in box and sphere

[349266](receipts.tsv) used `bddea2cb` and driver `3ecf92ed` for
the [registered comparison](protocol.md). All 16 starting states
passed on one rank and four ranks. Applying changes on import and
applying them at the unedited manifest agree on all eight output
channels. Each four-rank direct trajectory continued on two ranks
with two workers each from step five. [80 segments](origin_edits.tsv)
span 520 frames and [128 saved records](edit_cuts.tsv).

All step-four writers already include the first 16 added bodies.
Each final frame contains 31 members. The [summary](summary.tsv)
counts 596 retained contacts across the four step-four native cuts.
For each format, the one-rank components agree with the four-rank
and hybrid continuations. Across formats all eight pairs differ in
pose text, and six differ in complex JSON. Event, count, histogram,
observable, structure and transition summaries agree.

```bash
python3 -B rust/reports/9qr/check.py | diff -u rust/reports/9qr/summary.tsv -
```
