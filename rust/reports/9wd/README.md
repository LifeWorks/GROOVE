# Restarting on another decomposition after recovery

On `492160ad` with driver `c5ed49eb`, [364699](364699.log.txt)
and [364701](364701.log.txt) passed all 352 owner segments and
1,440 frames. Relative to [9vv](../9vv/README.md), all [bulk](bulk.tsv)
segments are unchanged and 72 [plane](plane.tsv) segments changed
during or after recovery. The owner layouts still agree. The serial
digests are unchanged. From the repository root run
`python3 -B rust/reports/9wd/check.py` to compare both control schedules.
