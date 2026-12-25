# Edited point imports through migration and restart

[Jobs 349288 and 349289](receipts.tsv) used `d99eb5b8a56a1a7342a5d6da05959b8232186d2d`
with the solver from [9qu](../9qu/README.md). Both passed.
See the [protocol](protocol.md), [driver](../../pbs/rank_edits.pbs)
and the [box](box.tsv) and [sphere](sphere.tsv) data.

The [summary](summary.tsv) covers 44 origins across geometry,
model, cut, format and distributed seed. Their five runs each
give 220 segments and 1,448 frames. The saved comparisons span
1,272 records in [box](box_saved.tsv) and [sphere](sphere_saved.tsv).
For one direct path per origin there are 984 pending members,
298 placement retries, 120 births, 112 removals, 23 state changes,
346 associations and 117 releases. The recorded histories total
37,250, including 22 with explicit source tags.

The checks compare direct placement to placement at a manifest,
one owner to four, and hybrid tails to the step-five parent.
Both geometries include complete and partially applied inputs.
Text coverage here is limited to the plain step-one and turnover
step-one and step-four writers. Contact and disabled-channel
writers in this comparison use native saves.

```bash
python3 -B rust/reports/9qv/check.py | diff -u rust/reports/9qv/summary.tsv -
```
