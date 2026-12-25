# Changes in counted communication

[349502](349502.log.txt) verified five tables from each common revision,
including [all ten hashes](sources.tsv) recorded by 9pa and 9qa review
349471. The [driver](../../pbs/traffic_change.py) used
`79a15d9e7b8d5e98b30893c5cf53d6ee220f1df7`. [349470](349470.log.txt)
also exercised the independent launch checks with the 9qa plan (#403).

Across the [step and rank rows](bytes.tsv) for 9if, 1,434 of 1,680 steps
and 72 of 84 rank totals differ in bytes. Re-adding 20 steps for each
rank gives 82,818,222 and 83,050,206 bytes respectively (+231,984).
The two levels cover the same runs. Seven of 21 shard totals change
(+144 bytes overall). All other compared fields, including events,
migration, digests and message totals where present, agree exactly.
These counts do not distinguish the two protocol effects in #396.

The [PMPI calls](families.tsv) confirm two more allgathers and two fewer
broadcasts at each of 84 scaling and 25 fresh balance rank starts.
All five families retain their counts across 15 restored rank starts.
No calls changed in the 420 available PMPI rows from 349297 or the five
rank-zero counts from 349324 relative to the corresponding corrected
runs. Retain the two initial #401 exits and all five table differences.

```bash
python3 -B rust/reports/9rd/check.py | diff -u rust/reports/9rd/summary.tsv -
```
