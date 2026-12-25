# Recount every changed point addition from the peer map

[PBS 349443](receipts.tsv) applied the [protocol](protocol.md)
to 348718 and 348719 (9pa) and 349322 and 349323 (9qa).
The [driver](../../pbs/point_history_audit.py) checked all
576 rows. The only changed fields are the two history totals in
71 dynamic segments. The four output digests, including every
frame and event, are identical throughout.

[608 saved steps](frames.tsv) in 144 dynamic segments cover
1,592 rank shards in each round. Reading only the previous
ownership and partner maps predicts exactly [5,571 removals](removed.tsv).
Every upper peer is in a bound pair and every lower endpoint
remains free. The old set contains 48,926 histories, the new
set 43,355. All remaining distances, weights and source channels
agree exactly, as do every batch start, component and coordinate.
The counts include repeated layouts and overlapping continuations.

This verifies the change introduced for #396 in [9ps](../9ps/README.md).
Keep both strict table differences. The [summary](summary.tsv)
separates the two geometries.

```bash
python3 -B rust/reports/9rc/check.py | diff -u rust/reports/9rc/summary.tsv -
```
