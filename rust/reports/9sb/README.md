# Reviewed reference changes

The [capture](352640.log.txt) with driver `8ea99d20` matched all 34
[declared changes](replacements.tsv) against the eighteenth review
352492. The evidence links each raw table to both comparisons,
including the unchanged placement and timing exclusions. The 29
trajectory tables cover 11 [fixed](../9ru/README.md) and 18
[dynamic](../9rv/README.md) comparisons. The [other five](../9rd/README.md)
record communicated bytes or collective calls. Preserve all ten
historical common revisions.

After archiving 9qa, use its final comparison, raw manifest and original
profiles to repeat the capture without PBS working directories.

```bash
python3 -B rust/pbs/round_replacements.py | diff -u rust/reports/9sb/replacements.tsv -
```
