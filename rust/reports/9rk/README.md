# Separate bond order from coordinate rounding

[349760](349760.log.txt) verified [the original inputs](../9rg/README.md)
at `4be62d05d1962eb5b1d4d4ba314781b28ed8af45` with driver `cb7f0d2b36dc2afa74789eaa4bed1356ba72f712`.
The strict job exits 1. The [320 rows](ordering.tsv) include both
original and extended runs. They are repeated measurements of the same
seeds. The [56 saved states](differences.zip) are the two sides of
20 differing cuts and eight differing tails.

At each horizon nine cuts have two interchanged bond rows (#405)
and one has a different z coordinate on particle 3 (#408).
For the ten-step run, seven tails retain the bond order difference.
The coordinate differs by one unit in the last place at both the cut
and the tail. All 40-step tails match. All 160 controls with just
the two binding declarations match.

The [recheck](check.py) verifies each original difference, unchanged
direct state hashes and all 320 repaired rows in [9rl](../9rl/README.md).

```bash
python3 -B rust/reports/9rk/check.py | diff -u rust/reports/9rk/summary.tsv -
```
