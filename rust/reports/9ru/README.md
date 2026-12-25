# Rebuilding fixed-population checkpoint digests

[351461](351461.log.txt) ran the [protocol](protocol.md) with driver
`119652bba8a63b3976cd56537255d76c54803671` against 9pa and 9qa. All 150
changed rows of the eleven tables in [9rp](../9rp/README.md) for
fixed rules, explicit states and snapshots were inspected.
The [1,013 saved steps](frames.tsv) had 3,014 rank files per version.
Ownership, group order, labels, states, positions and every complex
JSON file agreed. The two sets of rank files and the saved encounter
lists reproduced their respective digests.

[504 of 2,175 original encounter entries](removed.tsv) had a free
lower endpoint and a bound higher endpoint. Removing exactly these
entries explains the 1,671 remaining histories and the 316 changed
rank files at 262 steps. 324 of the removed records crossed owners.
All remaining weights and distances agree. Totals include repeated
layouts and shared trajectory segments. The strict regression retains
the original differences.

```bash
python3 -B rust/reports/9ru/check.py | diff -u rust/reports/9ru/summary.tsv -
```
