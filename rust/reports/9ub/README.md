# Canceled releases of newly added point dimers

PBS 360114 (`71b57887`, driver `5e1319c3`) stopped in the seed 19
hybrid tail after 80 successful segments. See [#434](https://github.com/LifeWorks/GROOVE/issues/434).
The rank-one [event table](seed19/events-1.tsv) reported a broken
planar dimer at steps 15–17 even though particles 3 and 8 remained
partners. Collision resolution canceled those trials. Step 18
released the two points. The strict merge correctly rejected the
earlier three rows.

Commit `68d35a3a` classifies the surviving splits after conflict
resolution, at the same time and owner as committed release logs.
[Fixed jobs](fixed/receipts.tsv) 360223 and 360233 pass all 96
segments and 70 spatial checks. Both particle tables and rank zero
events are identical. Only the three `broken_2d` values change.
The ten-step control (360239) and 160 changed-grid segments (360240)
are byte-identical to [9tz](../9tz/README.md) and [9tx](../9tx/README.md).
The first 80 completed segments of 360114 are also identical.

The [summary](summary.tsv) counts all 552 repeated and distinct frames
and 5,200 particle rows. Taking `one`, `extra` and `tail` once per seed
gives 10 bulk, 2 mixed and 16 planar formations and 15 bulk, 2 mixed
and 16 planar releases. The imported frame can already contain a
bulk dimer. Reproduce the evidence checks from the repository root.

```sh
python3 -B rust/reports/9ub/check.py | diff -u rust/reports/9ub/summary.tsv -
```
