# Point state, bond and turnover imports after #395

[348758, 348760 and 348762](receipts.tsv) ran the [9po plan](../9po/protocol.md)
with solver `fc3539e3` and driver `9a634163`. The 81 contact, 27
coupled-release and 45 turnover cuts all finished. The six layouts
per cut include a zero-length import on four ranks, direct runs on
one, four and two ranks with two workers per rank on the last layout,
and a four-to-two continuation. Totals are 918 segments, 4,998 frames
including repeated endpoints and 1,479 distributed saves.

The [fixed serial origin](fixed/restart.rsdat) imports on [one
rank](fixed/one.log.txt) at the formerly failing cut. [At step 3](crowded.tsv)
A1 and B5 are 1.0619539174962513 nm apart compared with
0.822673579723387 before. Only A1 changes its final state between
versions. The first pair, generator state and six recorded encounters
match. Other free poses change with the new exclusion decision.
The net count is now 0. All six complete release and turnover tables
and all three available contact prefixes agree byte for byte with 9po.

The [recount](summary.tsv) covers 1,173 distinct frames within the
individual cuts, 161 switches, 890 births, 391 removals, 391 joins
and 379 splits. Of 3,845 saved encounter entries, 44 carry the
preceding kernel and 32 of those are at the imports. No imported
encounter references a bound particle. The [strict check](check.py)
does find [218 later entries](bound.tsv) for newly bound peers,
34 on release runs and 184 during turnover. The frame comparisons
alone cannot detect this because all layouts save the same record.
See [#396](https://github.com/LifeWorks/GROOVE/issues/396) and the
[follow-up](../9ps/protocol.md). Counts include repeated cases with
shared and separate labels.

```bash
cd rust/reports/9pr
python3 -B old.py | diff -u crowded.tsv -
tmp=$(mktemp)
python3 -B check.py --allow-bound --list-bound "$tmp" | diff -u summary.tsv -
cmp "$tmp" bound.tsv
# Expected exit 1 on the pre-396 solver
python3 -B check.py
```
