# Release and contact edits over changing owner grids

PBS 360764, 360766 and 360772 passed on `e3c3b949`. For each of
[one](one.tsv), [zero](zero.tsv) and [back](back.tsv) the
[protocol](protocol.md) gives 20 paths and 220 segments.
The [summary](summary.tsv) counts 2,280 frames, 36 formations,
72 releases and 24 cross-rank decisions over repeated segments.
These totals include replayed steps and both label choices.
The distributed sequence uses a separate explicit seed after import.

Compare merged poses, species, observables, changes and decisions
with one rank at the same stage. Recheck the archived paths from
[9ug](../9ug/README.md), [9uh](../9uh/README.md) and this stage with

```sh
python3 -B rust/reports/9ui/check.py | diff -u rust/reports/9ui/summary.tsv -
```

See the [exact launch variables](queue.tsv) and [receipts](receipts.tsv).
