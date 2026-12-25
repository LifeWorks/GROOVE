# Peer occupancy explains all changed histories in 18 more tables

[Four PBS jobs](receipts.tsv) with driver `61e101a6acd9b8c67a723957b9044a296719d187`
ran the [protocol](protocol.md) on the ninth and tenth rounds.
Each of the 16 outstanding tables in [9rp](../9rp/README.md) and
both new planar variants in review 351524 is accounted for.

| Group | Job | Changed segments | Shards per revision | Removed | Across owners |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Birth, removal and coupling](population/summary.tsv) | 351705 | 231 | 2186 | 1484 | 601 |
| [Catalytic rates and partners](rates/summary.tsv) | 351770 | 440 | 11216 | 3336 | 1160 |
| [Planar reactions](planar/summary.tsv) | 351707 | 322 | 8342 | 1992 | 626 |
| [Additions](additions/summary.tsv) | 351775 | 397 | 6147 | 7890 | 3345 |

At [11,479 saved steps](summary.tsv) the earlier version has
121,058 encounters. Drop each old encounter whose upper peer now
belongs to a dimer. This predicts exactly the 106,356 remaining
records. All surviving distances, weights, states and source
channels agree. So do the rank ownership, batch boundaries, labels,
group composition and coordinates. This verifies the effect of
[#396](https://github.com/LifeWorks/GROOVE/issues/396).
The strict comparisons retain the differences. These totals include
the earlier [9rc segments](../9rc/README.md), repeated layouts and
overlapping tails.

Each directory contains `inputs.tsv` with job and file digests,
`segments.tsv` with the selected rows, `frames.tsv` with the
per-step counts and `removed.tsv` with both owners and the partner.
[9ru](../9ru/README.md) covers the other eleven affected tables.

```bash
for subset in population rates planar additions
do
    python3 -B rust/reports/9ru/check.py "$subset" | diff -u "rust/reports/9rv/$subset/summary.tsv" -
done
python3 -B rust/reports/9rv/check.py | diff -u rust/reports/9rv/summary.tsv -
```
