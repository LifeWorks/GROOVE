# Plane checkpoint differences across #359

The eighth round changed one table, [348480](../9oa/comparison.tsv).
The [three intervening builds](queue.tsv) reproduced both complete
endpoints and isolated both changes using the same worker driver.

| Version | PBS | Comparison |
|---|---:|---|
| `723610f7` | 348563 | [Before](before.tsv) equals 347897 and [9lt](../9lt/plane.tsv) |
| `fcf4d5f3` | 348565 | [Projection](project.tsv) changes all 432 checkpoints |
| `060a58a9` | 348566 | [Sampled positions](after.tsv) equals 348480 |

The [per-file check](compare.py) ran as [348607](review/348607.log.txt).
Each of the five runs contained [8,160 files](review/trees.tsv)
for 24 starts and 18 segments each. Every step, label and event column
in the three tables matched. Only the full and restart digests changed.
7,680 files matched byte for byte, including trajectory, count and
generator files. Both edits affected all 432 native checkpoints and
48 serial exports. The [480 rows](review/differences.tsv) identify
[504 distinct payloads](review/changes.zip) by SHA-256.

In the native files the version, model, step, generator, identifiers,
site states and remaining records all agree. The largest change in a
center component was 1.101 × 10⁻¹⁰ nm. The largest offset change
was 9.681 × 10⁻¹² nm. Serial exports changed in the coordinates and
derived complex radii, with the latter changing by at most
2.843 × 10⁻¹⁴ nm. These are [observed maxima](summary.tsv) for this
sample. Keep the [strict difference](../9oa/reviews/348612.log.txt)
and use `after.tsv` for the next common revision.

Recompute the measurements without a worker directory.

```bash
python3 -B rust/reports/9ow/check.py | diff -u rust/reports/9ow/summary.tsv -
```

For a complete regeneration, rerun the three [job commands](queue.tsv)
and the 9lt plane jobs from [9mg](../9mg/queue.tsv) and [9oa](../9oa/queue.tsv).
Update the five job IDs in `compare.py` in chronological solver order,
pin the driver and run [plane_delta.pbs](../../pbs/plane_delta.pbs) on PBS.
