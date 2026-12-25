# Original unmarked shared labels across ranks

[356167](356167.log.txt) and [356171](356171.log.txt) on `39a71a64`
with driver `5e29eccc` passed [96 box](box.tsv) and [96 sphere](sphere.tsv)
segments. The [24 original inputs](protocol.md) each have a separate
and a shared history. A one-rank native import and rebalanced four-rank
text import matched, as did the two-worker restart onto four ranks.
There are 1,200 frames and 528 reports across layouts.

Counting only the four-rank shared text runs gives two changes in the
state of B, 12 joins and 21 releases. Eight joins crossed ownership
and 38 bound groups migrated. No supplemental counts were supplied
at the distributed restart. Run `python3 -B rust/reports/9ss/check.py`.
