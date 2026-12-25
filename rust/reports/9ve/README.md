# New AB binding across owners during C turnover

[362336](box.tsv) and [362338](sphere.tsv) used the [distributed
protocol](../9vc/protocol.md) with `DELAY_AB=1` on `5693d2cb`
and driver `00c9a191`. All 468 segments and 1,260 frames passed.
All 18 four-rank paths starting at step zero formed the new bond
across owners. It persisted to the release edit. Thirty-six
release events and 27 migrations with bonds count repeated layouts.

Replay the [checker](check.py) on [eight archived
tables](summary.tsv) to verify the serial and distributed results
including the [original order](../9vc/README.md).

```sh
python3 -B rust/reports/9ve/check.py | diff -u rust/reports/9ve/summary.tsv -
```

See [queue](queue.tsv) and [receipts](receipts.tsv).
