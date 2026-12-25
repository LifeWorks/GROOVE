# Combined changes to creation, loss and pair rates

[335836](335836.log.txt) ran `1de75e3` with driver `599fed0`.
The [protocol](protocol.md) fixes six configurations, each with 18
segments and 40 NRAM4 checkpoints. The [108 intervals](combined.tsv)
and [240 checkpoints](combined_components.tsv) compare direct resumes
with immediate saves after each input prefix. Both geometries gave
the same population counts across these particular schedules.

| Sites | Initial condition after step 1 | Held through 4 | Active at 7 | Stopped at 10 | Reopened at 10 |
|---|---|---:|---:|---:|---:|
| 5 | No survivors | 0 | 7 | 0 | 14 |
| 6 | One bonded pair | 2 | 9 | 0 | 16 |
| 7 | Two pending contacts | 2 | 7 | 0 | 14 |

At step 7 all six cases still have two pending contacts. Turning off
binding removes those records even if the same step reopens the pair.
The two final columns are different schedules. See [the table](summary.tsv)
for the corresponding counts in each geometry.

[335843](review/335843.log.txt) read the four-rank files preceding the
edits and the three-rank files after the immediate saves. It applied
the same four input files to both prefixes. The new one-rank, hybrid
and four-rank runs reproduced the expected seven output categories
in 36 continuations and 108 component digests. [335837](335837.log.txt)
and [335838](335838.log.txt) reproduced both original [9iw](../9iw/README.md)
tables and its Git replay. The [jobs](queue.tsv), [receipts](receipts.tsv),
[review](check.py) and [reproduction steps](../../TESTING.md#combined-spatial-rate-edits)
retain the separate solver and driver revisions.
